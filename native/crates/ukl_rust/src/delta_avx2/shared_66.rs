//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie394553c02447e07(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v73: R<2>;
	let mut v75: u64;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<2>;
	v2 = k;
	v19 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v22);
	v24 = fla((cx.fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = fla((cx.fp as u64).wrapping_add(11520), 80);
	ib31f8af395a9755b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v26);
	v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
	cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(27648), &v2, 80);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 144), at((cx.fp as u64).wrapping_add(11520), iota(0), 80), &v2, 80);
	v32 = fla((cx.fp as u64).wrapping_add(7008), 144);
	v33 = (cx.fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v34 as u32), |j| (((cx.fp as u64).wrapping_add(7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words1(iota(0)); stj_u32(v2, splat(v113 as u32), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v45 = fla((cx.fp as u64).wrapping_add(7016), 144);
		v46 = (cx.fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v47 as u32), |j| (((cx.fp as u64).wrapping_add(7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((cx.fp as u64).wrapping_add(19456), 104);
		cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 104), at((cx.fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((cx.fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((cx.fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((cx.fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = i8a5401bbe219e282(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v23, splat(v50 as u32), v56, v55);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v60 = fla((cx.fp as u64).wrapping_add(7020), 144);
		v61 = fla((cx.fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((cx.fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v62, v64), |j| (((cx.fp as u64).wrapping_add(7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v67 = fla((cx.fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v73 = fla((cx.fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((cx.fp as u64).wrapping_add(7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v79 = fla((cx.fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v83 = fla((cx.fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((cx.fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((cx.fp as u64).wrapping_add(7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v92 = fla((cx.fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((cx.fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((cx.fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((cx.fp as u64).wrapping_add(7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v98 = fla((cx.fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((cx.fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v102 = fla((cx.fp as u64).wrapping_add(14336), 144);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3a1ae675b686a67(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v18 = ceq_r(v16, splat(17u32 as u32));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v22 = icb5d758249245ab3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3);
			v27 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v19);
			v29 = clt_r(v22, v27);
			v30 = bic_r(v19, v29);
			v31 = bsl_r(v30, v27, v22);
			(v34, v35) = (v19, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat(v11 as u32));
			break 'b3;
		}
	}
	'b6: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			v39 = iafff4e622cb8c552(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, a1, a2, a3);
			v44 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v36);
			v46 = clt_r(v39, v44);
			v47 = bic_r(v36, v46);
			v49 = bsl_r(v36, bsl_r(v47, v44, v39), v35);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v35;
			break 'b6;
		}
	}
	return v52;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3b49022f8d0a497(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v142 = ieef0ac403bdfc1d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3bb0a52dd84dcdd(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	'b3: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 8]; let xs = words1(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v6, v7);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43bf033a73cb1b9(cx: Cx) {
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
	ic57512b406f47cf5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_sample`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie47ae43103c67bf9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v41: u64;
	let mut v42: i64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v75: u64;
	let mut v101: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u32;
	let mut v94: u32;
	let mut v96: u32;
	let mut v80: bool;
	let mut v108: u32;
	let mut v208: u32;
	let mut v111: i64;
	let mut v115: i64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: i64;
	let mut v140: i64;
	let mut v146: i64;
	let mut v144: i64;
	let mut v148: i64;
	let mut v154: i64;
	let mut v152: i64;
	let mut v156: i64;
	let mut v162: i64;
	let mut v160: i64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v169: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v178: u32;
	let mut v181: u64;
	let mut v182: u64;
	let mut v185: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v193: bool;
	let mut v195: u32;
	let mut v198: u32;
	let mut v203: u32;
	'b4: {
		v2 = k;
		v29 = a0.wrapping_add(248u64);
		v30 = (((v29 as u64)) as *const u64).read_unaligned();
		v31 = (cx.fp as u64).wrapping_add(12800);
		v32 = (cx.fp as u64).wrapping_add(15616);
		id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v30, a4);
		v34 = (cx.fp as u64).wrapping_add(29696);
		core::ptr::copy((v34 as u64) as *const u8, (v32 as u64) as *mut u8, 88);
		core::ptr::copy((v32 as u64) as *const u8, (v31 as u64) as *mut u8, 88);
		(((v31 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v38 = (cx.fp as u64).wrapping_add(12808);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v38 as u64)) as *mut i64).write_unaligned(v39);
		v41 = (cx.fp as u64).wrapping_add(12816);
		v42 = (((v38 as u64)) as *const i64).read_unaligned();
		(((v41 as u64)) as *mut i64).write_unaligned(v42);
		v44 = v31.wrapping_add(40u64);
		v45 = (!0u64);
		v46 = (cx.fp as u64).wrapping_add(26624);
		v47 = v46.wrapping_add(0u64);
		(((v47 as u64)) as *mut u64).write_unaligned(v45);
		v49 = v46.wrapping_add(8u64);
		(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v51 = (cx.fp as u64).wrapping_add(18432);
		core::ptr::copy((v46 as u64) as *const u8, (v51 as u64) as *mut u8, 16);
		core::ptr::copy((v51 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
		v54 = v31.wrapping_add(56u64);
		(((v47 as u64)) as *mut u64).write_unaligned(0u64);
		(((v49 as u64)) as *mut i64).write_unaligned(v39);
		v57 = (cx.fp as u64).wrapping_add(18944);
		core::ptr::copy((v46 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
		core::ptr::copy((v57 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		v60 = (cx.fp as u64).wrapping_add(12872);
		(((v60 as u64)) as *mut u64).write_unaligned(0u64);
		v62 = (cx.fp as u64).wrapping_add(12880);
		(((v62 as u64)) as *mut u32).write_unaligned(0u32);
		v64 = (cx.fp as u64).wrapping_add(12884);
		v65 = i12eebd1f670b9aec(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		(((v64 as u64)) as *mut u32).write_unaligned(v65);
		if ((0u32 < a3)) {
			v69 = 0u32;
			'l3: loop {
				'b7: {
					v70 = v69.checked_div(128u32).unwrap_or(0);
					v71 = v70.wrapping_mul(128u32);
					v72 = v69.wrapping_add(256u32);
					v73 = (v72 < a3);
					if v73 {
						v101 = v72;
						break 'b7;
					} else {
						v101 = a3;
						break 'b7;
					}
				}
				'b11: {
					if ((v71 < v101)) {
						v82 = v70;
						'l10: loop {
							'b16: {
								v83 = (cx.fp as u64).wrapping_add(26112);
								core::ptr::copy((v29 as u64) as *const u8, (v83 as u64) as *mut u8, 104);
								v85 = (cx.fp as u64).wrapping_add(26148);
								v86 = (((v85 as u64)) as *const u32).read_unaligned();
								v87 = (cx.fp as u64).wrapping_add(26200);
								v88 = (((v87 as u64)) as *const u32).read_unaligned();
								v94 = v86.wrapping_add(a1.wrapping_mul(v88).wrapping_add(v82).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
								v96 = a3.wrapping_sub(v82.wrapping_mul(128u32));
								if ((128u32 < v96)) {
									v108 = 128u32;
									break 'b16;
								} else {
									v108 = v96;
									break 'b16;
								}
							}
							'b23: {
								v111 = (((v30.wrapping_add(((v94 as u64))) as u64)) as *const i64).read_unaligned();
								v115 = (((v30.wrapping_add(((v94.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v116 = (cx.fp as u64).wrapping_add(20992);
								v120 = (((v30.wrapping_add(((v94.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v116 as u64)) as *mut u64).write_unaligned(v120);
								v122 = (cx.fp as u64).wrapping_add(21000);
								v126 = (((v30.wrapping_add(((v94.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v122 as u64)) as *mut i64).write_unaligned(v126);
								v128 = (cx.fp as u64).wrapping_add(21504);
								v132 = (((v30.wrapping_add(((v94.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v128 as u64)) as *mut u64).write_unaligned(v132);
								v134 = (cx.fp as u64).wrapping_add(21512);
								v138 = (((v30.wrapping_add(((v94.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v134 as u64)) as *mut i64).write_unaligned(v138);
								v140 = (((v31 as u64)) as *const i64).read_unaligned();
								if ((v111 < v140)) {
									v146 = v111;
									break 'b23;
								} else {
									v144 = (((v31 as u64)) as *const i64).read_unaligned();
									v146 = v144;
									break 'b23;
								}
							}
							'b26: {
								(((v31 as u64)) as *mut i64).write_unaligned(v146);
								v148 = (((v38 as u64)) as *const i64).read_unaligned();
								if ((v115 > v148)) {
									v154 = v115;
									break 'b26;
								} else {
									v152 = (((v38 as u64)) as *const i64).read_unaligned();
									v154 = v152;
									break 'b26;
								}
							}
							'b29: {
								(((v38 as u64)) as *mut i64).write_unaligned(v154);
								v156 = (((v41 as u64)) as *const i64).read_unaligned();
								if ((v111 > v156)) {
									v162 = v111;
									break 'b29;
								} else {
									v160 = (((v41 as u64)) as *const i64).read_unaligned();
									v162 = v160;
									break 'b29;
								}
							}
							(((v41 as u64)) as *mut i64).write_unaligned(v162);
							v164 = (cx.fp as u64).wrapping_add(22016);
							i0f522c38f89e7f36(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v44, v116);
							v166 = (cx.fp as u64).wrapping_add(27648);
							core::ptr::copy((v166 as u64) as *const u8, (v164 as u64) as *mut u8, 16);
							core::ptr::copy((v164 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
							v169 = (cx.fp as u64).wrapping_add(22528);
							i467dd32f83b83a68(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, v128);
							core::ptr::copy((v166 as u64) as *const u8, (v169 as u64) as *mut u8, 16);
							core::ptr::copy((v169 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
							v176 = (((v30.wrapping_add(((v94.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
							v177 = (v176 & 65535u32);
							v178 = (((v62 as u64)) as *const u32).read_unaligned();
							(((v62 as u64)) as *mut u32).write_unaligned(v178.wrapping_add(v177));
							v181 = (v108 as u64);
							v182 = (v115 as u64);
							v185 = (v182.wrapping_sub(((v111 as u64))).leading_zeros() as u64);
							v189 = v181.wrapping_mul(((64u32.wrapping_sub(((v185 as u32))) as u64)));
							v190 = (((v60 as u64)) as *const u64).read_unaligned();
							(((v60 as u64)) as *mut u64).write_unaligned(v190.wrapping_add(v189));
							v193 = any(&v2);
							if v193 {
								v195 = v82.wrapping_add(1u32);
								if v193 {
									'b36: {
										v198 = v195.wrapping_mul(128u32);
										if v73 {
											v203 = v72;
											break 'b36;
										} else {
											v203 = a3;
											break 'b36;
										}
									}
									if ((v198 < v203)) {
										v82 = v195;
										continue 'l10;
									} else {
										break 'b11;
									}
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						}
					} else {
						break 'b11;
					}
				}
				v80 = any(&v2);
				if v80 {
					v208 = v69.wrapping_add(2048u32);
					if v80 {
						if ((v208 < a3)) {
							v69 = v208;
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
	v75 = (cx.fp as u64).wrapping_add(23040);
	core::ptr::copy((v31 as u64) as *const u8, (v75 as u64) as *mut u8, 88);
	return ;
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie486418e39c06577(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v49: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v68: R<1>;
	let mut v72: bool;
	let mut v129: R<1>;
	let mut v74: u32;
	let mut v84: R<1>;
	let mut v86: u64;
	let mut v87: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v100: u32;
	let mut v120: R<1>;
	let mut v127: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla((cx.fp as u64).wrapping_add(8192), 368);
	v24 = fla((cx.fp as u64).wrapping_add(39680), 368);
	v25 = fla((cx.fp as u64).wrapping_add(51456), 368);
	i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v2, a0, splat(v22 as u32));
	v27 = fla((cx.fp as u64).wrapping_add(93184), 368);
	cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v2, 368);
	v30 = fla((cx.fp as u64).wrapping_add(39984), 368);
	{ let i = words1(iota(0)); stj_u32(v2, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(39960), 368);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(39944), 368);
	{ let i = words1(iota(0)); stj_u64(v2, a4, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(63488), 368);
	cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v2, 368);
	v39 = fla((cx.fp as u64).wrapping_add(19968), 368);
	cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v2, 368);
	v42 = i81516715428ca5e8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v23);
	(v44, v45, v46) = (v2, v42, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v47 = any(&v44);
			if v47 {
				v52 = cne_r(v45, splat(4294967295u32 as u32));
				v53 = and_r(v44, v52);
				v54 = any(&v53);
				if v54 {
					'b11: {
						v57 = i25451528d0b4ddb0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v53, a0, a1, v45);
						v59 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
						v60 = and_r(v53, v59);
						v61 = bic_r(v53, v60);
						v62 = any(&v61);
						if v62 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v62 {
											if ((0u32 < a3)) {
												v74 = 0u32;
												'l22: loop {
													v75 = add_r(splat(a7 as u32), v46);
													v76 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v61, a0, v22, v45);
													v77 = fla((cx.fp as u64).wrapping_add(39680), 80);
													i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v61, a0, v76);
													v79 = fla((cx.fp as u64).wrapping_add(51712), 80);
													cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v61, 80);
													v81 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v61, v77, v45, splat(v74 as u32));
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, a6, v75, v74, v81);
													if v62 {
														v100 = v74.wrapping_add(1u32);
														if v62 {
															if ((v100 < a3)) {
																v74 = v100;
																continue 'l22;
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
									v84 = add_r(splat(a7 as u32), v46);
									v86 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v87 = mul_r(splat(4u32 as u32), v84);
									{ let i = words1(v87); stj_u32(v61, a5, |j| ((0u64.wrapping_add((v86 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i8f2d7ce4b934133b(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v61, a6, v84, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b23: {
								v72 = (a8 != 0u64);
								if v72 {
									v110 = bsl_r(v61, ceq_r(a5, splat(a10 as u32)), splat(if v72 { u32::MAX } else { 0 }));
									v113 = v110;
									break 'b23;
								} else {
									v113 = splat(if v72 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v114 = v113;
								v115 = and_r(v61, v114);
								v116 = any(&v115);
								if v116 {
									v120 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v46)));
									{ let i = words1(v120); stj_u64(v115, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v127 = bsl_r(v61, add_r(v46, splat(1u32 as u32)), v46);
							v68 = v127;
							break 'b11;
						} else {
							v68 = v46;
							break 'b11;
						}
					}
					if v54 {
						v129 = i81516715428ca5e8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v53, v23);
						(v44, v45, v46) = (v53, v129, v68);
						continue 'l1;
					} else {
						v49 = v68;
						break 'b6;
					}
				} else {
					v49 = v46;
					break 'b6;
				}
			} else {
				v49 = v46;
				break 'b6;
			}
		}
		return v49;
	}
}

/// `ch_single`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie51c6f0a87b37482(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v36: R<1>;
	let mut v72: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v18 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v19 = id8db8fa534aa32b6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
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
						v45 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v18, v22);
						v46 = fla((cx.fp as u64).wrapping_add(24832), 80);
						i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v45);
						v48 = fla((cx.fp as u64).wrapping_add(36864), 80);
						cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(36864), &v41, 80);
						v50 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, v46, v22, splat(2u32 as u32));
						v51 = bsl_w(v41, v50, v23);
						v52 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v18, v22);
						i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v52);
						cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(36864), &v41, 80);
						v55 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, v46, v22, splat(3u32 as u32));
						v56 = bsl_w(v41, v55, v24);
						v57 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v25);
						v58 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, v18, v22);
						v59 = fla((cx.fp as u64).wrapping_add(17152), 80);
						i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, v58);
						v61 = fla((cx.fp as u64).wrapping_add(29184), 80);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v41, 80);
						v63 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, v59, v22, splat(4u32 as u32));
						v64 = i947ebbcffbaaa3b0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v41, a1, v63);
						v65 = v64;
						v66 = and_r(v41, v65);
						v67 = bic_r(v41, v66);
						v68 = bic_r(v67, v26);
						v69 = any(&v68);
						if v69 {
							v72 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v18, v22);
							i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v72);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v68, 80);
							v75 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, v59, v22, splat(5u32 as u32));
							v76 = i8d3f90c03f68605d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a0, a2, a3, v51, v56);
							v77 = ib92bd2f6dbeb89b9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a1, v75, v76);
							v79 = ceq_r(v77, splat(4294967295u32 as u32));
							v80 = and_r(v68, v79);
							v81 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v27);
							v82 = orr_r(v26, v80);
							v83 = bic_r(v68, v66);
							v84 = bic_r(v83, v82);
							v85 = any(&v84);
							if v85 {
								v96 = i83cfc3c59492736e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v84, a0, a2, a3, v51, v56, (0i64 as i64));
								v98 = ceq_r(v96, splat(4294967295u32 as u32));
								v99 = and_r(v84, v98);
								v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v81);
								v101 = orr_r(v82, v99);
								v102 = bic_r(v84, v66);
								v103 = bic_r(v102, v101);
								v104 = any(&v103);
								if v104 {
									v107 = cat_w(v96, R([vdupq_n_u32(0); 1]));
									v108 = fla((cx.fp as u64).wrapping_add(9728), 8);
									v109 = i0811a2edaeb109e0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v103, splat64(a0 as u64), a2, v107, v108);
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
						v134 = i8f64f506391cc9ab(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v93, a0, a2, a3, v57, v51, v56);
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

/// `probe_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5a0566cdb9968fa(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v23: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v51: u32;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v70: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v87: R<2>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v104: i64;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v163: u64;
	let mut v164: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v115: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v191: R<1>;
	let mut v188: u32;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v127: u64;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v124: R<1>;
	let mut v192: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v373: u32;
	let mut v138: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v241: u32;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v239: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: u64;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v150: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v357: u32;
	let mut v358: u32;
	let mut v262: u32;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v296: i64;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v302: R<1>;
	let mut v305: u64;
	let mut v309: R<1>;
	let mut v315: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v318: R<1>;
	let mut v321: u32;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v342: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v349: u64;
	let mut v354: R<1>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v23 = 0u32;
	(v33, v34, v35) = (v2, v4, splat(v23 as u32));
	'l1: loop {
		(v37, v38, v39) = (v33, v34, v35);
		'l2: loop {
			'b7: {
				v40 = any(&v37);
				if v40 {
					'b8: {
						v46 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v47 = (v46 == 3u32);
						if v47 {
							v51 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v53 = bsl_r(v37, splat(if ((v51 != 0u32)) { u32::MAX } else { 0 }), splat(if v47 { u32::MAX } else { 0 }));
							v56 = v53;
							break 'b8;
						} else {
							v56 = splat(if v47 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v57 = v56;
					v58 = and_r(v37, v57);
					v59 = any(&v58);
					if v59 {
						'b25: {
							v61 = a0.wrapping_add(328u64);
							v62 = (((v61 as u64)) as *const u32).read_unaligned();
							v63 = v62.wrapping_sub(1u32);
							v64 = a0.wrapping_add(184u64);
							v66 = (((v64.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v67 = v66.wrapping_add(v63);
							v68 = (((v64 as u64)) as *const u64).read_unaligned();
							v70 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v76 = (((v68.wrapping_add(((v70.wrapping_add(((4u32.wrapping_mul(v63) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v61 as u64)) as *mut u32).write_unaligned(v76);
							v79 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v80 = i4b5393d37f8159ac(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v58, a0, v64, v67, v79);
							v81 = cne_r(v80, splat((0i64 as i32) as u32));
							v82 = v81;
							v83 = bic_r(v58, v82);
							v84 = any(&v83);
							if v84 {
								'b29: {
									v87 = fla((cx.fp as u64).wrapping_add(1792), 80);
									cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v64 as u64); 8], &v83, 80);
									v89 = a0.wrapping_add(352u64);
									v90 = (((v89 as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 4294967295u32);
									if v91 {
										v101 = (((v89 as u64)) as *const u32).read_unaligned();
										v102 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v83, v87, splat(v67 as u32), splat(v101 as u32));
										v104 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
										v106 = bsl_r(v83, ge64s(v102, splat64(v104 as u64)), splat(if v91 { u32::MAX } else { 0 }));
										v109 = v106;
										break 'b29;
									} else {
										v109 = splat(if v91 { u32::MAX } else { 0 });
										break 'b29;
									}
								}
								v110 = bsl_r(v83, v109, v81);
								v94 = v110;
								break 'b25;
							} else {
								v94 = v81;
								break 'b25;
							}
						}
						'b38: {
							v95 = v94;
							v96 = and_r(v58, v95);
							v97 = bic_r(v58, v96);
							v98 = bic_r(v97, v38);
							v99 = any(&v98);
							if v99 {
								'b46: {
									v113 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v115 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v116 = iecf41f9ef1e13acb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v98, a0, v113, v115, v64, v67);
									v117 = v116;
									v118 = and_r(v98, v117);
									v119 = any(&v118);
									if v119 {
										'b51: {
											v127 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v127 != 0u64)) {
												{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v141 = bsl_r(v118, splat(v67 as u32), v39);
										v142 = orr_r(v38, v118);
										(v131, v132) = (v142, v141);
										break 'b46;
									} else {
										(v131, v132) = (v38, v39);
										break 'b46;
									}
								}
								v133 = bic_r(v98, v96);
								v134 = bic_r(v133, v131);
								v135 = any(&v134);
								if v135 {
									v145 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v145 != 0u64)) {
										{ let b = bits(&v134); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v122, v123) = (v131, v132);
										break 'b38;
									} else {
										(v122, v123) = (v131, v132);
										break 'b38;
									}
								} else {
									(v122, v123) = (v131, v132);
									break 'b38;
								}
							} else {
								(v122, v123) = (v38, v39);
								break 'b38;
							}
						}
						v124 = bic_r(v58, v122);
						(v37, v38, v39) = (v124, v122, v123);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v42 = bic_r(v33, v38);
				v43 = any(&v42);
				if v43 {
					'b20: {
						if v43 {
							v172 = a0.wrapping_add(328u64);
							v173 = (((v172 as u64)) as *const u32).read_unaligned();
							v174 = a0.wrapping_add(332u64);
							v175 = (((v174 as u64)) as *const u32).read_unaligned();
							if ((v173 < v175)) {
								(v160, v161, v162) = (v42, v38, v39);
								'l26: loop {
									'b39: {
										v163 = a0.wrapping_add(320u64);
										v164 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v164 == 1u32)) {
											v182 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v184 = (((base_on(&v160, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v185 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
											v186 = ide822523fde05c62(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v182, 0u32, v184, v185);
											v191 = splat(v186 as u32);
											break 'b39;
										} else {
											v188 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v188 == 4u32)) {
												v211 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
												v213 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v215 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v220 = (((base_on(&v160, (v213.wrapping_add(((v215.wrapping_add(4u32.wrapping_mul(v211)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v191 = splat(v220 as u32);
												break 'b39;
											} else {
												v222 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v222 == 5u32)) {
													v225 = a0.wrapping_add(184u64);
													v227 = (((base_on(&v160, (v225.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v229 = (((base_on(&v160, (v225.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v231 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v233 = v229.wrapping_add(((v231 as u64)));
													v234 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v235 = ie142a0407daa3624(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v233, v234);
													v237 = add_r(splat(v227 as u32), (lo::<1, 2>(v235)));
													v191 = v237;
													break 'b39;
												} else {
													v239 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v191 = splat(v239 as u32);
													break 'b39;
												}
											}
										}
									}
									'b56: {
										v192 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v160) { (((v172 as u64)) as *mut u32).write_unaligned(v192.wrapping_add(1u32)); }
										v195 = a0.wrapping_add(184u64);
										v197 = (((base_on(&v160, (v195.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v198 = clt_r(v191, splat(v197 as u32));
										v199 = v198;
										v200 = bic_r(v160, v199);
										v202 = (((base_on(&v200, (v195.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v205 = orr_r(v198, cge_r(v191, splat(v202 as u32)));
										v206 = and_r(v160, v205);
										v207 = bic_r(v160, v206);
										v208 = bic_r(v207, v161);
										v209 = any(&v208);
										if v209 {
											'b59: {
												v241 = (((v163 as u64)) as *const u32).read_unaligned();
												v242 = (v241 == 0u32);
												if v242 {
													v251 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v252 = i9e143b0d2ace91df(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v208, a0, v195, v191, v251);
													v254 = bsl_r(v208, cne_r(v252, splat((0i64 as i32) as u32)), splat(if v242 { u32::MAX } else { 0 }));
													v257 = v254;
													break 'b59;
												} else {
													v257 = splat(if v242 { u32::MAX } else { 0 });
													break 'b59;
												}
											}
											'b66: {
												v258 = v257;
												v259 = and_r(v208, v258);
												v260 = any(&v259);
												if v260 {
													v262 = (((v174 as u64)) as *const u32).read_unaligned();
													(((v172 as u64)) as *mut u32).write_unaligned(v262);
													v264 = orr_r(v206, v259);
													v267 = v264;
													break 'b66;
												} else {
													v267 = v206;
													break 'b66;
												}
											}
											v268 = bic_r(v208, v267);
											v269 = bic_r(v268, v161);
											v270 = any(&v269);
											if v270 {
												'b73: {
													v273 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v274 = i9e143b0d2ace91df(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v269, a0, v195, v191, v273);
													v275 = cne_r(v274, splat((0i64 as i32) as u32));
													v276 = v275;
													v277 = bic_r(v269, v276);
													v278 = any(&v277);
													if v278 {
														'b74: {
															v281 = fla((cx.fp as u64).wrapping_add(1792), 80);
															cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v195 as u64); 8], &v277, 80);
															v283 = a0.wrapping_add(352u64);
															v284 = (((v283 as u64)) as *const u32).read_unaligned();
															v285 = (v284 != 4294967295u32);
															if v285 {
																v293 = (((v283 as u64)) as *const u32).read_unaligned();
																v294 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v277, v281, v191, splat(v293 as u32));
																v296 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v298 = bsl_r(v277, ge64s(v294, splat64(v296 as u64)), splat(if v285 { u32::MAX } else { 0 }));
																v301 = v298;
																break 'b74;
															} else {
																v301 = splat(if v285 { u32::MAX } else { 0 });
																break 'b74;
															}
														}
														v302 = bsl_r(v277, v301, v275);
														v288 = v302;
														break 'b73;
													} else {
														v288 = v275;
														break 'b73;
													}
												}
												'b79: {
													v289 = v288;
													v290 = and_r(v269, v289);
													v291 = any(&v290);
													if v291 {
														'b80: {
															v305 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v305 != 0u64)) {
																{ let b = bits(&v290); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v305.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b80;
															} else {
																break 'b80;
															}
														}
														v318 = orr_r(v267, v290);
														v309 = v318;
														break 'b79;
													} else {
														v309 = v267;
														break 'b79;
													}
												}
												v310 = bic_r(v269, v309);
												v311 = bic_r(v310, v161);
												v312 = any(&v311);
												if v312 {
													'b87: {
														v321 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v323 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v324 = i7401b733008d43da(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v311, a0, v321, v323, v195, v191);
														v325 = v324;
														v326 = and_r(v311, v325);
														v327 = any(&v326);
														if v327 {
															'b88: {
																v331 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v331 != 0u64)) {
																	{ let b = bits(&v326); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v331.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b88;
																} else {
																	break 'b88;
																}
															}
															v345 = bsl_r(v326, v191, v162);
															v346 = orr_r(v161, v326);
															(v335, v336) = (v346, v345);
															break 'b87;
														} else {
															(v335, v336) = (v161, v162);
															break 'b87;
														}
													}
													v337 = bic_r(v311, v309);
													v338 = bic_r(v337, v335);
													v339 = any(&v338);
													if v339 {
														v349 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v349 != 0u64)) {
															{ let b = bits(&v338); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v349.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v245, v246) = (v335, v336);
															break 'b56;
														} else {
															(v245, v246) = (v335, v336);
															break 'b56;
														}
													} else {
														(v245, v246) = (v335, v336);
														break 'b56;
													}
												} else {
													(v245, v246) = (v161, v162);
													break 'b56;
												}
											} else {
												(v245, v246) = (v161, v162);
												break 'b56;
											}
										} else {
											(v245, v246) = (v161, v162);
											break 'b56;
										}
									}
									v247 = bic_r(v160, v245);
									v248 = any(&v247);
									if v248 {
										v357 = (((v172 as u64)) as *const u32).read_unaligned();
										v358 = (((v174 as u64)) as *const u32).read_unaligned();
										if ((v357 < v358)) {
											(v160, v161, v162) = (v247, v245, v246);
											continue 'l26;
										} else {
											(v167, v168) = (v245, v246);
											break 'b20;
										}
									} else {
										(v167, v168) = (v245, v246);
										break 'b20;
									}
								}
							} else {
								(v167, v168) = (v38, v39);
								break 'b20;
							}
						} else {
							(v167, v168) = (v38, v39);
							break 'b20;
						}
					}
					v169 = bic_r(v42, v167);
					v170 = any(&v169);
					if v170 {
						v364 = a0.wrapping_add(316u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						if ((v365 == 4294967295u32)) {
							v369 = bsl_r(v169, splat(4294967295u32 as u32), v168);
							v370 = orr_r(v167, v169);
							(v155, v156) = (v370, v369);
							break 'b15;
						} else {
							if v170 {
								v373 = (((v364 as u64)) as *const u32).read_unaligned();
								iff4500dab1feb1e7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v169, a0, v373);
								(v155, v156) = (v167, v168);
								break 'b15;
							} else {
								(v155, v156) = (v167, v168);
								break 'b15;
							}
						}
					} else {
						(v155, v156) = (v167, v168);
						break 'b15;
					}
				} else {
					(v155, v156) = (v38, v39);
					break 'b15;
				}
			}
			v157 = bic_r(v33, v155);
			v158 = any(&v157);
			if v158 {
				(v33, v34, v35) = (v157, v155, v156);
				continue 'l1;
			} else {
				return v156;
			}
		}
	}
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5c081ce8e894368(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v109: R<1>;
	let mut v104: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7680);
	v51 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v71, a3, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = ia19898724a94c1f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = if738e83326a67d7d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v71, a3, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v60 {
			i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5e1fbfa5ed7ba91(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v142 = i3ffbf432ae3157d9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6082fa9e5b95083(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: u32;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v65: u32;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(8u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = a0.wrapping_add(40u64);
		v17 = (((v14 as u64)) as *const u64).read_unaligned();
		v18 = i534b4cf6cd496ef8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v15, v16, v17, a1);
		if ((v18 != 4294967295u32)) {
			(v21, v22, v23) = (v18, v4, v13);
			'l3: loop {
				'b7: {
					v25 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v26 = (((v14 as u64)) as *const u64).read_unaligned();
					v27 = (((v14 as u64)) as *const u64).read_unaligned();
					v28 = i87072c3013ae9e4c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, v26, v16, v27, v21);
					v33 = (((v25.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v28)) as u64))) as u64)) as *const u32).read_unaligned();
					if (((((v33 & ((!2147483648u32)))).wrapping_shr(16u32 as u32)) == a2)) {
						v46 = orr_r(v22, v0);
						(v49, v50) = (v46, v21);
						break 'b7;
					} else {
						(v49, v50) = (v22, v23);
						break 'b7;
					}
				}
				v51 = bic_r(v0, v49);
				v52 = any(&v51);
				if v52 {
					'b12: {
						v54 = (((v14 as u64)) as *const u64).read_unaligned();
						v55 = (((v14 as u64)) as *const u64).read_unaligned();
						v56 = ibaa8e2af7b134fa1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v51, v54, v16, v55, v21);
						v57 = (((v14 as u64)) as *const u64).read_unaligned();
						v58 = (((v14 as u64)) as *const u64).read_unaligned();
						v59 = ibaa8e2af7b134fa1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v51, v57, v16, v58, a1);
						if ((v56 < v59)) {
							v65 = v56;
							break 'b12;
						} else {
							v65 = 4294967295u32;
							break 'b12;
						}
					}
					if v52 {
						if ((v65 != 4294967295u32)) {
							(v21, v22, v23) = (v65, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v4, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v0, v39);
	return (if any(&v41) { 4294967295u32 } else { v40 });
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64fa5dbdbb5d296(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie662ed723b5c01b4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
			v114 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v98, v76, 11u32, cat_w(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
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
				i7a9a8fd3b8e83ebe(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v123, v129, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie66ce0c0076601e0(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v114: R<1>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(36u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 36);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v56 = fla((cx.fp as u64).wrapping_add(3360), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3360)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v59 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 36);
				v60 = add64(a0, splat64(72u64 as u64));
				v62 = add64(v60, splat64(v29.wrapping_mul(8u64) as u64));
				v63 = lda_u64(v62, v36);
				v64 = lda_u32(v31, v36);
				id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v63, v64, splat(0u32 as u32), a2);
				v66 = lda_u64(v62, v36);
				v67 = lda_u32(v31, v36);
				id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v66, v67, splat(1u32 as u32), a3);
				v70 = cgt_r(v59, splat(2u32 as u32));
				v71 = and_r(v36, v70);
				v72 = any(&v71);
				if v72 {
					v80 = lda_u64(v62, v71);
					v81 = lda_u32(v31, v71);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, v80, v81, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v86 = cgt_r(v59, splat(3u32 as u32));
				v87 = and_r(v36, v86);
				v88 = any(&v87);
				if v88 {
					v90 = lda_u64(v62, v87);
					v91 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v90, v91, splat(3u32 as u32), a5);
					v93 = lda_u64(v62, v87);
					v94 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v93, v94, splat(4u32 as u32), a6);
					v96 = lda_u64(v62, v87);
					v97 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v96, v97, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v101 = lda_u64(v62, v36);
			v102 = lda_u32(v31, v36);
			v104 = lda_u32(add64(a0, splat64(148u64 as u64)), v36);
			v106 = lda_u64(add64(v101, splat64(600u64 as u64)), v36);
			sta_u32(add64(v101, add64(v106, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 1])))), v36, v104);
			ifb4c2970fac2aade(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v101, v102, v104);
			v114 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v114, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v75 = add64(a0, splat64(v30 as u64));
	v76 = lda_u32(v75, v1);
	sta_u32(v75, v1, add_r(v76, splat(1u32 as u32)));
	return ;
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie70c35cd9bfb0614(cx: Cx) {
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
	i848f5f0a25d32a80(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie70f4fa4e4ce75af(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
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
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v175: R<1>;
	let mut v181: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v218: R<1>;
	let mut v219: u32;
	let mut v220: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: u32;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v247: R<2>;
	let mut v249: u64;
	let mut v286: u32;
	let mut v288: R<2>;
	let mut v293: R<2>;
	let mut v294: i32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v274: R<1>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: u64;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: u64;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u32;
	let mut v342: R<2>;
	let mut v345: u64;
	let mut v346: u32;
	let mut v347: u32;
	let mut v349: u64;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v370: R<1>;
	v8 = k;
	v59 = (cx.fp as u64).wrapping_add(7936);
	v60 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = iffb9b014e026743a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, a27);
	v67 = ceq_r(v65, splat(4294967295u32 as u32));
	v68 = and_r(v8, v67);
	v69 = bic_r(v8, v68);
	v70 = any(&v69);
	if v70 {
		'b5: {
			v72 = (words1(v65)[first(&v69) & 7] as u32);
			v73 = ie0f58b2c791ca5c8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v69, a5, a3, v72);
			v75 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
			v76 = mul_r(v65, v75);
			v79 = add64(splat64(a1 as u64), mul64(cat_w(v76, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v81 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
			v82 = mul_r(v65, v81);
			v84 = add64(splat64(a2 as u64), cat_w(v82, R([vdupq_n_u32(0); 1])));
			v88 = mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v91 = add64(splat64(a4 as u64), v90);
			v92 = add64(splat64(a5 as u64), v90);
			v95 = add_r(mul_r(sub_r(splat(a27 as u32), v73), splat(8u32 as u32)), a28);
			v96 = lda_u32(a3, v69);
			v101 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
			v102 = cge_r(v95, v101);
			v103 = v102;
			v104 = bic_r(v69, v103);
			v105 = any(&v104);
			if v105 {
				v109 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v88.0[r], v104.0[r])));
				v110 = cne_r(v109, splat(0u32 as u32));
				v111 = v110;
				v112 = bic_r(v104, v111);
				v114 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v88.0[r], v112.0[r])));
				v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
				v120 = v117;
				break 'b5;
			} else {
				v120 = v102;
				break 'b5;
			}
		}
		v121 = v120;
		v122 = and_r(v69, v121);
		v123 = orr_r(v68, v122);
		v124 = bic_r(v69, v123);
		v125 = any(&v124);
		if v125 {
			v128 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u32, v76.0[r], v124.0[r])));
			v129 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v59, v128);
			v131 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v76.0[r], v124.0[r])));
			v132 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v59, v131);
			v134 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v124, v82), 1);
			v136 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v124, v82), 1);
			v137 = (words1(v134)[first(&v124) & 7] as u32);
			v138 = (words1(v136)[first(&v124) & 7] as u32);
			v139 = ic917c884d9f7ad05(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v129, v132, v95, v137, v138);
			v140 = mul_r(splat(8u32 as u32), v95);
			v146 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v124);
			v147 = ceq_r(v139, splat(4294967295u32 as u32));
			v150 = orr_r(v147, ceq_r(v146, splat(268435455u32 as u32)));
			v151 = and_r(v124, v150);
			v152 = orr_r(v123, v151);
			v153 = bic_r(v124, v152);
			v154 = any(&v153);
			if v154 {
				v161 = add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
				v162 = lda_u32(v161, v153);
				v168 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
				v169 = mul_r(splat(8u32 as u32), v168);
				v175 = lda_u32(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
				v181 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
				v187 = lda_u32(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
				v188 = cne_r(v162, splat(6u32 as u32));
				v189 = ceq_r(v162, splat(6u32 as u32));
				v190 = ceq_r(v162, splat(7u32 as u32));
				v191 = orr_r(v189, v190);
				v192 = v190;
				v193 = and_r(v153, v192);
				v194 = bic_r(v153, v192);
				v200 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v193);
				v201 = bsl_r(v194, v146, v200);
				v203 = ceq_r(v201, splat(268435455u32 as u32));
				v204 = and_r(v153, v203);
				v205 = orr_r(v152, v204);
				v206 = bic_r(v153, v205);
				v207 = any(&v206);
				if v207 {
					v214 = lda_u32(add64(v79, mul64(cat_w(add_r(splat(2u32 as u32), v139), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v206);
					v215 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v206, v59, v214);
					(v218, v219) = (v206, 0u32);
					'l12: loop {
						'b17: {
							v220 = any(&v218);
							if v220 {
								v227 = clt_r(splat(v219 as u32), v187);
								v228 = and_r(v218, v227);
								v229 = any(&v228);
								if v229 {
									'b22: {
										v232 = fla((cx.fp as u64).wrapping_add(32256), 176);
										cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v59 as u64); 8], &v228, 176);
										v234 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v228, v232, v175, v181);
										v235 = fla((cx.fp as u64).wrapping_add(38656), 80);
										i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v228, v232, v234);
										v237 = fla((cx.fp as u64).wrapping_add(50688), 80);
										cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v228, 80);
										v239 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v228, v235, v181, splat(v219 as u32));
										v240 = v219.wrapping_add(1u32);
										v242 = clt_r(splat(v240 as u32), v187);
										v243 = and_r(v228, v242);
										v244 = any(&v243);
										if v244 {
											v247 = fla((cx.fp as u64).wrapping_add(23808), 128);
											v249 = ((v219 as u64)).wrapping_mul(8u64);
											{ let i = words1(iota(0)); stj_u64(v243, v239, |j| (((cx.fp as u64).wrapping_add(23808).wrapping_add((v249 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
											break 'b22;
										} else {
											break 'b22;
										}
									}
									'b28: {
										v254 = v188;
										v255 = and_r(v228, v254);
										v256 = any(&v255);
										if v256 {
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v255, v215, v146, splat(v219 as u32), v239);
											break 'b28;
										} else {
											break 'b28;
										}
									}
									'b34: {
										v261 = v191;
										v262 = and_r(v228, v261);
										v263 = any(&v262);
										if v263 {
											v266 = ceq_r(splat(v240 as u32), v187);
											v267 = and_r(v262, v266);
											v268 = bic_r(v262, v266);
											v274 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v267);
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v262, v215, v201, splat(v219 as u32), bsl_w(v268, v239, cat_w(sub_r(splat(4294967295u32 as u32), v274), R([vdupq_n_u32(0); 1]))));
											break 'b34;
										} else {
											break 'b34;
										}
									}
									v281 = bic_r(v228, v205);
									v282 = any(&v281);
									if v282 {
										(v218, v219) = (v281, v240);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						'b23: {
							v222 = v188;
							v223 = and_r(v206, v222);
							v224 = any(&v223);
							if v224 {
								v286 = ((-1i64 as i32) as u32);
								v288 = lda_u64(add64(v215, splat64(600u64 as u64)), v223);
								v293 = add64(v215, add64(v288, cat_w(mul_r(splat(4u32 as u32), v146), R([vdupq_n_u32(0); 1]))));
								v294 = (v286 as i32);
								sta_u32(v293, v223, splat(v294 as u32));
								ifb4c2970fac2aade(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v223, v215, v146, splat(v294 as u32));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						'b29: {
							v299 = v191;
							v300 = and_r(v206, v299);
							v301 = any(&v300);
							if v301 {
								v304 = lda_u64(add64(v215, splat64(600u64 as u64)), v300);
								sta_u32(add64(v215, add64(v304, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1])))), v300, splat((1i64 as i32) as u32));
								ifb4c2970fac2aade(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v300, v215, v201, splat((1i64 as i32) as u32));
								break 'b29;
							} else {
								break 'b29;
							}
						}
						v315 = cne_r(v136, splat(4u32 as u32));
						v316 = and_r(v206, v315);
						v317 = orr_r(v205, v316);
						v318 = bic_r(v206, v317);
						v319 = any(&v318);
						if v319 {
							'b39: {
								v321 = fla((cx.fp as u64).wrapping_add(27904), 56);
								v322 = add64(v79, splat64(40u64 as u64));
								v323 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v76.0[r], v318.0[r])));
								v324 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, v59, v323);
								v325 = fla((cx.fp as u64).wrapping_add(29696), 56);
								v326 = (l64(v132)[first(&v318) & 7] as u64);
								v328 = eq64(v132, splat64(v326 as u64));
								v329 = bic_r(v318, v328);
								v330 = (l64(v324)[first(&v318) & 7] as u64);
								v332 = eq64(v324, splat64(v330 as u64));
								v333 = bic_r(v318, v332);
								v334 = orr_r(v329, v333);
								v335 = any(&v334);
								if v335 {
									v338 = (l64(v79)[first(&v318) & 7] as u64);
									v339 = (words1(v134)[first(&v318) & 7] as u32);
									v340 = (words1(v136)[first(&v318) & 7] as u32);
									i7208ef0cea75e6ea(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, v338, v132, v324, 2u32, v339, v340, splat64(0u64 as u64));
									v342 = fla((cx.fp as u64).wrapping_add(35840), 56);
									cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(35840), &v318, 56);
									break 'b39;
								} else {
									v345 = (l64(v79)[first(&v318) & 7] as u64);
									v346 = (words1(v134)[first(&v318) & 7] as u32);
									v347 = (words1(v136)[first(&v318) & 7] as u32);
									i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, v345, v326, v330, 2u32, v346, v347, 0u64);
									v349 = (cx.fp as u64).wrapping_add(35840);
									cpy(at((cx.fp as u64).wrapping_add(29696), iota(0), 56), [(v349 as u64); 8], &v318, 56);
									break 'b39;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(29696), &v318, 56);
							v353 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v76.0[r], v318.0[r])));
							v354 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, v59, v353);
							v355 = fla((cx.fp as u64).wrapping_add(23808), 128);
							v356 = sub_r(v187, splat(1u32 as u32));
							v357 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v139.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i3ff86074cee5253d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, splat64(v59 as u64), v129, v321, v354, v139, v355, v356, splat(if true { u32::MAX } else { 0 }), orr_r(v357, add_r(v201, splat(1u32 as u32))));
							v361 = bic_r(v318, v299);
							sta_u32(v161, v318, bsl_r(v361, splat(3u32 as u32), splat(4u32 as u32)));
							v364 = and_r(v318, v299);
							v365 = any(&v364);
							if v365 {
								v367 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v76.0[r], v364.0[r])));
								v368 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v364, v59, v367);
								v370 = lda_u32(add64(v132, splat64(360u64 as u64)), v364);
								ibc32e33a68bfcf39(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v364, v368, v370, v139, v215, v201);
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
	} else {
		return ;
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie73912a494f56603(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v18 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32))));
	v21 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v18), 1);
	v23 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v21)));
	v26 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32))));
	v29 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v26), 1);
	v32 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32))));
	v35 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v32), 1);
	v37 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v35)));
	v40 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32))));
	v43 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v40), 1);
	v46 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32))));
	v49 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v46), 1);
	v52 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32))));
	v55 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v52), 1);
	v57 = i01a76aef7e9bfc9b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v55)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v23, v29), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v37, v43), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v57, |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	i6adb930c402869e1(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `sk_counter_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7d3d6d592b498f8(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	v4 = k;
	v14 = lo::<1, 2>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
	v19 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v14.0[r], v4.0[r])));
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words1(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

