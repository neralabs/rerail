//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7c1d09de7ac30e2(cx: Cx) {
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
	icc39a1fa2d350c27(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia805007b72a79096(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i7bf4ec59e28c0dbc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `src_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia829197f52aab43f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, a1);
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, a1, v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ida8cac55919fe071(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v34, a0, v19, a2);
							v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v38.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v40 = ceq_r(v38, splat((0i64 as i32) as u32));
							v44 = bsl_r(v34, orr_r(v39, and_r(v40, clt_r(v19, a2))), v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v57 = bsl_r(v28, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v28, v57, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `refs_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia85dca79676c7a0e(cx: Cx) {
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
	iff2c89f13b234e2b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia887dc7e73320c2d(cx: Cx) {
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
	i7f15508f8469dc8c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89b205fa986b57c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8c7758529eb53a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v17 as u32));
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v22 = (l64(v18)[first(&v2)] as u64);
		v24 = eq64(v18, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v22, v20);
			v33 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
	v37 = (((v16 as u64)) as *const u32).read_unaligned();
	v38 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v37 as u32));
	v39 = fla(cx.fp as u64 + 25600, 64);
	cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v41 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
	v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
	v45 = cne_r(v43, splat(0u32 as u32));
	v46 = bic_r(v2, v45);
	return bsl_r(v46, splat(1u32 as u32), splat(0u32 as u32));
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ebd6f039733add(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	'b5: {
		v2 = k;
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a3)[first(&v2)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 7424, 208);
				v29 = fla(cx.fp as u64 + 14080, 208);
				v30 = any(&v20);
				if v30 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v17, a1, a2, true);
					v41 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v45 = fla(cx.fp as u64 + 20736, 64);
				v46 = a1.wrapping_add(4u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v47 as u32));
				v49 = fla(cx.fp as u64 + 7628, 208);
				v50 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v51 = fla(cx.fp as u64 + 22784, 64);
				v52 = (l64(v48)[first(&v2)] as u64);
				v54 = eq64(v48, splat64(v52 as u64));
				v55 = bic_r(v2, v54);
				v56 = any(&v55);
				if v56 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v50);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v52, v50);
					v63 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v67 = (((v46 as u64)) as *const u32).read_unaligned();
			v68 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v67 as u32));
			v69 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v71 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v2);
			v75 = cne_r(v73, splat(0u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = any(&v76);
			if v77 {
				'b14: {
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
					v80 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v82 = lda_u32(add64(v80, splat64(0u64 as u64)), v76);
					v83 = fla(cx.fp as u64 + 25088, 216);
					v84 = (l64(v28)[first(&v76)] as u64);
					v86 = eq64(v28, splat64(v84 as u64));
					v87 = bic_r(v76, v86);
					v88 = any(&v87);
					if v88 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v92 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b14;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v96 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b14;
					}
				}
				'b17: {
					v99 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v100 = fla(cx.fp as u64 + 32000, 216);
					if v88 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v103 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b17;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v107 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b17;
					}
				}
				v111 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
				v114 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v76);
				v117 = mul_r(v112, v116);
				v119 = cgt_r(v82, v117);
				v120 = bic_r(v76, v119);
				v121 = bsl_r(v120, v117, v82);
				v122 = fla(cx.fp as u64 + 7608, 208);
				v123 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v124 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v123);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
				v126 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v128 = lda_u32(add64(v126, splat64(4u64 as u64)), v76);
				v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v128, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v133, v134) = (v76, splat(1u32 as u32));
				'l18: loop {
					'b23: {
						v135 = any(&v133);
						if v135 {
							v145 = clt_r(v134, v131);
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								v151 = bsl_r(v146, mul_r(v134, splat(2u32 as u32)), v134);
								(v133, v134) = (v146, v151);
								continue 'l18;
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					v137 = mul_r(v124, v134);
					v139 = cgt_r(v121, v137);
					v140 = bic_r(v76, v139);
					v142 = bsl_r(v76, bsl_r(v140, v137, v121), splat(0u32 as u32));
					v34 = v142;
					break 'b5;
				}
			} else {
				v34 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i6197c6fa8bf1ad6b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, a2, v21, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ec64c0e5ff0367(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v12), 4);
	v17 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia91e9e7bfe5b3831(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ie09c2592bc0c9afd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `probe_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia956cc8ef27d6d2c(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: i64;
	let mut v36: i64;
	'b5: {
		v2 = k;
		v12 = a0.wrapping_add(176u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		if ((v13 == 0u64)) {
			if ((a1 == 0u32)) {
				v33 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v30 = splat64(v33 as u64);
				break 'b5;
			} else {
				v36 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v30 = splat64(v36 as u64);
				break 'b5;
			}
		} else {
			v18 = (((v12 as u64)) as *const u64).read_unaligned();
			v20 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
			v22 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
			v28 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v18, splat(v20 as u32), splat(((((v22.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)) as u32));
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9659bf200b4a05e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: u64;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v297: R<2>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: u64;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v327: R<2>;
	let mut v331: R<2>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v343: R<2>;
	let mut v344: u64;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: u64;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v357: R<2>;
	let mut v361: R<2>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 143360);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 208);
					v128 = fla(cx.fp as u64 + 26624, 208);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v53, v129, v130, true);
					v132 = fla(cx.fp as u64 + 145920, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 145920), iota(0), 208), &v124, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 129536, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 129536), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 129536, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 129536), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(12u64 as u64)), v124);
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 126464, 64);
					cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 40960, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 152064, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 152064), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 152064, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 152064), iota(0), 104), &v124, 104);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v191 = fla(cx.fp as u64 + 37656, 104);
					v192 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v193 = fla(cx.fp as u64 + 37660, 104);
					v194 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v196 = lda_u32(add64(v190, splat64(36u64 as u64)), v124);
					v198 = cne_r(v196, splat(0u32 as u32));
					v199 = bic_r(v124, v198);
					v200 = bsl_r(v199, v192, v194);
					v201 = fla(cx.fp as u64 + 20152, 208);
					v202 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
					v203 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v202);
					cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v205 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
					v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v124);
					v210 = clt_r(v95, mul_r(v203, v207));
					v211 = and_r(v124, v210);
					v212 = any(&v211);
					if v212 {
						'b21: {
							v214 = fla(cx.fp as u64 + 44544, 472);
							v215 = (l64(v127)[first(&v211)] as u64);
							v217 = eq64(v127, splat64(v215 as u64));
							v218 = bic_r(v211, v217);
							v219 = (l64(v159)[first(&v211)] as u64);
							v221 = eq64(v159, splat64(v219 as u64));
							v222 = bic_r(v211, v221);
							v223 = orr_r(v218, v222);
							v224 = any(&v223);
							if v224 {
								i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v211, v127, v159);
								v237 = fla(cx.fp as u64 + 163328, 472);
								cpy(at((cx.fp as u64 + 44544), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v211, 472);
								break 'b21;
							} else {
								i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v211, v215, v219);
								v241 = fla(cx.fp as u64 + 163328, 472);
								cpy(at((cx.fp as u64 + 44544), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v211, 472);
								break 'b21;
							}
						}
						ibe72a53a8597e7cb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v211, v127, v159, v214, v95);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v228 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
					v230 = lda_u32(add64(v228, splat64(0u64 as u64)), v124);
					v232 = clt_r(v95, v230);
					v233 = and_r(v124, v232);
					v234 = any(&v233);
					if v234 {
						i53645c0b4fcecd78(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v233, v127, v135, v159, v95);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v249 = fla(cx.fp as u64 + 59648, 216);
					v250 = any(&v177);
					if v250 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v127);
						v253 = fla(cx.fp as u64 + 141824, 216);
						cpy(at((cx.fp as u64 + 59648), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v124, 216);
						break 'b27;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v174);
						v257 = fla(cx.fp as u64 + 141824, 216);
						cpy(at((cx.fp as u64 + 59648), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v124, 216);
						break 'b27;
					}
				}
				'b30: {
					v260 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 216);
					v261 = fla(cx.fp as u64 + 66560, 216);
					if v250 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v127);
						v264 = fla(cx.fp as u64 + 141824, 216);
						cpy(at((cx.fp as u64 + 66560), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v124, 216);
						break 'b30;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v174);
						v268 = fla(cx.fp as u64 + 141824, 216);
						cpy(at((cx.fp as u64 + 66560), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v124, 216);
						break 'b30;
					}
				}
				'b35: {
					v272 = ld_u32(((cx.fp as u64 + 66560).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v273 = add_r(v260, v272);
					cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v275 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
					v277 = lda_u32(add64(v275, splat64(4u64 as u64)), v124);
					v280 = clt_r(v95, mul_r(v273, v277));
					v281 = and_r(v124, v280);
					v282 = any(&v281);
					if v282 {
						'b36: {
							v284 = fla(cx.fp as u64 + 73472, 472);
							v285 = (l64(v127)[first(&v281)] as u64);
							v287 = eq64(v127, splat64(v285 as u64));
							v288 = bic_r(v281, v287);
							v289 = (l64(v159)[first(&v281)] as u64);
							v291 = eq64(v159, splat64(v289 as u64));
							v292 = bic_r(v281, v291);
							v293 = orr_r(v288, v292);
							v294 = any(&v293);
							if v294 {
								i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v281, v127, v159);
								v300 = fla(cx.fp as u64 + 163328, 472);
								cpy(at((cx.fp as u64 + 73472), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v281, 472);
								break 'b36;
							} else {
								i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v281, v285, v289);
								v304 = fla(cx.fp as u64 + 163328, 472);
								cpy(at((cx.fp as u64 + 73472), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v281, 472);
								break 'b36;
							}
						}
						id2b07110d1ea374b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v281, v159, v160, v284, v200, v95);
						break 'b35;
					} else {
						break 'b35;
					}
				}
				'b39: {
					v297 = fla(cx.fp as u64 + 88576, 216);
					if v250 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v127);
						v310 = fla(cx.fp as u64 + 141824, 216);
						cpy(at((cx.fp as u64 + 88576), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v124, 216);
						break 'b39;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v174);
						v314 = fla(cx.fp as u64 + 141824, 216);
						cpy(at((cx.fp as u64 + 88576), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v124, 216);
						break 'b39;
					}
				}
				'b42: {
					v317 = ld_u32(((cx.fp as u64 + 88576)) as *const u8, iota(0), 216);
					v318 = fla(cx.fp as u64 + 95488, 472);
					v319 = (l64(v159)[first(&v124)] as u64);
					v321 = eq64(v159, splat64(v319 as u64));
					v322 = bic_r(v124, v321);
					v323 = orr_r(v177, v322);
					v324 = any(&v323);
					if v324 {
						i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v127, v159);
						v327 = fla(cx.fp as u64 + 163328, 472);
						cpy(at((cx.fp as u64 + 95488), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v124, 472);
						break 'b42;
					} else {
						i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v174, v319);
						v331 = fla(cx.fp as u64 + 163328, 472);
						cpy(at((cx.fp as u64 + 95488), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v124, 472);
						break 'b42;
					}
				}
				v335 = ld_u32(((cx.fp as u64 + 95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
				v339 = clt_r(v95, mul_r(v317, add_r(v335, splat(1u32 as u32))));
				v340 = and_r(v124, v339);
				v341 = any(&v340);
				if v341 {
					'b47: {
						v343 = fla(cx.fp as u64 + 110592, 472);
						v344 = (l64(v127)[first(&v340)] as u64);
						v346 = eq64(v127, splat64(v344 as u64));
						v347 = bic_r(v340, v346);
						v348 = (l64(v159)[first(&v340)] as u64);
						v350 = eq64(v159, splat64(v348 as u64));
						v351 = bic_r(v340, v350);
						v352 = orr_r(v347, v351);
						v353 = any(&v352);
						if v353 {
							i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v340, v127, v159);
							v357 = fla(cx.fp as u64 + 163328, 472);
							cpy(at((cx.fp as u64 + 110592), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v340, 472);
							break 'b47;
						} else {
							i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v340, v344, v348);
							v361 = fla(cx.fp as u64 + 163328, 472);
							cpy(at((cx.fp as u64 + 110592), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v340, 472);
							break 'b47;
						}
					}
					ic9b414e5aa5ca8b3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v340, v159, v160, v343, v200, v95);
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
		ic4011ab6f39fa573(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a1fa2691c0327d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, splat(v17 as u32), a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa3d868a4c00a89d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 80896, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 80896), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v19 as u32));
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v24 = (l64(v20)[first(&v2)] as u64);
		v26 = eq64(v20, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = any(&v27);
		if v28 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v20, v22);
			v31 = fla(cx.fp as u64 + 64512, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v24, v22);
			v35 = fla(cx.fp as u64 + 64512, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v39 = (((v18 as u64)) as *const u32).read_unaligned();
		v40 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v39 as u32));
		v41 = fla(cx.fp as u64 + 61440, 64);
		cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v43 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = bic_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			'b9: {
				cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v48, 64);
				v52 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v48);
				v55 = fla(cx.fp as u64 + 25088, 216);
				v56 = (l64(v11)[first(&v48)] as u64);
				v58 = eq64(v11, splat64(v56 as u64));
				v59 = bic_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v11);
					v66 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b9;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v56);
					v70 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b9;
				}
			}
			'b12: {
				v73 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v74 = fla(cx.fp as u64 + 32000, 216);
				if v60 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v11);
					v77 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b12;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v56);
					v81 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b12;
				}
			}
			'b15: {
				v85 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v86 = add_r(v73, v85);
				cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v48, 64);
				v88 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v90 = lda_u32(add64(v88, splat64(4u64 as u64)), v48);
				v91 = mul_r(v86, v90);
				v93 = cgt_r(v54, v91);
				v94 = bic_r(v48, v93);
				v95 = bsl_r(v94, v91, v54);
				v96 = fla(cx.fp as u64 + 38912, 216);
				if v60 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v11);
					v99 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b15;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v56);
					v103 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b15;
				}
			}
			'b18: {
				v106 = ld_u32(((cx.fp as u64 + 38912)) as *const u8, iota(0), 216);
				v107 = fla(cx.fp as u64 + 45824, 472);
				v108 = (l64(v40)[first(&v48)] as u64);
				v110 = eq64(v40, splat64(v108 as u64));
				v111 = bic_r(v48, v110);
				v112 = orr_r(v59, v111);
				v113 = any(&v112);
				if v113 {
					i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v11, v40);
					v116 = fla(cx.fp as u64 + 98304, 472);
					cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v48, 472);
					break 'b18;
				} else {
					i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v56, v108);
					v120 = fla(cx.fp as u64 + 98304, 472);
					cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v48, 472);
					break 'b18;
				}
			}
			v124 = ld_u32(((cx.fp as u64 + 45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v126 = mul_r(v106, add_r(v124, splat(1u32 as u32)));
			v128 = cgt_r(v95, v126);
			v129 = bic_r(v48, v128);
			v130 = bsl_r(v129, v126, v95);
			v131 = fla(cx.fp as u64 + 7608, 208);
			v132 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
			v133 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v132);
			cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v48, 64);
			v135 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
			v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v48);
			v138 = mul_r(v133, v137);
			v140 = cgt_r(v130, v138);
			v141 = bic_r(v48, v140);
			v143 = bsl_r(v48, bsl_r(v141, v138, v130), splat(0u32 as u32));
			v63 = v143;
			break 'b8;
		} else {
			v63 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v63;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa49933f0b248bb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: i64;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: i64;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v225: R<2>;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v266: R<2>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v262: R<1>;
	let mut v264: R<2>;
	'b5: {
		v2 = k;
		v30 = (l64(a0)[first(&v2)] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2)] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ceq_r(a5, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = bic_r(v2, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ceq_r(a3, splat(6u32 as u32));
				v53 = and_r(v44, v52);
				v54 = add64(a1, splat64(16u64 as u64));
				v55 = lda_u64(v54, v53);
				v56 = ceq_r(a5, splat(1u32 as u32));
				v57 = v56;
				v58 = bic_r(v53, v57);
				v62 = lda_u32(add64(v55, cat_w(bsl_r(v58, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v64 = bsl_w(v53, cat_w(v62, R([vdupq_n_u32(0); 1])), a2);
				v65 = orr_r(v43, v53);
				v66 = bic_r(v44, v65);
				v67 = any(&v66);
				if v67 {
					'b10: {
						v70 = cle_r(a3, splat(1u32 as u32));
						v71 = ceq_r(a5, splat(2u32 as u32));
						v73 = and_r(v70, v71);
						v74 = and_r(v66, v73);
						v75 = any(&v74);
						if v75 {
							v78 = i90dbcd89446953e5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v74, a1, a4);
							v84 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 1]))), v74);
							v86 = bsl_w(v74, cat_w(v84, R([vdupq_n_u32(0); 1])), v64);
							v87 = orr_r(v65, v74);
							(v90, v91) = (v87, v86);
							break 'b10;
						} else {
							(v90, v91) = (v65, v64);
							break 'b10;
						}
					}
					v92 = bic_r(v66, v90);
					v93 = any(&v92);
					if v93 {
						'b15: {
							v95 = ceq_r(a3, splat(0u32 as u32));
							v96 = ceq_r(a5, splat(3u32 as u32));
							v98 = and_r(v95, v96);
							v99 = and_r(v92, v98);
							v100 = any(&v99);
							if v100 {
								v103 = add64(a1, splat64(8u64 as u64));
								v104 = lda_u64(v103, v99);
								v105 = add64(a1, splat64(32u64 as u64));
								v106 = lda_u64(v103, v99);
								v107 = i1d40c4dbb24a2156(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
								v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 1])), v91);
								v110 = orr_r(v90, v99);
								(v113, v114) = (v110, v109);
								break 'b15;
							} else {
								(v113, v114) = (v90, v91);
								break 'b15;
							}
						}
						v115 = bic_r(v92, v113);
						v116 = any(&v115);
						if v116 {
							'b20: {
								v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
								v121 = and_r(v115, v120);
								v122 = any(&v121);
								if v122 {
									v125 = add64(a1, splat64(8u64 as u64));
									v126 = lda_u64(v125, v121);
									v127 = add64(a1, splat64(32u64 as u64));
									v128 = lda_u64(v125, v121);
									v129 = i2e8ad213afe1ad63(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
									v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 1])), v114);
									v132 = orr_r(v113, v121);
									(v135, v136) = (v132, v131);
									break 'b20;
								} else {
									(v135, v136) = (v113, v114);
									break 'b20;
								}
							}
							v137 = bic_r(v115, v135);
							v138 = any(&v137);
							if v138 {
								'b25: {
									v140 = ceq_r(a3, splat(2u32 as u32));
									v141 = ceq_r(a3, splat(3u32 as u32));
									v144 = and_r(orr_r(v140, v141), v56);
									v145 = and_r(v137, v144);
									v146 = any(&v145);
									if v146 {
										v149 = ic3b6a532e581a012(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v145, a1, a4);
										v151 = ceq_r(v149, splat(4294967295u32 as u32));
										v152 = bic_r(v145, v151);
										v153 = ((-1i64 as i32) as i64);
										v156 = bsl_w(v145, bsl_w(v152, cat_w(v149, R([vdupq_n_u32(0); 1])), splat64(v153 as u64)), v136);
										v157 = orr_r(v135, v145);
										(v160, v161) = (v157, v156);
										break 'b25;
									} else {
										(v160, v161) = (v135, v136);
										break 'b25;
									}
								}
								v162 = bic_r(v137, v160);
								v163 = any(&v162);
								if v163 {
									'b30: {
										v166 = and_r(v140, v71);
										v167 = and_r(v162, v166);
										v168 = any(&v167);
										if v168 {
											v171 = i90dbcd89446953e5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v167, a1, a4);
											v180 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v171, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 1]))), v167);
											v182 = bsl_w(v167, cat_w(v180, R([vdupq_n_u32(0); 1])), v161);
											v183 = orr_r(v160, v167);
											(v186, v187) = (v183, v182);
											break 'b30;
										} else {
											(v186, v187) = (v160, v161);
											break 'b30;
										}
									}
									v188 = bic_r(v162, v186);
									v189 = any(&v188);
									if v189 {
										'b37: {
											v192 = and_r(v141, v96);
											v193 = and_r(v188, v192);
											v194 = any(&v193);
											if v194 {
												'b38: {
													v197 = ic3b6a532e581a012(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v193, a1, a4);
													v199 = ceq_r(v197, splat(4294967295u32 as u32));
													v200 = bic_r(v193, v199);
													v201 = ((-1i64 as i32) as i64);
													v202 = any(&v200);
													if v202 {
														v210 = i4bafb3079c969047(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v200, a1, v197, a4);
														v211 = bsl_w(v200, v210, splat64(v201 as u64));
														v214 = v211;
														break 'b38;
													} else {
														v214 = splat64(v201 as u64);
														break 'b38;
													}
												}
												v215 = bsl_w(v193, v214, v187);
												v216 = orr_r(v186, v193);
												(v205, v206) = (v216, v215);
												break 'b37;
											} else {
												(v205, v206) = (v186, v187);
												break 'b37;
											}
										}
										v207 = bic_r(v188, v205);
										v208 = any(&v207);
										if v208 {
											'b43: {
												v220 = and_r(ceq_r(a3, splat(4u32 as u32)), v71);
												v221 = and_r(v207, v220);
												v222 = any(&v221);
												if v222 {
													v225 = lda_u64(v54, v221);
													v230 = lda_u32(add64(v225, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v221);
													v232 = bsl_w(v221, cat_w(v230, R([vdupq_n_u32(0); 1])), v206);
													v233 = orr_r(v205, v221);
													(v236, v237) = (v233, v232);
													break 'b43;
												} else {
													(v236, v237) = (v205, v206);
													break 'b43;
												}
											}
											v238 = bic_r(v207, v236);
											v239 = any(&v238);
											if v239 {
												'b50: {
													v243 = and_r(ceq_r(a3, splat(5u32 as u32)), v71);
													v244 = and_r(v238, v243);
													v245 = any(&v244);
													if v245 {
														v248 = fla(cx.fp as u64 + 1536, 8);
														{ let i = words1(iota(0)); stj_u64(v244, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v250 = ib01c9821730f2215(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v244, a1, a4, v248);
														v251 = v250;
														v252 = and_r(v244, v251);
														v253 = ld64n((cx.fp as u64 + 1536) as u64);
														v254 = bsl_w(v252, v253, v237);
														v255 = orr_r(v236, v252);
														v256 = bic_r(v244, v255);
														v257 = any(&v256);
														if v257 {
															v266 = lda_u64(v54, v256);
															v273 = lda_u32(add64(v266, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v256);
															v275 = bsl_w(v256, cat_w(v273, R([vdupq_n_u32(0); 1])), v254);
															v276 = orr_r(v255, v256);
															(v260, v261) = (v276, v275);
															break 'b50;
														} else {
															(v260, v261) = (v255, v254);
															break 'b50;
														}
													} else {
														(v260, v261) = (v236, v237);
														break 'b50;
													}
												}
												v262 = bic_r(v238, v260);
												v264 = bsl_w(v262, cat_w(a4, R([vdupq_n_u32(0); 1])), v261);
												v49 = v264;
												break 'b5;
											} else {
												v49 = v237;
												break 'b5;
											}
										} else {
											v49 = v206;
											break 'b5;
										}
									} else {
										v49 = v187;
										break 'b5;
									}
								} else {
									v49 = v161;
									break 'b5;
								}
							} else {
								v49 = v136;
								break 'b5;
							}
						} else {
							v49 = v114;
							break 'b5;
						}
					} else {
						v49 = v91;
						break 'b5;
					}
				} else {
					v49 = v64;
					break 'b5;
				}
			} else {
				v49 = a2;
				break 'b5;
			}
		} else {
			v47 = i695620afad1b69b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30, v34, a2, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa49cebabffe174c(cx: Cx) {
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
	ic864ed6a890392e7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa5b5fe0fa022755(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v9: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	'b3: {
		v9 = k;
		v28 = fla(cx.fp as u64 + 7168, 104);
		{ let i = words1(iota(0)); stj_u64(v9, a0, |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 10496, 216);
		v31 = fla(cx.fp as u64 + 17408, 216);
		v32 = (l64(a1)[first(&v9)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
			v39 = fla(cx.fp as u64 + 44544, 216);
			cpy(at((cx.fp as u64 + 17408), iota(0), 216), at((cx.fp as u64 + 44544), iota(0), 216), &v9, 216);
			break 'b3;
		} else {
			i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, v32);
			v43 = fla(cx.fp as u64 + 44544, 216);
			cpy(at((cx.fp as u64 + 17408), iota(0), 216), at((cx.fp as u64 + 44544), iota(0), 216), &v9, 216);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 10496), iota(0), 216), at((cx.fp as u64 + 17408), iota(0), 216), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(204u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	v50 = fla(cx.fp as u64 + 10504, 216);
	v51 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla(cx.fp as u64 + 7176, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla(cx.fp as u64 + 7180, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla(cx.fp as u64 + 7184, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla(cx.fp as u64 + 7188, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla(cx.fp as u64 + 7192, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla(cx.fp as u64 + 7196, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64 + 7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla(cx.fp as u64 + 7232, 104);
	{ let i = words1(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla(cx.fp as u64 + 7236, 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7240, 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64 + 7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla(cx.fp as u64 + 7244, 104);
	v113 = fla(cx.fp as u64 + 10508, 216);
	v114 = ld_u32(((cx.fp as u64 + 10508)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64 + 7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla(cx.fp as u64 + 7248, 104);
	v117 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64 + 7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla(cx.fp as u64 + 7252, 104);
	v120 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64 + 7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla(cx.fp as u64 + 7256, 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla(cx.fp as u64 + 7260, 104);
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 7264, 104);
	v131 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla(cx.fp as u64 + 7268, 104);
	v141 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla(cx.fp as u64 + 7204, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64 + 7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64 + 7256)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla(cx.fp as u64 + 7208, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla(cx.fp as u64 + 7212, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64 + 7260)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla(cx.fp as u64 + 7216, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla(cx.fp as u64 + 7220, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64 + 7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla(cx.fp as u64 + 7224, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64 + 7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla(cx.fp as u64 + 7228, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64 + 7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla(cx.fp as u64 + 7200, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla(cx.fp as u64 + 25600, 104);
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 7168), iota(0), 104), &v9, 104);
	return ;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa7831fcb4501480(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = ia8ebd6f039733add(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i0334f2bfad613c02(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa788a8ee2b7a60f(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v3: u32;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v3 = 0u32;
	v6 = (l64(a0)[first(&v0)] as u64);
	v8 = eq64(a0, splat64(v6 as u64));
	v9 = bic_r(v0, v8);
	v10 = any(&v9);
	if v10 {
		v12 = lda_u32(a0, v0);
		(v16, v17, v18, v19) = (v0, v12, splat(v3 as u32), v2);
		'l3: loop {
			v20 = any(&v16);
			if v20 {
				v23 = cne_r(v17, splat(0u32 as u32));
				v24 = and_r(v16, v23);
				v25 = any(&v24);
				if v25 {
					v29 = { let a = l64(a0); let xs = words1(v17); let ys = words1(sub_r(v17, splat(1u32 as u32))); let b = bits(&v24); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v30 = bsl_r(v24, v29, v18);
					v32 = ceq_r(v30, v17);
					v33 = and_r(v24, v32);
					v34 = orr_r(v19, v33);
					v35 = bic_r(v24, v34);
					v36 = bsl_r(v35, v30, v17);
					(v16, v17, v18, v19) = (v35, v36, v30, v34);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		if344573cb2a06d5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
		return ;
	}
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaacd988392a5a60(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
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
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = if8ad99cb5a05f9cc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ibf5639eaf5ddb012(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ia1546f9eb8072ab7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaacc51cebad51172(cx: Cx) {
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
	i9dce0e171b17139c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab07f29a3387d927(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	v0 = k;
	v7 = 0u32;
	v16 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v0, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v34 = any(&v21);
		if v34 {
			v37 = clt_r(v22, v19);
			v38 = and_r(v21, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v42 = bsl_r(v38, v16, v23);
					v43 = add_r(v42, splat(4u32 as u32));
					v44 = mul_r(splat(5u32 as u32), v22);
					v47 = add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(0u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v24);
					v53 = cne_r(v51, a2);
					v54 = and_r(v38, v53);
					v55 = bic_r(v38, v54);
					v56 = any(&v55);
					if v56 {
						v59 = bsl_r(v55, v16, v25);
						v60 = add_r(v59, splat(4u32 as u32));
						v63 = add_r(v60, mul_r(splat(4u32 as u32), add_r(v44, splat(1u32 as u32))));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v63), 1);
						v67 = bsl_r(v55, v66, v26);
						v68 = bsl_r(v55, v16, v27);
						v69 = add_r(v68, splat(4u32 as u32));
						v72 = add_r(v69, mul_r(splat(4u32 as u32), add_r(v44, splat(2u32 as u32))));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v72), 1);
						v76 = bsl_r(v55, v75, v28);
						v77 = bsl_r(v55, v16, v29);
						v78 = add_r(v77, splat(4u32 as u32));
						v81 = add_r(v78, mul_r(splat(4u32 as u32), add_r(v44, splat(3u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
						v85 = bsl_r(v55, v84, v30);
						v86 = i61e96849dfee7ae7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v55, splat64(a3 as u64), a4, a2, v67);
						v91 = add_r(v85, mul_r(splat(4u32 as u32), and_r(and_r(v86, sub_r(v76, splat(1u32 as u32))), splat(536870911u32 as u32))));
						v93 = add64(splat64(a0 as u64), cat_w(v91, R([vdupq_n_u32(0); 1])));
						v95 = { let a = at(0u64.wrapping_add((a0 as u64)), v91, 1); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v55); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v96 = bsl_r(v55, v95, v31);
						v97 = bsl_r(v55, v16, v32);
						v98 = add_r(v97, splat(4u32 as u32));
						v101 = add_r(v98, mul_r(splat(4u32 as u32), add_r(v44, splat(4u32 as u32))));
						v104 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v101), 1);
						v105 = bsl_r(v55, v104, v33);
						v107 = add_r(v105, mul_r(splat(4u32 as u32), a4));
						{ let i = words1(v107); stj_u32(v55, v96, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v59, v67, v68, v76, v77, v85, v96, v97, v105);
						break 'b8;
					} else {
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v25, v26, v27, v28, v29, v30, v31, v32, v33);
						break 'b8;
					}
				}
				if v39 {
					v124 = bsl_r(v38, add_r(v22, splat(1u32 as u32)), v22);
					(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v38, v124, v42, v51, v113, v114, v115, v116, v117, v118, v119, v120, v121);
					continue 'l1;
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

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab0f1f6d5e633563(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v30);
				v58 = i82fdb49151d30da0(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = if19c5866b68d99b7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

