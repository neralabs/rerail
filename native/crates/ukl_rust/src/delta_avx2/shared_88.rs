//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic15f794d24b6b3d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = idd0407a48c411f58(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1604c0999bfca0b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	'b3: {
		v2 = k;
		v16 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<1, 2>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<1, 2>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<1, 2>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = i0ace24770fe25b37(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic16ccc94a4c6ad3b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ie0c3643c5f042232(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1941d70578c9e0d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1a7a6beefa9ea25(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: R<2>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v214: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v224: R<1>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v247: bool;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v263: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v301: R<1>;
	let mut v311: bool;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v866: u32;
	let mut v867: R<1>;
	let mut v868: R<2>;
	let mut v870: R<2>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v381: bool;
	let mut v877: bool;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v370: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v383: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v879: R<1>;
	let mut v1041: bool;
	let mut v397: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v893: u32;
	let mut v894: u32;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: bool;
	let mut v1043: R<1>;
	let mut v417: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v902: u32;
	let mut v903: R<1>;
	let mut v905: R<1>;
	let mut v908: R<1>;
	let mut v932: R<1>;
	let mut v933: R<2>;
	let mut v934: u32;
	let mut v935: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<2>;
	let mut v944: R<1>;
	let mut v945: R<2>;
	let mut v1051: u64;
	let mut v1052: u64;
	let mut v1053: u64;
	let mut v1054: u32;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1057: u32;
	let mut v1058: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v458: bool;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v951: bool;
	let mut v1066: R<1>;
	let mut v1062: R<1>;
	let mut v1064: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v913: u64;
	let mut v914: u32;
	let mut v915: u32;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v1026: u32;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: bool;
	let mut v1103: u32;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<2>;
	let mut v1109: R<2>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v959: u32;
	let mut v960: u32;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1080: R<1>;
	let mut v1082: R<2>;
	let mut v1086: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v451: R<1>;
	let mut v490: bool;
	let mut v925: R<1>;
	let mut v968: u32;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v1092: R<1>;
	let mut v1093: bool;
	let mut v1116: bool;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v1096: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: bool;
	let mut v1118: R<1>;
	let mut v502: u64;
	let mut v503: u32;
	let mut v504: u32;
	let mut v506: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v494: bool;
	let mut v979: u64;
	let mut v980: u32;
	let mut v981: u32;
	let mut v983: R<1>;
	let mut v986: R<1>;
	let mut v1132: u64;
	let mut v1133: u64;
	let mut v1134: u64;
	let mut v1135: u32;
	let mut v1136: u32;
	let mut v1137: u32;
	let mut v1138: u32;
	let mut v1139: bool;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v525: bool;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: bool;
	let mut v1142: R<1>;
	let mut v1144: R<1>;
	let mut v1147: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<2>;
	let mut v1165: u32;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1172: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<2>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v622: R<1>;
	let mut v623: R<2>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: bool;
	let mut v1006: R<1>;
	let mut v1007: R<2>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: bool;
	let mut v1186: bool;
	let mut v540: u64;
	let mut v541: u64;
	let mut v542: u32;
	let mut v543: u32;
	let mut v544: u32;
	let mut v545: u32;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v1011: u64;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1015: R<1>;
	let mut v1016: u32;
	let mut v1019: R<2>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v1156: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: bool;
	let mut v1247: u32;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v550: bool;
	let mut v612: R<1>;
	let mut v633: R<2>;
	let mut v634: u64;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v1023: R<1>;
	let mut v1194: u64;
	let mut v1195: u64;
	let mut v1196: u64;
	let mut v1197: u32;
	let mut v1198: u32;
	let mut v1199: u32;
	let mut v1200: u32;
	let mut v1201: bool;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v1208: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v608: R<1>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v650: bool;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: bool;
	let mut v585: bool;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1222: R<1>;
	let mut v1224: R<2>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1231: R<1>;
	let mut v1233: R<2>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<2>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v669: R<1>;
	let mut v670: bool;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v1240: R<1>;
	let mut v1241: bool;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v593: R<1>;
	let mut v674: R<1>;
	let mut v685: bool;
	let mut v1244: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v694: u64;
	let mut v695: u32;
	let mut v696: u32;
	let mut v698: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v708: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v734: u64;
	let mut v735: u64;
	let mut v736: u32;
	let mut v737: u32;
	let mut v738: u32;
	let mut v739: u32;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v744: bool;
	let mut v858: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v854: R<1>;
	let mut v757: u32;
	let mut v758: u32;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v767: R<1>;
	let mut v768: R<2>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v786: R<1>;
	let mut v793: R<2>;
	let mut v806: R<2>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v830: R<1>;
	let mut v832: R<1>;
	let mut v850: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v82 = (l64(a3)[first(&v24)] as u64);
	v84 = eq64(a3, splat64(v82 as u64));
	v85 = bic_r(v24, v84);
	v86 = any(&v85);
	if v86 {
		v88 = (cx.fp as u64 + 7936);
		v89 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words1(v94)[first(&v98)] as u32);
				v104 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(8u32 as u32)), a28);
				v131 = lda_u32(a3, v98);
				v136 = lda_u32(add64(v125, mul64(cat_w(add_r(splat(0u32 as u32), v131), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v98);
				v137 = cge_r(v130, v136);
				v138 = v137;
				v139 = bic_r(v98, v138);
				v140 = any(&v139);
				if v140 {
					v144 = lda_u32(add64(v127, splat64(360u64 as u64)), v139);
					v145 = cne_r(v144, splat(0u32 as u32));
					v146 = v145;
					v147 = bic_r(v139, v146);
					v149 = lda_u32(add64(v127, splat64(364u64 as u64)), v147);
					v152 = bsl_r(v139, orr_r(v145, cne_r(v149, splat(0u32 as u32))), v137);
					v155 = v152;
					break 'b7;
				} else {
					v155 = v137;
					break 'b7;
				}
			}
			v156 = v155;
			v157 = and_r(v98, v156);
			v158 = orr_r(v97, v157);
			v159 = bic_r(v98, v158);
			v160 = any(&v159);
			if v160 {
				'b12: {
					v163 = lda_u32(add64(v111, splat64(0u64 as u64)), v159);
					v164 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v163);
					v166 = lda_u32(add64(v111, splat64(8u64 as u64)), v159);
					v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v166);
					v169 = lda_u32(add64(v111, splat64(12u64 as u64)), v159);
					v170 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v169);
					v172 = lda_u32(add64(v111, splat64(52u64 as u64)), v159);
					v173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v172);
					v175 = lda_u32(add64(v111, splat64(4u64 as u64)), v159);
					v176 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v175);
					v178 = lda_u32(add64(v111, splat64(16u64 as u64)), v159);
					v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v178);
					v180 = lda_u32(v117, v159);
					v182 = lda_u32(add64(v117, splat64(12u64 as u64)), v159);
					v184 = lda_u32(add64(v176, splat64(320u64 as u64)), v159);
					v185 = fla(cx.fp as u64 + 22528, 48);
					v186 = add64(v111, splat64(56u64 as u64));
					v187 = lda_u32(v186, v159);
					v188 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v187);
					v189 = add64(v111, splat64(60u64 as u64));
					v190 = lda_u32(v189, v159);
					v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v190);
					v192 = fla(cx.fp as u64 + 24064, 48);
					v193 = (l64(v188)[first(&v159)] as u64);
					v195 = eq64(v188, splat64(v193 as u64));
					v196 = bic_r(v159, v195);
					v197 = (l64(v191)[first(&v159)] as u64);
					v199 = eq64(v191, splat64(v197 as u64));
					v200 = bic_r(v159, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						v205 = (l64(v111)[first(&v159)] as u64);
						v206 = (words1(v182)[first(&v159)] as u32);
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v205, v188, v191, 5u32, v206, 2u32);
						v208 = fla(cx.fp as u64 + 34816, 48);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v159, 48);
						break 'b12;
					} else {
						v211 = (l64(v111)[first(&v159)] as u64);
						v212 = (words1(v182)[first(&v159)] as u32);
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v211, v193, v197, 5u32, v212, 2u32);
						v214 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v214 as u64); 8], &v159, 48);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v159, 48);
				(v219, v220, v221) = (v159, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v222 = any(&v219);
						if v222 {
							v235 = clt_r(v220, v184);
							v236 = and_r(v219, v235);
							v237 = any(&v236);
							if v237 {
								'b23: {
									v240 = (l64(v164)[first(&v236)] as u64);
									v241 = (l64(v173)[first(&v236)] as u64);
									v242 = (l64(v176)[first(&v236)] as u64);
									v243 = (words1(v220)[first(&v236)] as u32);
									v244 = (words1(v180)[first(&v236)] as u32);
									v245 = (words1(v182)[first(&v236)] as u32);
									v246 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244, v245);
									v247 = (v246 != 4294967295u32);
									if v247 {
										v250 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244);
										v251 = bsl_r(v236, v250, splat(if v247 { u32::MAX } else { 0 }));
										v254 = v251;
										break 'b23;
									} else {
										v254 = splat(if v247 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v255 = v254;
								v256 = and_r(v236, v255);
								v258 = bsl_r(v256, add_r(v221, splat(1u32 as u32)), v221);
								v259 = bic_r(v236, v158);
								v260 = any(&v259);
								if v260 {
									v263 = bsl_r(v259, add_r(v220, splat(1u32 as u32)), v220);
									(v219, v220, v221) = (v259, v263, v258);
									continue 'l13;
								} else {
									v224 = v258;
									break 'b18;
								}
							} else {
								v224 = v221;
								break 'b18;
							}
						} else {
							v224 = v221;
							break 'b18;
						}
					}
					'b24: {
						v225 = lda_u32(v186, v159);
						v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v225);
						v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v159);
						v229 = cgt_r(v224, splat(0u32 as u32));
						v230 = v229;
						v231 = and_r(v159, v230);
						v232 = any(&v231);
						if v232 {
							v269 = cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(v228, v224))), R([vdupq_n_u32(0); 1]));
							v270 = (l64(v127)[first(&v231)] as u64);
							v271 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v231, v270, 14u32, v269);
							v273 = bsl_r(v231, ceq_r(v271, R([vdupq_n_u32(0); 1])), v229);
							v276 = v273;
							break 'b24;
						} else {
							v276 = v229;
							break 'b24;
						}
					}
					v277 = v276;
					v278 = and_r(v159, v277);
					v279 = orr_r(v158, v278);
					v280 = bic_r(v159, v279);
					v281 = any(&v280);
					if v281 {
						'b32: {
							v283 = lda_u32(v186, v280);
							v284 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v280, v88, v283);
							v286 = lda_u32(add64(v284, splat64(352u64 as u64)), v280);
							v287 = cne_r(v286, splat(0u32 as u32));
							v288 = v287;
							v289 = and_r(v280, v288);
							v290 = add64(v284, splat64(360u64 as u64));
							v291 = lda_u32(v290, v289);
							v294 = and_r(v287, ceq_r(v291, splat(0u32 as u32)));
							v295 = and_r(v280, v294);
							v296 = any(&v295);
							if v296 {
								(v305, v306, v307, v308, v309, v310) = (v295, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l31: loop {
									'b39: {
										v311 = any(&v305);
										if v311 {
											v319 = clt_r(v306, splat(8u32 as u32));
											v320 = and_r(v305, v319);
											v321 = any(&v320);
											if v321 {
												'b48: {
													v325 = add_r(mul_r(v182, splat(8u32 as u32)), v306);
													v327 = lda_u32(add64(v173, splat64(324u64 as u64)), v320);
													v333 = lda_u32(add64(v173, cat_w(add_r(add_r(v327, mul_r(splat(128u32 as u32), v325)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v320);
													v335 = bsl_r(v320, cne_r(v333, splat(0u32 as u32)), v307);
													v337 = ceq_r(v335, R([vdupq_n_u32(0); 1]));
													v338 = and_r(v320, v337);
													v339 = bic_r(v320, v338);
													v340 = bic_r(v339, v279);
													v341 = any(&v340);
													if v341 {
														v344 = bsl_r(v340, splat(if true { u32::MAX } else { 0 }), v308);
														v349 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v306), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v340);
														v350 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v340, v88, v349);
														v352 = lda_u32(add64(v350, splat64(328u64 as u64)), v340);
														v354 = bsl_r(v340, ceq_r(v352, splat(810440018u32 as u32)), v309);
														v355 = v354;
														v356 = and_r(v340, v355);
														v358 = lda_u32(add64(v350, splat64(332u64 as u64)), v356);
														v360 = bsl_r(v356, add_r(v310, v358), v310);
														(v363, v364, v365) = (v344, v354, v360);
														break 'b48;
													} else {
														(v363, v364, v365) = (v308, v309, v310);
														break 'b48;
													}
												}
												v366 = bic_r(v320, v279);
												v367 = any(&v366);
												if v367 {
													v370 = bsl_r(v366, add_r(v306, splat(1u32 as u32)), v306);
													(v305, v306, v307, v308, v309, v310) = (v366, v370, v335, v363, v364, v365);
													continue 'l31;
												} else {
													(v313, v314) = (v365, v363);
													break 'b39;
												}
											} else {
												(v313, v314) = (v310, v308);
												break 'b39;
											}
										} else {
											(v313, v314) = (v310, v308);
											break 'b39;
										}
									}
									v315 = bic_r(v295, v279);
									v316 = any(&v315);
									if v316 {
										(v375, v376, v377, v378, v379, v380) = (v315, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v313);
										'l49: loop {
											'b62: {
												v381 = any(&v375);
												if v381 {
													v389 = lda_u32(add64(v173, splat64(320u64 as u64)), v375);
													v390 = bsl_r(v375, v389, v377);
													v392 = clt_r(v376, v390);
													v393 = and_r(v375, v392);
													v394 = any(&v393);
													if v394 {
														'b79: {
															v397 = mul_r(splat(8u32 as u32), v376);
															v403 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v393);
															v404 = bsl_r(v393, v403, v378);
															v405 = cne_r(v404, splat(4294967295u32 as u32));
															v406 = v405;
															v407 = and_r(v393, v406);
															v410 = and_r(v405, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v404.0[r], vdupq_n_s32(-3)))), v182));
															v411 = v410;
															v412 = and_r(v393, v411);
															v413 = any(&v412);
															if v413 {
																v417 = lda_u32(add64(v173, splat64(324u64 as u64)), v412);
																v423 = lda_u32(add64(v173, cat_w(add_r(add_r(v417, mul_r(splat(128u32 as u32), v404)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v412);
																v425 = bsl_r(v412, cne_r(v423, splat(0u32 as u32)), v410);
																v428 = v425;
																break 'b79;
															} else {
																v428 = v410;
																break 'b79;
															}
														}
														'b101: {
															v429 = v428;
															v430 = and_r(v393, v429);
															v431 = any(&v430);
															if v431 {
																v438 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v430);
																v439 = bsl_r(v430, v438, v379);
																v440 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v430, v88, v439);
																v442 = bsl_r(v430, add_r(v380, v440), v380);
																(v445, v446) = (v439, v442);
																break 'b101;
															} else {
																(v445, v446) = (v379, v380);
																break 'b101;
															}
														}
														v447 = bic_r(v393, v279);
														v448 = any(&v447);
														if v448 {
															v451 = bsl_r(v447, add_r(v376, splat(1u32 as u32)), v376);
															(v375, v376, v377, v378, v379, v380) = (v447, v451, v390, v404, v445, v446);
															continue 'l49;
														} else {
															v383 = v446;
															break 'b62;
														}
													} else {
														v383 = v380;
														break 'b62;
													}
												} else {
													v383 = v380;
													break 'b62;
												}
											}
											v384 = v314;
											v385 = and_r(v315, v384);
											v386 = any(&v385);
											if v386 {
												(v456, v457) = (v385, splat(16u32 as u32));
												'l80: loop {
													'b104: {
														v458 = any(&v456);
														if v458 {
															v473 = clt_r(v457, mul_r(splat(2u32 as u32), v383));
															v474 = and_r(v456, v473);
															v475 = any(&v474);
															if v475 {
																v479 = bsl_r(v474, mul_r(v457, splat(2u32 as u32)), v457);
																v480 = bic_r(v474, v279);
																(v456, v457) = (v480, v479);
																continue 'l80;
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
													v460 = bic_r(v385, v279);
													v462 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v457));
													v464 = add_r(add_r(v462, splat(4u32 as u32)), splat(160u32 as u32));
													v466 = lda_u32(add64(v164, splat64(520u64 as u64)), v460);
													v468 = lda_u32(add64(v164, splat64(528u64 as u64)), v460);
													v469 = add_r(v466, v468);
													(v483, v484, v485, v486, v487, v488, v489) = (v460, splat(0u32 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v464);
													'l116: loop {
														'b136: {
															v490 = any(&v483);
															if v490 {
																v497 = clt_r(v484, v469);
																v498 = and_r(v483, v497);
																v499 = any(&v498);
																if v499 {
																	v502 = (l64(v164)[first(&v498)] as u64);
																	v503 = (words1(v484)[first(&v498)] as u32);
																	v504 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v502, v503);
																	v506 = lda_u32(add64(v164, splat64(488u64 as u64)), v498);
																	v511 = lda_u32(add64(v164, cat_w(add_r(v506, splat(4u32.wrapping_mul(v504) as u32)), R([vdupq_n_u32(0); 1]))), v498);
																	v512 = bsl_r(v498, v511, v485);
																	v516 = lda_u32(add64(v164, cat_w(add_r(v512, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v498);
																	(v519, v520, v521, v522, v523, v524) = (v498, splat(1u32 as u32), v486, v487, v488, v489);
																	'l142: loop {
																		'b161: {
																			v525 = any(&v519);
																			if v525 {
																				v535 = clt_r(v520, v516);
																				v536 = and_r(v519, v535);
																				v537 = any(&v536);
																				if v537 {
																					'b184: {
																						v540 = (l64(v164)[first(&v536)] as u64);
																						v541 = (l64(v173)[first(&v536)] as u64);
																						v542 = (words1(v182)[first(&v536)] as u32);
																						v543 = (words1(v484)[first(&v536)] as u32);
																						v544 = (words1(v520)[first(&v536)] as u32);
																						v545 = ic319fe6270d65825(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v540, v541, v542, v543, v544);
																						if ((v545 == 0u32)) {
																							(v555, v556, v557, v558) = (v521, v522, v523, v524);
																							break 'b184;
																						} else {
																							v550 = i3e88ea7572fe9d14(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v540, v541, v542, v543, v544, v545);
																							if ((!v550)) {
																								(v555, v556, v557, v558) = (v521, v522, v523, v524);
																								break 'b184;
																							} else {
																								if v537 {
																									v568 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(((v545.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64)) as u64)), v536);
																									v569 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v88, v568);
																									v571 = lda_u32(add64(v569, splat64(328u64 as u64)), v536);
																									v573 = bsl_r(v536, ceq_r(v571, splat(810440018u32 as u32)), v521);
																									v574 = v573;
																									v575 = and_r(v536, v574);
																									v576 = bic_r(v536, v574);
																									v578 = lda_u32(add64(v569, splat64(332u64 as u64)), v575);
																									v580 = bsl_r(v576, splat(0u32 as u32), bsl_r(v575, v578, v522));
																									(v583, v584) = (v536, splat(16u32 as u32));
																									'l199: loop {
																										'b212: {
																											v585 = any(&v583);
																											if v585 {
																												v597 = clt_r(v584, mul_r(splat(2u32 as u32), v580));
																												v598 = and_r(v583, v597);
																												v599 = any(&v598);
																												if v599 {
																													v603 = bsl_r(v598, mul_r(v584, splat(2u32 as u32)), v584);
																													v604 = bic_r(v598, v279);
																													(v583, v584) = (v604, v603);
																													continue 'l199;
																												} else {
																													break 'b212;
																												}
																											} else {
																												break 'b212;
																											}
																										}
																										v587 = bic_r(v536, v279);
																										v589 = bsl_r(v587, add_r(v523, splat(1u32 as u32)), v523);
																										v593 = bsl_r(v587, add_r(v524, mul_r(splat(4u32 as u32), add_r(v584, v580))), v524);
																										(v555, v556, v557, v558) = (v573, v580, v589, v593);
																										break 'b184;
																									}
																								} else {
																									(v555, v556, v557, v558) = (v521, v522, v523, v524);
																									break 'b184;
																								}
																							}
																						}
																					}
																					v559 = bic_r(v536, v279);
																					v560 = any(&v559);
																					if v560 {
																						v608 = bsl_r(v559, add_r(v520, splat(1u32 as u32)), v520);
																						(v519, v520, v521, v522, v523, v524) = (v559, v608, v555, v556, v557, v558);
																						continue 'l142;
																					} else {
																						(v527, v528, v529, v530) = (v555, v556, v557, v558);
																						break 'b161;
																					}
																				} else {
																					(v527, v528, v529, v530) = (v521, v522, v523, v524);
																					break 'b161;
																				}
																			} else {
																				(v527, v528, v529, v530) = (v521, v522, v523, v524);
																				break 'b161;
																			}
																		}
																		v531 = bic_r(v498, v279);
																		v532 = any(&v531);
																		if v532 {
																			v612 = bsl_r(v531, add_r(v484, splat(1u32 as u32)), v484);
																			(v483, v484, v485, v486, v487, v488, v489) = (v531, v612, v512, v527, v528, v529, v530);
																			continue 'l116;
																		} else {
																			(v492, v493) = (v529, v530);
																			break 'b136;
																		}
																	}
																} else {
																	(v492, v493) = (v488, v489);
																	break 'b136;
																}
															} else {
																(v492, v493) = (v488, v489);
																break 'b136;
															}
														}
														v494 = any(&v460);
														if v494 {
															'b162: {
																v616 = cgt_r(v492, splat(8u32 as u32));
																v617 = and_r(v460, v616);
																v618 = any(&v617);
																if v618 {
																	{ let a = l64(add64(v284, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v617); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v623 = add64(v127, splat64(360u64 as u64));
																	sta_u32(v623, v617, splat(((2147483648u32 | 5u32)) as u32));
																	v626 = orr_r(v279, v617);
																	v629 = v626;
																	break 'b162;
																} else {
																	v629 = v279;
																	break 'b162;
																}
															}
															v630 = bic_r(v460, v629);
															v631 = any(&v630);
															if v631 {
																v633 = cat_w(v493, R([vdupq_n_u32(0); 1]));
																v634 = (l64(v127)[first(&v630)] as u64);
																v635 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v630, v634, 15u32, v633);
																v637 = ceq_r(v635, R([vdupq_n_u32(0); 1]));
																v638 = and_r(v630, v637);
																v639 = orr_r(v629, v638);
																v640 = bic_r(v630, v639);
																v641 = any(&v640);
																if v641 {
																	v644 = lda_u32(v189, v640);
																	v645 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v640, v88, v644);
																	(v648, v649) = (v640, splat(0u32 as u32));
																	'l197: loop {
																		'b208: {
																			v650 = any(&v648);
																			if v650 {
																				v659 = clt_r(v649, v457);
																				v660 = and_r(v648, v659);
																				v661 = any(&v660);
																				if v661 {
																					sta_u32(add64(v645, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v649)), R([vdupq_n_u32(0); 1]))), v660, splat(0u32 as u32));
																					v669 = bic_r(v660, v639);
																					v670 = any(&v669);
																					if v670 {
																						v674 = bsl_r(v669, add_r(v649, splat(1u32 as u32)), v649);
																						(v648, v649) = (v669, v674);
																						continue 'l197;
																					} else {
																						break 'b208;
																					}
																				} else {
																					break 'b208;
																				}
																			} else {
																				break 'b208;
																			}
																		}
																		sta_u32(add64(v645, splat64(320u64 as u64)), v640, v457);
																		sta_u32(add64(v645, cat_w(v462, R([vdupq_n_u32(0); 1]))), v640, v492);
																		(v677, v678, v679, v680, v681, v682, v683, v684) = (v640, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v464);
																		'l215: loop {
																			'b222: {
																				v685 = any(&v677);
																				if v685 {
																					v689 = clt_r(v678, v469);
																					v690 = and_r(v677, v689);
																					v691 = any(&v690);
																					if v691 {
																						v694 = (l64(v164)[first(&v690)] as u64);
																						v695 = (words1(v678)[first(&v690)] as u32);
																						v696 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v690, v694, v695);
																						v698 = lda_u32(add64(v164, splat64(488u64 as u64)), v690);
																						v703 = lda_u32(add64(v164, cat_w(add_r(v698, splat(4u32.wrapping_mul(v696) as u32)), R([vdupq_n_u32(0); 1]))), v690);
																						v704 = bsl_r(v690, v703, v679);
																						v708 = lda_u32(add64(v164, cat_w(add_r(v704, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v690);
																						(v711, v712, v713, v714, v715, v716, v717) = (v690, splat(1u32 as u32), v680, v681, v682, v683, v684);
																						'l223: loop {
																							'b230: {
																								v718 = any(&v711);
																								if v718 {
																									v729 = clt_r(v712, v708);
																									v730 = and_r(v711, v729);
																									v731 = any(&v730);
																									if v731 {
																										'b235: {
																											v734 = (l64(v164)[first(&v730)] as u64);
																											v735 = (l64(v173)[first(&v730)] as u64);
																											v736 = (words1(v182)[first(&v730)] as u32);
																											v737 = (words1(v678)[first(&v730)] as u32);
																											v738 = (words1(v712)[first(&v730)] as u32);
																											v739 = ic319fe6270d65825(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v734, v735, v736, v737, v738);
																											if ((v739 == 0u32)) {
																												(v749, v750, v751, v752, v753) = (v713, v714, v715, v716, v717);
																												break 'b235;
																											} else {
																												v744 = i3e88ea7572fe9d14(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v734, v735, v736, v737, v738, v739);
																												if ((!v744)) {
																													(v749, v750, v751, v752, v753) = (v713, v714, v715, v716, v717);
																													break 'b235;
																												} else {
																													if v731 {
																														v757 = v739.wrapping_sub(1u32);
																														v758 = (v757 & 255u32);
																														v759 = bsl_r(v730, v462, v713);
																														v760 = add_r(v759, splat(4u32 as u32));
																														v762 = add_r(v760, mul_r(splat(20u32 as u32), v714));
																														v767 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v758) as u64)).wrapping_mul(4u64)) as u64)), v730);
																														v768 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v88, v767);
																														v770 = lda_u32(add64(v768, splat64(328u64 as u64)), v730);
																														v772 = bsl_r(v730, ceq_r(v770, splat(810440018u32 as u32)), v715);
																														v773 = v772;
																														v774 = and_r(v730, v773);
																														v775 = bic_r(v730, v773);
																														v777 = lda_u32(add64(v768, splat64(332u64 as u64)), v774);
																														v779 = bsl_r(v775, splat(0u32 as u32), bsl_r(v774, v777, v716));
																														(v782, v783) = (v730, splat(16u32 as u32));
																														'l242: loop {
																															'b247: {
																																v784 = any(&v782);
																																if v784 {
																																	v813 = clt_r(v783, mul_r(splat(2u32 as u32), v779));
																																	v814 = and_r(v782, v813);
																																	v815 = any(&v814);
																																	if v815 {
																																		v819 = bsl_r(v814, mul_r(v783, splat(2u32 as u32)), v783);
																																		v820 = bic_r(v814, v639);
																																		(v782, v783) = (v820, v819);
																																		continue 'l242;
																																	} else {
																																		break 'b247;
																																	}
																																} else {
																																	break 'b247;
																																}
																															}
																															v786 = bic_r(v730, v639);
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v786, splat(v758 as u32));
																															v793 = add64(v645, cat_w(add_r(v762, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
																															sta_u32(v793, v786, splat(v757.wrapping_shr(8u32 as u32) as u32));
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v786, v783);
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v786, v717);
																															v806 = add64(v645, cat_w(add_r(v762, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																															sta_u32(v806, v786, add_r(v717, mul_r(splat(4u32 as u32), v783)));
																															(v823, v824) = (v786, splat(0u32 as u32));
																															'l248: loop {
																																'b253: {
																																	v825 = any(&v823);
																																	if v825 {
																																		v835 = clt_r(v824, v783);
																																		v836 = and_r(v823, v835);
																																		v837 = any(&v836);
																																		if v837 {
																																			sta_u32(add64(v645, cat_w(add_r(v717, mul_r(splat(4u32 as u32), v824)), R([vdupq_n_u32(0); 1]))), v836, splat(0u32 as u32));
																																			v845 = bic_r(v836, v639);
																																			v846 = any(&v845);
																																			if v846 {
																																				v850 = bsl_r(v845, add_r(v824, splat(1u32 as u32)), v824);
																																				(v823, v824) = (v845, v850);
																																				continue 'l248;
																																			} else {
																																				break 'b253;
																																			}
																																		} else {
																																			break 'b253;
																																		}
																																	} else {
																																		break 'b253;
																																	}
																																}
																																v830 = bsl_r(v786, add_r(v717, mul_r(splat(4u32 as u32), add_r(v783, v779))), v717);
																																v832 = bsl_r(v786, add_r(v714, splat(1u32 as u32)), v714);
																																(v749, v750, v751, v752, v753) = (v759, v832, v772, v779, v830);
																																break 'b235;
																															}
																														}
																													} else {
																														(v749, v750, v751, v752, v753) = (v713, v714, v715, v716, v717);
																														break 'b235;
																													}
																												}
																											}
																										}
																										v754 = bic_r(v730, v639);
																										v755 = any(&v754);
																										if v755 {
																											v854 = bsl_r(v754, add_r(v712, splat(1u32 as u32)), v712);
																											(v711, v712, v713, v714, v715, v716, v717) = (v754, v854, v749, v750, v751, v752, v753);
																											continue 'l223;
																										} else {
																											(v720, v721, v722, v723, v724) = (v749, v750, v751, v752, v753);
																											break 'b230;
																										}
																									} else {
																										(v720, v721, v722, v723, v724) = (v713, v714, v715, v716, v717);
																										break 'b230;
																									}
																								} else {
																									(v720, v721, v722, v723, v724) = (v713, v714, v715, v716, v717);
																									break 'b230;
																								}
																							}
																							v725 = bic_r(v690, v639);
																							v726 = any(&v725);
																							if v726 {
																								v858 = bsl_r(v725, add_r(v678, splat(1u32 as u32)), v678);
																								(v677, v678, v679, v680, v681, v682, v683, v684) = (v725, v858, v704, v720, v721, v722, v723, v724);
																								continue 'l215;
																							} else {
																								break 'b222;
																							}
																						}
																					} else {
																						break 'b222;
																					}
																				} else {
																					break 'b222;
																				}
																			}
																			if v641 {
																				sta_u32(v290, v640, v457);
																				v301 = v639;
																				break 'b32;
																			} else {
																				v301 = v639;
																				break 'b32;
																			}
																		}
																	}
																} else {
																	v301 = v639;
																	break 'b32;
																}
															} else {
																v301 = v629;
																break 'b32;
															}
														} else {
															v301 = v279;
															break 'b32;
														}
													}
												}
											} else {
												v301 = v279;
												break 'b32;
											}
										}
									} else {
										v301 = v279;
										break 'b32;
									}
								}
							} else {
								v301 = v279;
								break 'b32;
							}
						}
						v302 = bic_r(v280, v301);
						v303 = any(&v302);
						if v303 {
							'b47: {
								if v303 {
									(v866, v867, v868) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l46: loop {
										(v874, v875, v876) = (v302, splat(0u32 as u32), splat(0u32 as u32));
										'l50: loop {
											'b65: {
												v877 = any(&v874);
												if v877 {
													v888 = clt_r(v875, v184);
													v889 = and_r(v874, v888);
													v890 = any(&v889);
													if v890 {
														'b81: {
															v893 = (words1(v180)[first(&v889)] as u32);
															v894 = (words1(v182)[first(&v889)] as u32);
															v895 = ie0d6be6c5cf46df1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v889, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v875, v893, v894);
															v896 = cne_r(v895, splat(4294967295u32 as u32));
															v897 = v896;
															v898 = and_r(v889, v897);
															v899 = any(&v898);
															if v899 {
																v902 = (words1(v180)[first(&v898)] as u32);
																v903 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v898, v164, v173, v176, v875, v902);
																v905 = bsl_r(v898, ceq_r(v903, splat(v866 as u32)), v896);
																v908 = v905;
																break 'b81;
															} else {
																v908 = v896;
																break 'b81;
															}
														}
														'b105: {
															v909 = v908;
															v910 = and_r(v889, v909);
															v911 = any(&v910);
															if v911 {
																v913 = (l64(v179)[first(&v910)] as u64);
																v914 = (words1(v895)[first(&v910)] as u32);
																v915 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v910, v913, v914);
																v917 = bsl_r(v910, add_r(v876, splat(v915 as u32)), v876);
																v920 = v917;
																break 'b105;
															} else {
																v920 = v876;
																break 'b105;
															}
														}
														v921 = bic_r(v889, v301);
														v922 = any(&v921);
														if v922 {
															v925 = bsl_r(v921, add_r(v875, splat(1u32 as u32)), v875);
															(v874, v875, v876) = (v921, v925, v920);
															continue 'l50;
														} else {
															v879 = v920;
															break 'b65;
														}
													} else {
														v879 = v876;
														break 'b65;
													}
												} else {
													v879 = v876;
													break 'b65;
												}
											}
											'b83: {
												v881 = ceq_r(v879, splat(0u32 as u32));
												v882 = and_r(v302, v881);
												v883 = bic_r(v302, v882);
												v884 = bic_r(v883, v301);
												v885 = any(&v884);
												if v885 {
													v932 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v866) as u64)).wrapping_mul(4u64)) as u64)), v884);
													v933 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v884, v88, v932);
													v934 = (words1(v879)[first(&v884)] as u32);
													v935 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v884, v933, v934);
													v937 = ceq_r(v935, splat(4294967295u32 as u32));
													v938 = and_r(v884, v937);
													v939 = bic_r(v884, v937);
													v941 = bsl_r(v939, v935, bsl_r(v938, splat(268435455u32 as u32), v867));
													(v947, v948, v949, v950) = (v884, splat(0u32 as u32), v941, v868);
													'l82: loop {
														v951 = any(&v947);
														if v951 {
															v954 = clt_r(v948, v184);
															v955 = and_r(v947, v954);
															v956 = any(&v955);
															if v956 {
																'b129: {
																	v959 = (words1(v180)[first(&v955)] as u32);
																	v960 = (words1(v182)[first(&v955)] as u32);
																	v961 = ie0d6be6c5cf46df1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v955, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v948, v959, v960);
																	v962 = ceq_r(v961, splat(4294967295u32 as u32));
																	v963 = v962;
																	v964 = bic_r(v955, v963);
																	v965 = any(&v964);
																	if v965 {
																		v968 = (words1(v180)[first(&v964)] as u32);
																		v969 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, v164, v173, v176, v948, v968);
																		v971 = bsl_r(v964, cne_r(v969, splat(v866 as u32)), v962);
																		v974 = v971;
																		break 'b129;
																	} else {
																		v974 = v962;
																		break 'b129;
																	}
																}
																'b145: {
																	v975 = v974;
																	v976 = bic_r(v955, v975);
																	v977 = any(&v976);
																	if v977 {
																		v979 = (l64(v179)[first(&v976)] as u64);
																		v980 = (words1(v961)[first(&v976)] as u32);
																		v981 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v979, v980);
																		v983 = bsl_r(v976, splat(if ((v981 == 0u32)) { u32::MAX } else { 0 }), v974);
																		v986 = v983;
																		break 'b145;
																	} else {
																		v986 = v974;
																		break 'b145;
																	}
																}
																'b165: {
																	v987 = v986;
																	v988 = and_r(v955, v987);
																	v989 = bic_r(v955, v988);
																	v990 = bic_r(v989, v301);
																	v991 = any(&v990);
																	if v991 {
																		sta_u32(add64(v179, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v961), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v990, v949);
																		v1001 = cne_r(v949, splat(268435455u32 as u32));
																		v1002 = and_r(v990, v1001);
																		v1003 = any(&v1002);
																		if v1003 {
																			v1011 = (l64(v179)[first(&v1002)] as u64);
																			v1012 = (words1(v961)[first(&v1002)] as u32);
																			v1013 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1002, v1011, v1012);
																			v1015 = bsl_r(v1002, add_r(v949, splat(v1013 as u32)), v949);
																			v1016 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1002, v1011, v1012);
																			v1019 = bsl_w(v1002, add64(v950, splat64(((v1016 as u64)) as u64)), v950);
																			(v1006, v1007) = (v1015, v1019);
																			break 'b165;
																		} else {
																			(v1006, v1007) = (v949, v950);
																			break 'b165;
																		}
																	} else {
																		(v1006, v1007) = (v949, v950);
																		break 'b165;
																	}
																}
																v1008 = bic_r(v955, v301);
																v1009 = any(&v1008);
																if v1009 {
																	v1023 = bsl_r(v1008, add_r(v948, splat(1u32 as u32)), v948);
																	(v947, v948, v949, v950) = (v1008, v1023, v1006, v1007);
																	continue 'l82;
																} else {
																	(v944, v945) = (v941, v1007);
																	break 'b83;
																}
															} else {
																(v944, v945) = (v941, v950);
																break 'b83;
															}
														} else {
															(v944, v945) = (v941, v950);
															break 'b83;
														}
													}
												} else {
													(v944, v945) = (v867, v868);
													break 'b83;
												}
											}
											if v303 {
												v1026 = v866.wrapping_add(1u32);
												if v303 {
													if ((v1026 < 8u32)) {
														(v866, v867, v868) = (v1026, v944, v945);
														continue 'l46;
													} else {
														v870 = v945;
														break 'b47;
													}
												} else {
													v870 = v945;
													break 'b47;
												}
											} else {
												v870 = v945;
												break 'b47;
											}
										}
									}
								} else {
									v870 = splat64(0u64 as u64);
									break 'b47;
								}
							}
							if v303 {
								(v1036, v1037, v1038, v1039, v1040) = (v302, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), v228);
								'l59: loop {
									'b78: {
										v1041 = any(&v1036);
										if v1041 {
											v1046 = clt_r(v1037, v184);
											v1047 = and_r(v1036, v1046);
											v1048 = any(&v1047);
											if v1048 {
												'b98: {
													v1051 = (l64(v164)[first(&v1047)] as u64);
													v1052 = (l64(v173)[first(&v1047)] as u64);
													v1053 = (l64(v176)[first(&v1047)] as u64);
													v1054 = (words1(v1037)[first(&v1047)] as u32);
													v1055 = (words1(v180)[first(&v1047)] as u32);
													v1056 = (words1(v182)[first(&v1047)] as u32);
													v1057 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1051, v1052, v1053, v1054, v1055, v1056);
													v1058 = (v1057 == 4294967295u32);
													if v1058 {
														v1066 = splat(if v1058 { u32::MAX } else { 0 });
														break 'b98;
													} else {
														v1062 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1051, v1052, v1053, v1054, v1055);
														v1064 = bsl_r(v1047, ceq_r(v1062, R([vdupq_n_u32(0); 1])), splat(if v1058 { u32::MAX } else { 0 }));
														v1066 = v1064;
														break 'b98;
													}
												}
												'b123: {
													v1067 = v1066;
													v1068 = and_r(v1047, v1067);
													v1069 = bic_r(v1047, v1068);
													v1070 = bic_r(v1069, v301);
													v1071 = any(&v1070);
													if v1071 {
														v1074 = lda_u32(add64(v176, splat64(324u64 as u64)), v1070);
														v1075 = bsl_r(v1070, v1074, v1038);
														v1080 = bsl_r(v1070, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1075, v1037), splat(3u32 as u32)))), v1039);
														v1082 = add64(v176, cat_w(v1080, R([vdupq_n_u32(0); 1])));
														sta_u32(v1082, v1070, orr_r(splat(1610612736u32 as u32), v1040));
														v1086 = bsl_r(v1070, add_r(v1040, splat(1u32 as u32)), v1040);
														(v1089, v1090, v1091) = (v1075, v1080, v1086);
														break 'b123;
													} else {
														(v1089, v1090, v1091) = (v1038, v1039, v1040);
														break 'b123;
													}
												}
												v1092 = bic_r(v1047, v301);
												v1093 = any(&v1092);
												if v1093 {
													v1096 = bsl_r(v1092, add_r(v1037, splat(1u32 as u32)), v1037);
													(v1036, v1037, v1038, v1039, v1040) = (v1092, v1096, v1089, v1090, v1091);
													continue 'l59;
												} else {
													v1043 = v1091;
													break 'b78;
												}
											} else {
												v1043 = v1040;
												break 'b78;
											}
										} else {
											v1043 = v1040;
											break 'b78;
										}
									}
									if v303 {
										'b113: {
											sta_u32(add64(v284, splat64(320u64 as u64)), v302, v1043);
											if v303 {
												(v1103, v1104, v1105, v1106, v1107) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v870);
												'l112: loop {
													(v1113, v1114, v1115) = (v302, splat(0u32 as u32), splat(0u32 as u32));
													'l124: loop {
														'b141: {
															v1116 = any(&v1113);
															if v1116 {
																v1127 = clt_r(v1114, v184);
																v1128 = and_r(v1113, v1127);
																v1129 = any(&v1128);
																if v1129 {
																	'b156: {
																		v1132 = (l64(v164)[first(&v1128)] as u64);
																		v1133 = (l64(v173)[first(&v1128)] as u64);
																		v1134 = (l64(v176)[first(&v1128)] as u64);
																		v1135 = (words1(v1114)[first(&v1128)] as u32);
																		v1136 = (words1(v180)[first(&v1128)] as u32);
																		v1137 = (words1(v182)[first(&v1128)] as u32);
																		v1138 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1128, v1132, v1133, v1134, v1135, v1136, v1137);
																		v1139 = (v1138 == v1103);
																		if v1139 {
																			v1142 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1128, v1132, v1133, v1134, v1135, v1136);
																			v1144 = bsl_r(v1128, ceq_r(v1142, R([vdupq_n_u32(0); 1])), splat(if v1139 { u32::MAX } else { 0 }));
																			v1147 = v1144;
																			break 'b156;
																		} else {
																			v1147 = splat(if v1139 { u32::MAX } else { 0 });
																			break 'b156;
																		}
																	}
																	v1148 = v1147;
																	v1149 = and_r(v1128, v1148);
																	v1151 = bsl_r(v1149, add_r(v1115, splat(1u32 as u32)), v1115);
																	v1152 = bic_r(v1128, v301);
																	v1153 = any(&v1152);
																	if v1153 {
																		v1156 = bsl_r(v1152, add_r(v1114, splat(1u32 as u32)), v1114);
																		(v1113, v1114, v1115) = (v1152, v1156, v1151);
																		continue 'l124;
																	} else {
																		v1118 = v1151;
																		break 'b141;
																	}
																} else {
																	v1118 = v1115;
																	break 'b141;
																}
															} else {
																v1118 = v1115;
																break 'b141;
															}
														}
														'b158: {
															v1120 = ceq_r(v1118, splat(0u32 as u32));
															v1121 = and_r(v302, v1120);
															v1122 = bic_r(v302, v1121);
															v1123 = bic_r(v1122, v301);
															v1124 = any(&v1123);
															if v1124 {
																v1163 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v1103) as u64)).wrapping_mul(4u64)) as u64)), v1123);
																v1164 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v88, v1163);
																v1165 = (words1(v1118)[first(&v1123)] as u32);
																v1166 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v1164, v1165);
																v1168 = ceq_r(v1166, splat(4294967295u32 as u32));
																v1169 = and_r(v1123, v1168);
																v1170 = bic_r(v1123, v1168);
																v1172 = bsl_r(v1170, v1166, bsl_r(v1169, splat(268435455u32 as u32), v1104));
																(v1180, v1181, v1182, v1183, v1184, v1185) = (v1123, splat(0u32 as u32), v1105, v1106, v1172, v1107);
																'l157: loop {
																	v1186 = any(&v1180);
																	if v1186 {
																		v1189 = clt_r(v1181, v184);
																		v1190 = and_r(v1180, v1189);
																		v1191 = any(&v1190);
																		if v1191 {
																			'b198: {
																				v1194 = (l64(v164)[first(&v1190)] as u64);
																				v1195 = (l64(v173)[first(&v1190)] as u64);
																				v1196 = (l64(v176)[first(&v1190)] as u64);
																				v1197 = (words1(v1181)[first(&v1190)] as u32);
																				v1198 = (words1(v180)[first(&v1190)] as u32);
																				v1199 = (words1(v182)[first(&v1190)] as u32);
																				v1200 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1190, v1194, v1195, v1196, v1197, v1198, v1199);
																				v1201 = (v1200 != v1103);
																				if v1201 {
																					v1208 = splat(if v1201 { u32::MAX } else { 0 });
																					break 'b198;
																				} else {
																					v1205 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1190, v1194, v1195, v1196, v1197, v1198);
																					v1206 = bsl_r(v1190, v1205, splat(if v1201 { u32::MAX } else { 0 }));
																					v1208 = v1206;
																					break 'b198;
																				}
																			}
																			'b209: {
																				v1209 = v1208;
																				v1210 = and_r(v1190, v1209);
																				v1211 = bic_r(v1190, v1210);
																				v1212 = bic_r(v1211, v301);
																				v1213 = any(&v1212);
																				if v1213 {
																					v1216 = lda_u32(add64(v176, splat64(324u64 as u64)), v1212);
																					v1217 = bsl_r(v1212, v1216, v1182);
																					v1222 = bsl_r(v1212, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1217, v1181), splat(3u32 as u32)))), v1183);
																					v1224 = add64(v176, cat_w(v1222, R([vdupq_n_u32(0); 1])));
																					sta_u32(v1224, v1212, orr_r(splat(1610612736u32 as u32), v1184));
																					v1228 = cne_r(v1184, splat(268435455u32 as u32));
																					v1229 = and_r(v1212, v1228);
																					v1231 = bsl_r(v1229, add_r(v1184, splat(1u32 as u32)), v1184);
																					v1233 = bsl_w(v1229, add64(v1185, splat64(1u64 as u64)), v1185);
																					(v1236, v1237, v1238, v1239) = (v1217, v1222, v1231, v1233);
																					break 'b209;
																				} else {
																					(v1236, v1237, v1238, v1239) = (v1182, v1183, v1184, v1185);
																					break 'b209;
																				}
																			}
																			v1240 = bic_r(v1190, v301);
																			v1241 = any(&v1240);
																			if v1241 {
																				v1244 = bsl_r(v1240, add_r(v1181, splat(1u32 as u32)), v1181);
																				(v1180, v1181, v1182, v1183, v1184, v1185) = (v1240, v1244, v1236, v1237, v1238, v1239);
																				continue 'l157;
																			} else {
																				(v1175, v1176, v1177, v1178) = (v1172, v1236, v1237, v1239);
																				break 'b158;
																			}
																		} else {
																			(v1175, v1176, v1177, v1178) = (v1172, v1182, v1183, v1185);
																			break 'b158;
																		}
																	} else {
																		(v1175, v1176, v1177, v1178) = (v1172, v1182, v1183, v1185);
																		break 'b158;
																	}
																}
															} else {
																(v1175, v1176, v1177, v1178) = (v1104, v1105, v1106, v1107);
																break 'b158;
															}
														}
														if v303 {
															v1247 = v1103.wrapping_add(1u32);
															if v303 {
																if ((v1247 < 8u32)) {
																	(v1103, v1104, v1105, v1106, v1107) = (v1247, v1175, v1176, v1177, v1178);
																	continue 'l112;
																} else {
																	v1109 = v1178;
																	break 'b113;
																}
															} else {
																v1109 = v1178;
																break 'b113;
															}
														} else {
															v1109 = v1178;
															break 'b113;
														}
													}
												}
											} else {
												v1109 = v870;
												break 'b113;
											}
										}
										if v303 {
											v1255 = add64(v284, splat64(344u64 as u64));
											v1256 = lda_u64(v1255, v302);
											sta_u64(v1255, v302, add64(v1256, v1109));
											return ;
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
	} else {
		i7c5037a1ec95ec98(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d9b10d397fc335(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
		i9bc30fa6d0e90240(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic21207638c36e3cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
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
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic24ec9e37bec61e3(cx: Cx) {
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
	i08d0c7eec9f7d911(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic28542c9766663ab(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v11: R<1>;
	v0 = k;
	v5 = fla(cx.fp as u64 + 6400, 368);
	v6 = (cx.fp as u64 + 18176);
	ie7da0fbc26c4700a(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, a2, a3);
	v8 = (cx.fp as u64 + 60928);
	{ let f = [(v8 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v6 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6400), iota(0), 368), [(v6 as u64); 8], &v0, 368);
	v11 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v5);
	return v11;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2892f349fd69630(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i091d945ca3701af2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `semi_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2c9ee1c3a62e21b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a1)[first(&v2)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v2)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i147f3716015ec367(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
			v28 = v27;
			v29 = and_r(v2, v28);
			v30 = bic_r(v2, v29);
			v31 = any(&v30);
			if v31 {
				v37 = i147f3716015ec367(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, a2, false, a3, a4);
				v38 = v37;
				v39 = bic_r(v30, v38);
				v41 = bsl_r(v30, bsl_r(v39, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
				v35 = v41;
				break 'b5;
			} else {
				v35 = splat((1i64 as i32) as u32);
				break 'b5;
			}
		} else {
			v33 = idd835e18f4380bfa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, v15, a2, a3, v20);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `wv_run_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d192c18dd2472b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v23: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	v1 = k;
	v7 = 0u32;
	v13 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v14 = i2ea4dad9c708f397(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v13, a1);
	(v16, v17, v18, v19, v20) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(if true { u32::MAX } else { 0 }), splat(v7 as u32));
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v25 = add_r(a1, splat(8u32 as u32));
				v28 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v16, v25), 1);
				v29 = bsl_r(v16, v28, v18);
				v32 = and_r(clt_r(v17, v29), v19);
				v33 = and_r(v16, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v40 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v17.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
						v41 = and_r(v33, v40);
						v42 = any(&v41);
						if v42 {
							v45 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v41, splat64(a2 as u64), a3, v17);
							v50 = bsl_r(v41, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v17)))), v20);
							v51 = id8348396dbf8bcd0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v41, a0, v50);
							v53 = bsl_r(v41, eq64(v45, v51), v19);
							(v56, v57) = (v53, v50);
							break 'b9;
						} else {
							(v56, v57) = (v19, v20);
							break 'b9;
						}
					}
					if v34 {
						v60 = bsl_r(v33, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19, v20) = (v33, v60, v29, v56, v57);
						continue 'l1;
					} else {
						v23 = v56;
						break 'b6;
					}
				} else {
					v23 = v19;
					break 'b6;
				}
			} else {
				v23 = v19;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic319fe6270d65825(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i9fd2d26ffd32fd7d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = ib208c9d62ee5ee03(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic31a0f9b0c294288(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	'b3: {
		v6 = k;
		v15 = fla(cx.fp as u64 + 7424, 216);
		v16 = fla(cx.fp as u64 + 14336, 216);
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a1, a2, false);
		v18 = fla(cx.fp as u64 + 60416, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v6, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v6, 216);
		v21 = fla(cx.fp as u64 + 21248, 64);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v23);
		v25 = fla(cx.fp as u64 + 7636, 216);
		v26 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v27 = fla(cx.fp as u64 + 23296, 64);
		v29 = splat(if ((v24 == v24)) { u32::MAX } else { 0 });
		v30 = bic_r(v6, v29);
		v31 = any(&v30);
		if v31 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, splat64(v24 as u64), v26);
			v34 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v6, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v24, v26);
			v38 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v6, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v6, 64);
		v42 = (((v22 as u64)) as *const u32).read_unaligned();
		v43 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v42);
		v44 = fla(cx.fp as u64 + 40448, 64);
		cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v6, 64);
		v46 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
		v48 = lda_u32(add64(v46, splat64(8u64 as u64)), v6);
		v50 = cne_r(v48, splat(0u32 as u32));
		v51 = and_r(v6, v50);
		v52 = bic_r(v6, v51);
		v53 = any(&v52);
		if v53 {
			'b9: {
				v55 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v52, 64);
				v57 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v52);
				v60 = add64(v55, splat64(24u64 as u64));
				v61 = lda_u32(v60, v52);
				v63 = cge_r(v61, v59);
				v64 = and_r(v52, v63);
				v65 = bic_r(v52, v64);
				v66 = any(&v65);
				if v66 {
					v71 = mul_r(splat(16u32 as u32), v61);
					sta_u32(v60, v65, v71);
					v73 = add64(v55, splat64(28u64 as u64));
					v74 = lda_u32(v73, v65);
					sta_u32(v73, v65, eor_r(v74, splat(1u32 as u32)));
					v78 = bsl_r(v65, clt_r(v71, v59), splat(if false { u32::MAX } else { 0 }));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			'b12: {
				v82 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v83 = fla(cx.fp as u64 + 26112, 216);
				v84 = (l64(v15)[first(&v52)] as u64);
				v86 = eq64(v15, splat64(v84 as u64));
				v87 = bic_r(v52, v86);
				v88 = any(&v87);
				if v88 {
					icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v52, v15);
					v91 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v52, 216);
					break 'b12;
				} else {
					icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v52, v84);
					v95 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v52, 216);
					break 'b12;
				}
			}
			'b15: {
				v98 = ld_u32(((cx.fp as u64 + 26112)) as *const u8, iota(0), 216);
				v99 = fla(cx.fp as u64 + 33024, 216);
				if v88 {
					icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v52, v15);
					v102 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v52, 216);
					break 'b15;
				} else {
					icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v52, v84);
					v106 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v52, 216);
					break 'b15;
				}
			}
			'b18: {
				v110 = ld_u32(((cx.fp as u64 + 33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v111 = add_r(v98, v110);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v52, 64);
				v113 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v115 = lda_u32(add64(v113, splat64(4u64 as u64)), v52);
				v116 = mul_r(v111, v115);
				v117 = add64(v82, splat64(32u64 as u64));
				v118 = lda_u32(v117, v52);
				v120 = cge_r(v118, v116);
				v121 = and_r(v52, v120);
				v122 = bic_r(v52, v121);
				v123 = any(&v122);
				if v123 {
					v125 = mul_r(splat(16u32 as u32), v118);
					sta_u32(v117, v122, v125);
					v127 = add64(v82, splat64(36u64 as u64));
					v128 = lda_u32(v127, v122);
					sta_u32(v127, v122, eor_r(v128, splat(1u32 as u32)));
					v132 = bsl_r(v122, clt_r(v125, v116), splat(if false { u32::MAX } else { 0 }));
					v135 = v132;
					break 'b18;
				} else {
					v135 = splat(if false { u32::MAX } else { 0 });
					break 'b18;
				}
			}
			v137 = bsl_r(v52, orr_r(v81, v135), splat(if false { u32::MAX } else { 0 }));
			v69 = v137;
			break 'b8;
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v69;
}

/// `k0_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3545a676de93df4(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v7 = (cx.fp as u64 + 2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64 + 2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64 + 2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64 + 2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = if3fbb86de4713342(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic362ecc0ed5000ce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(v23, v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v23)))), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), v27);
						if v38 {
							v63 = bsl_r(v37, add_r(v23, splat(1u32 as u32)), v23);
							(v22, v23, v24, v25, v26, v27) = (v37, v63, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v18 = i2ea4dad9c708f397(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

