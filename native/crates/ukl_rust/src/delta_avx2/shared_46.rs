//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81b60f82df609901(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v100: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v101: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 37888);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v68 = a4.wrapping_add(v67);
			v69 = a5.wrapping_add(v67);
			v72 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v77 = (((v68.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v78 = cge_r(v72, splat(v77 as u32));
			v79 = v78;
			v80 = bic_r(v5, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v84 = (((v69.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v85 = (v84 != 0u32);
					if v85 {
						v100 = splat(if v85 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v96 = (((v69.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v98 = bsl_r(v80, splat(if ((v96 != 0u32)) { u32::MAX } else { 0 }), splat(if v85 { u32::MAX } else { 0 }));
						v100 = v98;
						break 'b8;
					}
				}
				v101 = bsl_r(v80, v100, v78);
				v88 = v101;
				break 'b7;
			} else {
				v88 = v78;
				break 'b7;
			}
		}
		v89 = v88;
		v90 = and_r(v5, v89);
		v91 = bic_r(v5, v90);
		v92 = any(&v91);
		if v92 {
			v104 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v105 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v91, v47, v104);
			v106 = mul_r(splat(8u32 as u32), v72);
			v109 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(5u32 as u32))));
			v112 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v91, v109), 1);
			v114 = ceq_r(v112, splat(1u32 as u32));
			v115 = and_r(v91, v114);
			v116 = any(&v115);
			if v116 {
				v119 = v105.wrapping_add(372u64);
				v122 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(4u32 as u32))));
				v125 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v115, v122), 1);
				{ let b = bits(&v115); let xs = words1(sub_r(splat(4294967295u32 as u32), v125)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v119 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rr_string`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81fd0ed70089fab5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a2)[first(&v2)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 768, 24);
				v23 = fla(cx.fp as u64 + 1536, 24);
				v24 = any(&v14);
				if v24 {
					ib9b709be91b04ab6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
					v31 = fla(cx.fp as u64 + 5120, 24);
					cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
					break 'b6;
				} else {
					i29e2361250ad808e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v11, a1);
					v35 = fla(cx.fp as u64 + 5120, 24);
					cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v2, 24);
			v39 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
			v41 = cne_r(and_r(v39, splat(65535u32 as u32)), splat(46u32 as u32));
			v42 = v41;
			v43 = bic_r(v2, v42);
			v44 = fla(cx.fp as u64 + 780, 24);
			v45 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v46 = fla(cx.fp as u64 + 776, 24);
			v47 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			v50 = orr_r(v41, clt_r(sub_r(v45, v47), splat(2u32 as u32)));
			v51 = v50;
			v52 = bic_r(v2, v51);
			v53 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v54 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			v57 = lda_u8(add64(v53, cat_w(v54, R([vdupq_n_u32(0); 1]))), v52);
			v60 = orr_r(v50, cne_r(v57, splat((34i64 as i32) as u32)));
			v61 = v60;
			v62 = bic_r(v2, v61);
			v63 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v64 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v68 = lda_u8(add64(v63, cat_w(sub_r(v64, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
			v72 = orr_r(v60, cne_r(v68, splat((34i64 as i32) as u32)));
			v73 = and_r(v2, v72);
			v74 = bic_r(v2, v73);
			v75 = any(&v74);
			if v75 {
				v77 = fla(cx.fp as u64 + 2304, 24);
				zro(at((cx.fp as u64 + 2304), iota(0), 24), &v74, 24);
				v79 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u64(v74, v79, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v81 = fla(cx.fp as u64 + 2312, 24);
				v82 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u32(v74, add_r(v82, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v85 = fla(cx.fp as u64 + 2316, 24);
				v86 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u32(v74, sub_r(v86, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v89 = fla(cx.fp as u64 + 2320, 24);
				{ let i = words1(iota(0)); stj_u8(v74, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				cpy(l64(a2), at((cx.fp as u64 + 2304), iota(0), 24), &v74, 24);
				v92 = i34cd1250426facc6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v74, v77);
				v93 = bsl_r(v74, v92, splat(if false { u32::MAX } else { 0 }));
				v28 = v93;
				break 'b5;
			} else {
				v28 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = if87a5334ca6dbe01(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, v15);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `kill_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82022102b685ec15(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v71: R<1>;
	let mut v76: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v105: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v80: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = mul_r(a4, splat(16u32 as u32));
			v24 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v22); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v22);
			v26 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
			v31 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
			v33 = add_r(v24, sub_r(a5, v26));
			v36 = clt_r(sub_r(a3, v24), v22);
			v37 = bic_r(v0, v36);
			v39 = bsl_r(v37, add_r(v24, v22), a3);
			(v45, v46, v47) = (v0, v24, v33);
			'l3: loop {
				v48 = any(&v45);
				if v48 {
					v51 = clt_r(v46, v39);
					v52 = and_r(v45, v51);
					v53 = any(&v52);
					if v53 {
						'b12: {
							v57 = ceq_r(v46, v26);
							v58 = and_r(v52, v57);
							v59 = bic_r(v52, v58);
							v60 = any(&v59);
							if v60 {
								v65 = clt_r(sub_r(v39, v46), a4);
								v66 = bic_r(v59, v65);
								v68 = bsl_r(v66, add_r(v46, a4), v39);
								(v73, v74, v75) = (v59, v46, v68);
								'l11: loop {
									'b19: {
										v76 = any(&v73);
										if v76 {
											v83 = clt_r(v74, v75);
											v84 = and_r(v73, v83);
											v85 = any(&v84);
											if v85 {
												v89 = R(core::array::from_fn(|r| vshlq_u32(add_r(v74, v75).0[r], vdupq_n_s32(-1))));
												v94 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 1]))), v84);
												v95 = i1c1c9051aef0f53a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v84, a0, v94, v31);
												v96 = v95;
												v97 = and_r(v84, v96);
												v98 = bic_r(v84, v96);
												v100 = bsl_r(v97, add_r(v89, splat(1u32 as u32)), v74);
												v101 = bsl_r(v98, v89, v75);
												(v73, v74, v75) = (v84, v100, v101);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v80 = bsl_r(v59, add_r(v47, sub_r(v74, v46)), v47);
									v71 = v80;
									break 'b12;
								}
							} else {
								v71 = v47;
								break 'b12;
							}
						}
						if v53 {
							v105 = bsl_r(v52, add_r(v46, a4), v46);
							(v45, v46, v47) = (v52, v105, v71);
							continue 'l3;
						} else {
							v43 = v71;
							break 'b4;
						}
					} else {
						v43 = v47;
						break 'b4;
					}
				} else {
					v43 = v47;
					break 'b4;
				}
			}
		} else {
			v41 = idb3fd2cfbbdfb354(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, a3, a4, a5);
			v43 = v41;
			break 'b4;
		}
	}
	return v43;
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82141349528a2365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i822b17182c91f6ac(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i8c4b59c54a6242d6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10 as u64), a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i8c4b59c54a6242d6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v17 as u64), a1);
			v20 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(8u64) as u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(72u64) as u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82d210aef3800bf9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v26: R<1>;
	let mut v47: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (((v14.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, splat(v16 as u32));
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = ied65e4dd53a13bc0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a1, a2, v19);
					v36 = i97667266ee40fc80(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82ef5bfaee95296a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v41: R<1>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v124: R<1>;
	let mut v129: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v153: R<1>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v287: u32;
	let mut v288: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u64;
	let mut v301: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v315: u32;
	let mut v316: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v343: u32;
	let mut v344: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v351: u32;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u64;
	let mut v359: u32;
	let mut v360: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v387: u32;
	let mut v388: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: u64;
	let mut v411: u32;
	let mut v412: u64;
	let mut v415: u32;
	let mut v416: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v423: u32;
	let mut v424: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v441: u64;
	let mut v445: u32;
	let mut v450: u64;
	let mut v451: u32;
	let mut v452: u64;
	let mut v455: u32;
	let mut v456: u64;
	let mut v459: u32;
	let mut v460: u64;
	let mut v463: u32;
	let mut v464: u64;
	let mut v467: u32;
	let mut v468: u64;
	let mut v471: u32;
	let mut v472: u64;
	let mut v475: u32;
	let mut v476: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v487: u32;
	let mut v488: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v495: u32;
	let mut v496: u64;
	let mut v499: u32;
	let mut v500: u64;
	let mut v503: u32;
	let mut v504: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v515: u32;
	let mut v516: u64;
	let mut v519: u32;
	let mut v520: u64;
	let mut v523: u32;
	let mut v524: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v535: u32;
	let mut v536: u64;
	let mut v539: u32;
	let mut v540: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v547: u32;
	let mut v548: u64;
	let mut v551: u32;
	let mut v552: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v559: u32;
	let mut v560: u64;
	let mut v563: u32;
	let mut v564: u64;
	let mut v567: u32;
	let mut v568: u64;
	let mut v571: u32;
	let mut v572: u64;
	let mut v575: u32;
	let mut v576: u64;
	let mut v579: u32;
	let mut v580: u64;
	let mut v581: u64;
	let mut v582: u32;
	let mut v583: u64;
	let mut v585: u64;
	let mut v589: u32;
	let mut v594: u64;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: u32;
	let mut v620: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: u32;
	let mut v632: u64;
	let mut v635: u32;
	let mut v636: u64;
	let mut v639: u32;
	let mut v640: u64;
	let mut v643: u32;
	let mut v644: u64;
	let mut v647: u32;
	let mut v648: u64;
	let mut v651: u32;
	let mut v652: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v675: u32;
	let mut v676: u64;
	let mut v679: u32;
	let mut v680: u64;
	let mut v683: u32;
	let mut v684: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v691: u32;
	let mut v692: u64;
	let mut v695: u32;
	let mut v696: u64;
	let mut v699: u32;
	let mut v700: u64;
	let mut v703: u32;
	let mut v704: u64;
	let mut v707: u32;
	let mut v708: u64;
	let mut v711: u32;
	let mut v712: u64;
	let mut v715: u32;
	let mut v716: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v723: u32;
	let mut v724: u64;
	let mut v725: u64;
	let mut v726: u32;
	let mut v727: u64;
	let mut v729: u64;
	let mut v733: u32;
	let mut v738: u64;
	let mut v739: u32;
	let mut v740: u64;
	let mut v743: u32;
	let mut v744: u64;
	let mut v747: u32;
	let mut v748: u64;
	let mut v751: u32;
	let mut v752: u64;
	let mut v755: u32;
	let mut v756: u64;
	let mut v759: u32;
	let mut v760: u64;
	let mut v763: u32;
	let mut v764: u64;
	let mut v767: u32;
	let mut v768: u64;
	let mut v771: u32;
	let mut v772: u64;
	let mut v775: u32;
	let mut v776: u64;
	let mut v779: u32;
	let mut v780: u64;
	let mut v783: u32;
	let mut v784: u64;
	let mut v787: u32;
	let mut v788: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v795: u32;
	let mut v796: u64;
	let mut v799: u32;
	let mut v800: u64;
	let mut v803: u32;
	let mut v804: u64;
	let mut v807: u32;
	let mut v808: u64;
	let mut v811: u32;
	let mut v812: u64;
	let mut v815: u32;
	let mut v816: u64;
	let mut v819: u32;
	let mut v820: u64;
	let mut v823: u32;
	let mut v824: u64;
	let mut v827: u32;
	let mut v828: u64;
	let mut v831: u32;
	let mut v832: u64;
	let mut v835: u32;
	let mut v836: u64;
	let mut v839: u32;
	let mut v840: u64;
	let mut v843: u32;
	let mut v844: u64;
	let mut v847: u32;
	let mut v848: u64;
	let mut v851: u32;
	let mut v852: u64;
	let mut v855: u32;
	let mut v856: u64;
	let mut v859: u32;
	let mut v860: u64;
	let mut v863: u32;
	let mut v864: u64;
	let mut v867: u32;
	let mut v868: u64;
	let mut v869: u64;
	let mut v870: u32;
	let mut v871: u64;
	let mut v873: u64;
	let mut v877: u32;
	let mut v882: u64;
	let mut v883: u32;
	let mut v884: u64;
	let mut v887: u32;
	let mut v888: u64;
	let mut v891: u32;
	let mut v892: u64;
	let mut v895: u32;
	let mut v896: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v903: u32;
	let mut v904: u64;
	let mut v907: u32;
	let mut v908: u64;
	let mut v911: u32;
	let mut v912: u64;
	let mut v915: u32;
	let mut v916: u64;
	let mut v919: u32;
	let mut v920: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v927: u32;
	let mut v928: u64;
	let mut v931: u32;
	let mut v932: u64;
	let mut v935: u32;
	let mut v936: u64;
	let mut v939: u32;
	let mut v940: u64;
	let mut v943: u32;
	let mut v944: u64;
	let mut v947: u32;
	let mut v948: u64;
	let mut v951: u32;
	let mut v952: u64;
	let mut v955: u32;
	let mut v956: u64;
	let mut v959: u32;
	let mut v960: u64;
	let mut v963: u32;
	let mut v964: u64;
	let mut v967: u32;
	let mut v968: u64;
	let mut v971: u32;
	let mut v972: u64;
	let mut v975: u32;
	let mut v976: u64;
	let mut v979: u32;
	let mut v980: u64;
	let mut v983: u32;
	let mut v984: u64;
	let mut v987: u32;
	let mut v988: u64;
	let mut v991: u32;
	let mut v992: u64;
	let mut v995: u32;
	let mut v996: u64;
	let mut v999: u32;
	let mut v1000: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1007: u32;
	let mut v1008: u64;
	let mut v1011: u32;
	let mut v1012: u64;
	let mut v1013: u64;
	let mut v1014: u32;
	let mut v1015: u64;
	let mut v1017: u64;
	let mut v1021: u32;
	let mut v1026: u64;
	let mut v1027: u32;
	let mut v1028: u64;
	let mut v1031: u32;
	let mut v1032: u64;
	let mut v1035: u32;
	let mut v1036: u64;
	let mut v1039: u32;
	let mut v1040: u64;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1047: u32;
	let mut v1048: u64;
	let mut v1051: u32;
	let mut v1052: u64;
	let mut v1055: u32;
	let mut v1056: u64;
	let mut v1059: u32;
	let mut v1060: u64;
	let mut v1063: u32;
	let mut v1064: u64;
	let mut v1067: u32;
	let mut v1068: u64;
	let mut v1071: u32;
	let mut v1072: u64;
	let mut v1075: u32;
	let mut v1076: u64;
	let mut v1079: u32;
	let mut v1080: u64;
	let mut v1083: u32;
	let mut v1084: u64;
	let mut v1087: u32;
	let mut v1088: u64;
	let mut v1091: u32;
	let mut v1092: u64;
	let mut v1095: u32;
	let mut v1096: u64;
	let mut v1099: u32;
	let mut v1100: u64;
	let mut v1103: u32;
	let mut v1104: u64;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1111: u32;
	let mut v1112: u64;
	let mut v1115: u32;
	let mut v1116: u64;
	let mut v1119: u32;
	let mut v1120: u64;
	let mut v1123: u32;
	let mut v1124: u64;
	let mut v1127: u32;
	let mut v1128: u64;
	let mut v1131: u32;
	let mut v1132: u64;
	let mut v1135: u32;
	let mut v1136: u64;
	let mut v1139: u32;
	let mut v1140: u64;
	let mut v1143: u32;
	let mut v1144: u64;
	let mut v1147: u32;
	let mut v1148: u64;
	let mut v1151: u32;
	let mut v1152: u64;
	let mut v1155: u32;
	let mut v1156: u64;
	let mut v1157: u64;
	let mut v1158: u32;
	let mut v1159: u64;
	let mut v1161: u64;
	let mut v1165: u32;
	let mut v1170: u64;
	let mut v1171: u32;
	let mut v1172: u64;
	let mut v1175: u32;
	let mut v1176: u64;
	let mut v1179: u32;
	let mut v1180: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1187: u32;
	let mut v1188: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1195: u32;
	let mut v1196: u64;
	let mut v1199: u32;
	let mut v1200: u64;
	let mut v1203: u32;
	let mut v1204: u64;
	let mut v1207: u32;
	let mut v1208: u64;
	let mut v1211: u32;
	let mut v1212: u64;
	let mut v1215: u32;
	let mut v1216: u64;
	let mut v1219: u32;
	let mut v1220: u64;
	let mut v1223: u32;
	let mut v1224: u64;
	let mut v1227: u32;
	let mut v1228: u64;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1235: u32;
	let mut v1236: u64;
	let mut v1239: u32;
	let mut v1240: u64;
	let mut v1243: u32;
	let mut v1244: u64;
	let mut v1247: u32;
	let mut v1248: u64;
	let mut v1251: u32;
	let mut v1252: u64;
	let mut v1255: u32;
	let mut v1256: u64;
	let mut v1259: u32;
	let mut v1260: u64;
	let mut v1263: u32;
	let mut v1264: u64;
	let mut v1267: u32;
	let mut v1268: u64;
	let mut v1271: u32;
	let mut v1272: u64;
	let mut v1275: u32;
	let mut v1276: u64;
	let mut v1279: u32;
	let mut v1280: u64;
	let mut v1283: u32;
	let mut v1284: u64;
	let mut v1287: u32;
	let mut v1288: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1295: u32;
	let mut v1296: u64;
	let mut v1299: u32;
	let mut v1300: u64;
	let mut v1301: u64;
	let mut v1302: u32;
	let mut v1303: u64;
	let mut v1305: u64;
	let mut v1309: u32;
	let mut v1314: u64;
	let mut v1315: u32;
	let mut v1316: u64;
	let mut v1319: u32;
	let mut v1320: u64;
	let mut v1323: u32;
	let mut v1324: u64;
	let mut v1327: u32;
	let mut v1328: u64;
	let mut v1331: u32;
	let mut v1332: u64;
	let mut v1335: u32;
	let mut v1336: u64;
	let mut v1339: u32;
	let mut v1340: u64;
	let mut v1343: u32;
	let mut v1344: u64;
	let mut v1347: u32;
	let mut v1348: u64;
	let mut v1351: u32;
	let mut v1352: u64;
	let mut v1355: u32;
	let mut v1356: u64;
	let mut v1359: u32;
	let mut v1360: u64;
	let mut v1363: u32;
	let mut v1364: u64;
	let mut v1367: u32;
	let mut v1368: u64;
	let mut v1371: u32;
	let mut v1372: u64;
	let mut v1375: u32;
	let mut v1376: u64;
	let mut v1379: u32;
	let mut v1380: u64;
	let mut v1383: u32;
	let mut v1384: u64;
	let mut v1387: u32;
	let mut v1388: u64;
	let mut v1391: u32;
	let mut v1392: u64;
	let mut v1395: u32;
	let mut v1396: u64;
	let mut v1399: u32;
	let mut v1400: u64;
	let mut v1403: u32;
	let mut v1404: u64;
	let mut v1407: u32;
	let mut v1408: u64;
	let mut v1411: u32;
	let mut v1412: u64;
	let mut v1415: u32;
	let mut v1416: u64;
	let mut v1419: u32;
	let mut v1420: u64;
	let mut v1423: u32;
	let mut v1424: u64;
	let mut v1427: u32;
	let mut v1428: u64;
	let mut v1431: u32;
	let mut v1432: u64;
	let mut v1435: u32;
	let mut v1436: u64;
	let mut v1439: u32;
	let mut v1440: u64;
	let mut v1443: u32;
	let mut v1444: u64;
	let mut v1445: u64;
	let mut v1446: u32;
	let mut v1447: u64;
	let mut v1449: u64;
	v41 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (cx.fp as u64 + 7936);
	v97 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v99 = (cx.fp as u64 + 37376);
	{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v41)] as *const u8, (v97 as u64) as *mut u8, 176); }
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v41)] as *const u8, (v96 as u64) as *mut u8, 176); }
	v102 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, a27);
	if ((v102 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v106 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, v102);
			v110 = a1.wrapping_add((((v102.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v113 = a2.wrapping_add(((v102.wrapping_mul(v94) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = a4.wrapping_add(v119);
			v121 = a5.wrapping_add(v119);
			v124 = add_r(splat(a27.wrapping_sub(v106).wrapping_mul(8u32) as u32), a28);
			v129 = (((v120.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v124, splat(v129 as u32));
			v131 = v130;
			v132 = bic_r(v41, v131);
			v133 = any(&v132);
			if v133 {
				'b8: {
					v136 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v137 = (v136 != 0u32);
					if v137 {
						v152 = splat(if v137 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v148 = (((v121.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v150 = bsl_r(v132, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
						v152 = v150;
						break 'b8;
					}
				}
				v153 = bsl_r(v132, v152, v130);
				v140 = v153;
				break 'b7;
			} else {
				v140 = v130;
				break 'b7;
			}
		}
		v141 = v140;
		v142 = and_r(v41, v141);
		v143 = bic_r(v41, v142);
		v144 = any(&v143);
		if v144 {
			'b13: {
				v155 = v113.wrapping_add(16u64);
				v156 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v156.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v162 = v110.wrapping_add(16u64);
					v163 = (((v162 as u64)) as *const u32).read_unaligned();
					v164 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v163);
					(((v164.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v167 = (((v162 as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v167);
					(((v168.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v171 = (((v162 as u64)) as *const u32).read_unaligned();
					v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v171);
					(((v172.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v175 = (((v162 as u64)) as *const u32).read_unaligned();
					v176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v175);
					(((v176.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v179 = (((v162 as u64)) as *const u32).read_unaligned();
					v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v179);
					(((v180.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v183 = (((v162 as u64)) as *const u32).read_unaligned();
					v184 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v183);
					(((v184.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v187 = (((v162 as u64)) as *const u32).read_unaligned();
					v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v187);
					(((v188.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v191 = (((v162 as u64)) as *const u32).read_unaligned();
					v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v191);
					(((v192.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v195 = (((v162 as u64)) as *const u32).read_unaligned();
					v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v195);
					(((v196.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v199 = (((v162 as u64)) as *const u32).read_unaligned();
					v200 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v199);
					(((v200.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v203 = (((v162 as u64)) as *const u32).read_unaligned();
					v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v203);
					(((v204.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v207 = (((v162 as u64)) as *const u32).read_unaligned();
					v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v207);
					(((v208.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v211 = (((v162 as u64)) as *const u32).read_unaligned();
					v212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v211);
					(((v212.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v215 = (((v162 as u64)) as *const u32).read_unaligned();
					v216 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v215);
					(((v216.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v219 = (((v162 as u64)) as *const u32).read_unaligned();
					v220 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v219);
					(((v220.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v223 = (((v162 as u64)) as *const u32).read_unaligned();
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v223);
					(((v224.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v227 = (((v162 as u64)) as *const u32).read_unaligned();
					v228 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v227);
					(((v228.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v231 = (((v162 as u64)) as *const u32).read_unaligned();
					v232 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v231);
					(((v232.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v235 = (((v162 as u64)) as *const u32).read_unaligned();
					v236 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v235);
					(((v236.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v239 = (((v162 as u64)) as *const u32).read_unaligned();
					v240 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v239);
					(((v240.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v243 = (((v162 as u64)) as *const u32).read_unaligned();
					v244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v243);
					(((v244.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v247 = (((v162 as u64)) as *const u32).read_unaligned();
					v248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v247);
					(((v248.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v251 = (((v162 as u64)) as *const u32).read_unaligned();
					v252 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v251);
					(((v252.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v255 = (((v162 as u64)) as *const u32).read_unaligned();
					v256 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v255);
					(((v256.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v259 = (((v162 as u64)) as *const u32).read_unaligned();
					v260 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v259);
					(((v260.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v263 = (((v162 as u64)) as *const u32).read_unaligned();
					v264 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v263);
					(((v264.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v267 = (((v162 as u64)) as *const u32).read_unaligned();
					v268 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v267);
					(((v268.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v271 = (((v162 as u64)) as *const u32).read_unaligned();
					v272 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v271);
					(((v272.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v275 = (((v162 as u64)) as *const u32).read_unaligned();
					v276 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v275);
					(((v276.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v279 = (((v162 as u64)) as *const u32).read_unaligned();
					v280 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v279);
					(((v280.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v283 = (((v162 as u64)) as *const u32).read_unaligned();
					v284 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v283);
					(((v284.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v287 = (((v162 as u64)) as *const u32).read_unaligned();
					v288 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v287);
					(((v288.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v291 = (((v162 as u64)) as *const u32).read_unaligned();
					v292 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v291);
					v293 = (((v96 as u64)) as *const u64).read_unaligned();
					v294 = (((v162 as u64)) as *const u32).read_unaligned();
					v295 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v293, v294);
					v297 = (((v295.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v292, v297);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v301 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v301.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v306 = v110.wrapping_add(20u64);
					v307 = (((v306 as u64)) as *const u32).read_unaligned();
					v308 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v307);
					(((v308.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v311 = (((v306 as u64)) as *const u32).read_unaligned();
					v312 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v311);
					(((v312.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v315 = (((v306 as u64)) as *const u32).read_unaligned();
					v316 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v315);
					(((v316.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v319 = (((v306 as u64)) as *const u32).read_unaligned();
					v320 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v319);
					(((v320.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v323 = (((v306 as u64)) as *const u32).read_unaligned();
					v324 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v323);
					(((v324.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v327 = (((v306 as u64)) as *const u32).read_unaligned();
					v328 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v327);
					(((v328.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v331 = (((v306 as u64)) as *const u32).read_unaligned();
					v332 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v331);
					(((v332.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v335 = (((v306 as u64)) as *const u32).read_unaligned();
					v336 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v335);
					(((v336.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v339 = (((v306 as u64)) as *const u32).read_unaligned();
					v340 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v339);
					(((v340.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v343 = (((v306 as u64)) as *const u32).read_unaligned();
					v344 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v343);
					(((v344.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v347 = (((v306 as u64)) as *const u32).read_unaligned();
					v348 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v347);
					(((v348.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v351 = (((v306 as u64)) as *const u32).read_unaligned();
					v352 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v351);
					(((v352.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v355 = (((v306 as u64)) as *const u32).read_unaligned();
					v356 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v355);
					(((v356.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v359 = (((v306 as u64)) as *const u32).read_unaligned();
					v360 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v359);
					(((v360.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v363 = (((v306 as u64)) as *const u32).read_unaligned();
					v364 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v363);
					(((v364.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v367 = (((v306 as u64)) as *const u32).read_unaligned();
					v368 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v367);
					(((v368.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v371 = (((v306 as u64)) as *const u32).read_unaligned();
					v372 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v371);
					(((v372.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v375 = (((v306 as u64)) as *const u32).read_unaligned();
					v376 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v375);
					(((v376.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v379 = (((v306 as u64)) as *const u32).read_unaligned();
					v380 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v379);
					(((v380.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v383 = (((v306 as u64)) as *const u32).read_unaligned();
					v384 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v383);
					(((v384.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v387 = (((v306 as u64)) as *const u32).read_unaligned();
					v388 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v387);
					(((v388.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v391 = (((v306 as u64)) as *const u32).read_unaligned();
					v392 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v391);
					(((v392.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v395 = (((v306 as u64)) as *const u32).read_unaligned();
					v396 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v395);
					(((v396.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v399 = (((v306 as u64)) as *const u32).read_unaligned();
					v400 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v399);
					(((v400.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v403 = (((v306 as u64)) as *const u32).read_unaligned();
					v404 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v403);
					(((v404.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v407 = (((v306 as u64)) as *const u32).read_unaligned();
					v408 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v407);
					(((v408.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v411 = (((v306 as u64)) as *const u32).read_unaligned();
					v412 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v411);
					(((v412.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v415 = (((v306 as u64)) as *const u32).read_unaligned();
					v416 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v415);
					(((v416.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v419 = (((v306 as u64)) as *const u32).read_unaligned();
					v420 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v419);
					(((v420.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v423 = (((v306 as u64)) as *const u32).read_unaligned();
					v424 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v423);
					(((v424.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v427 = (((v306 as u64)) as *const u32).read_unaligned();
					v428 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v427);
					(((v428.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v431 = (((v306 as u64)) as *const u32).read_unaligned();
					v432 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v431);
					(((v432.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v435 = (((v306 as u64)) as *const u32).read_unaligned();
					v436 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v435);
					v437 = (((v96 as u64)) as *const u64).read_unaligned();
					v438 = (((v306 as u64)) as *const u32).read_unaligned();
					v439 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v437, v438);
					v441 = (((v439.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v436, v441);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v445 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v445.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v450 = v110.wrapping_add(24u64);
					v451 = (((v450 as u64)) as *const u32).read_unaligned();
					v452 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v451);
					(((v452.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v455 = (((v450 as u64)) as *const u32).read_unaligned();
					v456 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v455);
					(((v456.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v459 = (((v450 as u64)) as *const u32).read_unaligned();
					v460 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v459);
					(((v460.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v463 = (((v450 as u64)) as *const u32).read_unaligned();
					v464 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v463);
					(((v464.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v467 = (((v450 as u64)) as *const u32).read_unaligned();
					v468 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v467);
					(((v468.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v471 = (((v450 as u64)) as *const u32).read_unaligned();
					v472 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v471);
					(((v472.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v475 = (((v450 as u64)) as *const u32).read_unaligned();
					v476 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v475);
					(((v476.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v479 = (((v450 as u64)) as *const u32).read_unaligned();
					v480 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v479);
					(((v480.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v483 = (((v450 as u64)) as *const u32).read_unaligned();
					v484 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v483);
					(((v484.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v487 = (((v450 as u64)) as *const u32).read_unaligned();
					v488 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v487);
					(((v488.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v491 = (((v450 as u64)) as *const u32).read_unaligned();
					v492 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v491);
					(((v492.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v495 = (((v450 as u64)) as *const u32).read_unaligned();
					v496 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v495);
					(((v496.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v499 = (((v450 as u64)) as *const u32).read_unaligned();
					v500 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v499);
					(((v500.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v503 = (((v450 as u64)) as *const u32).read_unaligned();
					v504 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v503);
					(((v504.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v507 = (((v450 as u64)) as *const u32).read_unaligned();
					v508 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v507);
					(((v508.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v511 = (((v450 as u64)) as *const u32).read_unaligned();
					v512 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v511);
					(((v512.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v515 = (((v450 as u64)) as *const u32).read_unaligned();
					v516 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v515);
					(((v516.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v519 = (((v450 as u64)) as *const u32).read_unaligned();
					v520 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v519);
					(((v520.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v523 = (((v450 as u64)) as *const u32).read_unaligned();
					v524 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v523);
					(((v524.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v527 = (((v450 as u64)) as *const u32).read_unaligned();
					v528 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v527);
					(((v528.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v531 = (((v450 as u64)) as *const u32).read_unaligned();
					v532 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v531);
					(((v532.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v535 = (((v450 as u64)) as *const u32).read_unaligned();
					v536 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v535);
					(((v536.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v539 = (((v450 as u64)) as *const u32).read_unaligned();
					v540 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v539);
					(((v540.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v543 = (((v450 as u64)) as *const u32).read_unaligned();
					v544 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v543);
					(((v544.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v547 = (((v450 as u64)) as *const u32).read_unaligned();
					v548 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v547);
					(((v548.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v551 = (((v450 as u64)) as *const u32).read_unaligned();
					v552 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v551);
					(((v552.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v555 = (((v450 as u64)) as *const u32).read_unaligned();
					v556 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v555);
					(((v556.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v559 = (((v450 as u64)) as *const u32).read_unaligned();
					v560 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v559);
					(((v560.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v563 = (((v450 as u64)) as *const u32).read_unaligned();
					v564 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v563);
					(((v564.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v567 = (((v450 as u64)) as *const u32).read_unaligned();
					v568 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v567);
					(((v568.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v571 = (((v450 as u64)) as *const u32).read_unaligned();
					v572 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v571);
					(((v572.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v575 = (((v450 as u64)) as *const u32).read_unaligned();
					v576 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v575);
					(((v576.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v579 = (((v450 as u64)) as *const u32).read_unaligned();
					v580 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v579);
					v581 = (((v96 as u64)) as *const u64).read_unaligned();
					v582 = (((v450 as u64)) as *const u32).read_unaligned();
					v583 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v581, v582);
					v585 = (((v583.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v580, v585);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v589 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v589.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v594 = v110.wrapping_add(28u64);
					v595 = (((v594 as u64)) as *const u32).read_unaligned();
					v596 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v595);
					(((v596.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v599 = (((v594 as u64)) as *const u32).read_unaligned();
					v600 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v599);
					(((v600.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v603 = (((v594 as u64)) as *const u32).read_unaligned();
					v604 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v603);
					(((v604.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v607 = (((v594 as u64)) as *const u32).read_unaligned();
					v608 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v607);
					(((v608.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v611 = (((v594 as u64)) as *const u32).read_unaligned();
					v612 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v611);
					(((v612.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v615 = (((v594 as u64)) as *const u32).read_unaligned();
					v616 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v615);
					(((v616.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v619 = (((v594 as u64)) as *const u32).read_unaligned();
					v620 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v619);
					(((v620.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v623 = (((v594 as u64)) as *const u32).read_unaligned();
					v624 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v623);
					(((v624.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v627 = (((v594 as u64)) as *const u32).read_unaligned();
					v628 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v627);
					(((v628.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v631 = (((v594 as u64)) as *const u32).read_unaligned();
					v632 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v631);
					(((v632.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v635 = (((v594 as u64)) as *const u32).read_unaligned();
					v636 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v635);
					(((v636.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v639 = (((v594 as u64)) as *const u32).read_unaligned();
					v640 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v639);
					(((v640.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v643 = (((v594 as u64)) as *const u32).read_unaligned();
					v644 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v643);
					(((v644.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v647 = (((v594 as u64)) as *const u32).read_unaligned();
					v648 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v647);
					(((v648.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v651 = (((v594 as u64)) as *const u32).read_unaligned();
					v652 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v651);
					(((v652.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v655 = (((v594 as u64)) as *const u32).read_unaligned();
					v656 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v655);
					(((v656.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v659 = (((v594 as u64)) as *const u32).read_unaligned();
					v660 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v659);
					(((v660.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v663 = (((v594 as u64)) as *const u32).read_unaligned();
					v664 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v663);
					(((v664.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v667 = (((v594 as u64)) as *const u32).read_unaligned();
					v668 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v667);
					(((v668.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v671 = (((v594 as u64)) as *const u32).read_unaligned();
					v672 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v671);
					(((v672.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v675 = (((v594 as u64)) as *const u32).read_unaligned();
					v676 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v675);
					(((v676.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v679 = (((v594 as u64)) as *const u32).read_unaligned();
					v680 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v679);
					(((v680.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v683 = (((v594 as u64)) as *const u32).read_unaligned();
					v684 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v683);
					(((v684.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v687 = (((v594 as u64)) as *const u32).read_unaligned();
					v688 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v687);
					(((v688.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v691 = (((v594 as u64)) as *const u32).read_unaligned();
					v692 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v691);
					(((v692.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v695 = (((v594 as u64)) as *const u32).read_unaligned();
					v696 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v695);
					(((v696.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v699 = (((v594 as u64)) as *const u32).read_unaligned();
					v700 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v699);
					(((v700.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v703 = (((v594 as u64)) as *const u32).read_unaligned();
					v704 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v703);
					(((v704.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v707 = (((v594 as u64)) as *const u32).read_unaligned();
					v708 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v707);
					(((v708.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v711 = (((v594 as u64)) as *const u32).read_unaligned();
					v712 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v711);
					(((v712.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v715 = (((v594 as u64)) as *const u32).read_unaligned();
					v716 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v715);
					(((v716.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v719 = (((v594 as u64)) as *const u32).read_unaligned();
					v720 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v719);
					(((v720.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v723 = (((v594 as u64)) as *const u32).read_unaligned();
					v724 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v723);
					v725 = (((v96 as u64)) as *const u64).read_unaligned();
					v726 = (((v594 as u64)) as *const u32).read_unaligned();
					v727 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v725, v726);
					v729 = (((v727.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v724, v729);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v733 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v733.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v738 = v110.wrapping_add(32u64);
					v739 = (((v738 as u64)) as *const u32).read_unaligned();
					v740 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v739);
					(((v740.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v743 = (((v738 as u64)) as *const u32).read_unaligned();
					v744 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v743);
					(((v744.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v747 = (((v738 as u64)) as *const u32).read_unaligned();
					v748 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v747);
					(((v748.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v751 = (((v738 as u64)) as *const u32).read_unaligned();
					v752 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v751);
					(((v752.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v755 = (((v738 as u64)) as *const u32).read_unaligned();
					v756 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v755);
					(((v756.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v759 = (((v738 as u64)) as *const u32).read_unaligned();
					v760 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v759);
					(((v760.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v763 = (((v738 as u64)) as *const u32).read_unaligned();
					v764 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v763);
					(((v764.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v767 = (((v738 as u64)) as *const u32).read_unaligned();
					v768 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v767);
					(((v768.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v771 = (((v738 as u64)) as *const u32).read_unaligned();
					v772 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v771);
					(((v772.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v775 = (((v738 as u64)) as *const u32).read_unaligned();
					v776 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v775);
					(((v776.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v779 = (((v738 as u64)) as *const u32).read_unaligned();
					v780 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v779);
					(((v780.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v783 = (((v738 as u64)) as *const u32).read_unaligned();
					v784 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v783);
					(((v784.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v787 = (((v738 as u64)) as *const u32).read_unaligned();
					v788 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v787);
					(((v788.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v791 = (((v738 as u64)) as *const u32).read_unaligned();
					v792 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v791);
					(((v792.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v795 = (((v738 as u64)) as *const u32).read_unaligned();
					v796 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v795);
					(((v796.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v799 = (((v738 as u64)) as *const u32).read_unaligned();
					v800 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v799);
					(((v800.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v803 = (((v738 as u64)) as *const u32).read_unaligned();
					v804 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v803);
					(((v804.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v807 = (((v738 as u64)) as *const u32).read_unaligned();
					v808 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v807);
					(((v808.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v811 = (((v738 as u64)) as *const u32).read_unaligned();
					v812 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v811);
					(((v812.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v815 = (((v738 as u64)) as *const u32).read_unaligned();
					v816 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v815);
					(((v816.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v819 = (((v738 as u64)) as *const u32).read_unaligned();
					v820 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v819);
					(((v820.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v823 = (((v738 as u64)) as *const u32).read_unaligned();
					v824 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v823);
					(((v824.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v827 = (((v738 as u64)) as *const u32).read_unaligned();
					v828 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v827);
					(((v828.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v831 = (((v738 as u64)) as *const u32).read_unaligned();
					v832 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v831);
					(((v832.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v835 = (((v738 as u64)) as *const u32).read_unaligned();
					v836 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v835);
					(((v836.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v839 = (((v738 as u64)) as *const u32).read_unaligned();
					v840 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v839);
					(((v840.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v843 = (((v738 as u64)) as *const u32).read_unaligned();
					v844 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v843);
					(((v844.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v847 = (((v738 as u64)) as *const u32).read_unaligned();
					v848 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v847);
					(((v848.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v851 = (((v738 as u64)) as *const u32).read_unaligned();
					v852 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v851);
					(((v852.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v855 = (((v738 as u64)) as *const u32).read_unaligned();
					v856 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v855);
					(((v856.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v859 = (((v738 as u64)) as *const u32).read_unaligned();
					v860 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v859);
					(((v860.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v863 = (((v738 as u64)) as *const u32).read_unaligned();
					v864 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v863);
					(((v864.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v867 = (((v738 as u64)) as *const u32).read_unaligned();
					v868 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v867);
					v869 = (((v96 as u64)) as *const u64).read_unaligned();
					v870 = (((v738 as u64)) as *const u32).read_unaligned();
					v871 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v869, v870);
					v873 = (((v871.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v868, v873);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v877 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v877.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v882 = v110.wrapping_add(36u64);
					v883 = (((v882 as u64)) as *const u32).read_unaligned();
					v884 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v883);
					(((v884.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v887 = (((v882 as u64)) as *const u32).read_unaligned();
					v888 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v887);
					(((v888.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v891 = (((v882 as u64)) as *const u32).read_unaligned();
					v892 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v891);
					(((v892.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v895 = (((v882 as u64)) as *const u32).read_unaligned();
					v896 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v895);
					(((v896.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v899 = (((v882 as u64)) as *const u32).read_unaligned();
					v900 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v899);
					(((v900.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v903 = (((v882 as u64)) as *const u32).read_unaligned();
					v904 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v903);
					(((v904.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v907 = (((v882 as u64)) as *const u32).read_unaligned();
					v908 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v907);
					(((v908.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v911 = (((v882 as u64)) as *const u32).read_unaligned();
					v912 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v911);
					(((v912.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v915 = (((v882 as u64)) as *const u32).read_unaligned();
					v916 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v915);
					(((v916.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v919 = (((v882 as u64)) as *const u32).read_unaligned();
					v920 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v919);
					(((v920.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v923 = (((v882 as u64)) as *const u32).read_unaligned();
					v924 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v923);
					(((v924.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v927 = (((v882 as u64)) as *const u32).read_unaligned();
					v928 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v927);
					(((v928.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v931 = (((v882 as u64)) as *const u32).read_unaligned();
					v932 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v931);
					(((v932.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v935 = (((v882 as u64)) as *const u32).read_unaligned();
					v936 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v935);
					(((v936.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v939 = (((v882 as u64)) as *const u32).read_unaligned();
					v940 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v939);
					(((v940.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v943 = (((v882 as u64)) as *const u32).read_unaligned();
					v944 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v943);
					(((v944.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v947 = (((v882 as u64)) as *const u32).read_unaligned();
					v948 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v947);
					(((v948.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v951 = (((v882 as u64)) as *const u32).read_unaligned();
					v952 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v951);
					(((v952.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v955 = (((v882 as u64)) as *const u32).read_unaligned();
					v956 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v955);
					(((v956.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v959 = (((v882 as u64)) as *const u32).read_unaligned();
					v960 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v959);
					(((v960.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v963 = (((v882 as u64)) as *const u32).read_unaligned();
					v964 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v963);
					(((v964.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v967 = (((v882 as u64)) as *const u32).read_unaligned();
					v968 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v967);
					(((v968.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v971 = (((v882 as u64)) as *const u32).read_unaligned();
					v972 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v971);
					(((v972.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v975 = (((v882 as u64)) as *const u32).read_unaligned();
					v976 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v975);
					(((v976.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v979 = (((v882 as u64)) as *const u32).read_unaligned();
					v980 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v979);
					(((v980.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v983 = (((v882 as u64)) as *const u32).read_unaligned();
					v984 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v983);
					(((v984.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v987 = (((v882 as u64)) as *const u32).read_unaligned();
					v988 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v987);
					(((v988.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v991 = (((v882 as u64)) as *const u32).read_unaligned();
					v992 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v991);
					(((v992.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v995 = (((v882 as u64)) as *const u32).read_unaligned();
					v996 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v995);
					(((v996.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v999 = (((v882 as u64)) as *const u32).read_unaligned();
					v1000 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v999);
					(((v1000.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1003 = (((v882 as u64)) as *const u32).read_unaligned();
					v1004 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1003);
					(((v1004.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1007 = (((v882 as u64)) as *const u32).read_unaligned();
					v1008 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1007);
					(((v1008.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1011 = (((v882 as u64)) as *const u32).read_unaligned();
					v1012 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1011);
					v1013 = (((v96 as u64)) as *const u64).read_unaligned();
					v1014 = (((v882 as u64)) as *const u32).read_unaligned();
					v1015 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1013, v1014);
					v1017 = (((v1015.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1012, v1017);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1021 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v1021.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1026 = v110.wrapping_add(40u64);
					v1027 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1028 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1027);
					(((v1028.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1031 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1032 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1031);
					(((v1032.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1035 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1036 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1035);
					(((v1036.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1039 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1040 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1039);
					(((v1040.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1043 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1044 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1043);
					(((v1044.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1047 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1048 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1047);
					(((v1048.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1051 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1052 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1051);
					(((v1052.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1055 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1056 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1055);
					(((v1056.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1059 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1060 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1059);
					(((v1060.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1063 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1064 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1063);
					(((v1064.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1067 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1068 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1067);
					(((v1068.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1071 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1072 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1071);
					(((v1072.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1075 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1076 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1075);
					(((v1076.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1079 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1080 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1079);
					(((v1080.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1083 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1084 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1083);
					(((v1084.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1087 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1088 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1087);
					(((v1088.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1091 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1092 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1091);
					(((v1092.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1095 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1096 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1095);
					(((v1096.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1099 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1100 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1099);
					(((v1100.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1103 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1104 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1103);
					(((v1104.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1107 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1108 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1107);
					(((v1108.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1111 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1112 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1111);
					(((v1112.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1115 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1115);
					(((v1116.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1119 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1119);
					(((v1120.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1123 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1123);
					(((v1124.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1127 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1127);
					(((v1128.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1131 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1131);
					(((v1132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1135 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1135);
					(((v1136.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1139 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1139);
					(((v1140.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1143 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1143);
					(((v1144.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1147 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1147);
					(((v1148.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1151 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1151);
					(((v1152.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1155 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1155);
					v1157 = (((v96 as u64)) as *const u64).read_unaligned();
					v1158 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1159 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1157, v1158);
					v1161 = (((v1159.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1156, v1161);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			'b34: {
				v1165 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v1165.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1170 = v110.wrapping_add(44u64);
					v1171 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1171);
					(((v1172.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1175 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1175);
					(((v1176.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1179);
					(((v1180.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1184 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1183);
					(((v1184.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1187);
					(((v1188.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1191);
					(((v1192.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1195);
					(((v1196.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1200 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1199);
					(((v1200.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1203);
					(((v1204.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1207);
					(((v1208.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1211 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1211);
					(((v1212.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1216 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1215);
					(((v1216.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1219 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1220 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1219);
					(((v1220.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1223 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1223);
					(((v1224.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1228 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1227);
					(((v1228.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1232 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1231);
					(((v1232.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1236 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1235);
					(((v1236.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1240 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1239);
					(((v1240.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1243);
					(((v1244.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1247);
					(((v1248.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1252 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1251);
					(((v1252.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1256 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1255);
					(((v1256.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1260 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1259);
					(((v1260.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1264 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1263);
					(((v1264.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1268 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1267);
					(((v1268.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1272 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1271);
					(((v1272.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1276 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1275);
					(((v1276.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1280 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1279);
					(((v1280.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1284 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1283);
					(((v1284.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1288 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1287);
					(((v1288.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1291 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1292 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1291);
					(((v1292.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1295 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1296 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1295);
					(((v1296.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1299 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1300 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1299);
					v1301 = (((v96 as u64)) as *const u64).read_unaligned();
					v1302 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1303 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1301, v1302);
					v1305 = (((v1303.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1300, v1305);
					break 'b34;
				} else {
					break 'b34;
				}
			}
			v1309 = (((v155 as u64)) as *const u32).read_unaligned();
			if ((((v1309.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
				v1314 = v110.wrapping_add(48u64);
				v1315 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1316 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1315);
				(((v1316.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
				v1319 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1320 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1319);
				(((v1320.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1323 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1324 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1323);
				(((v1324.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1327 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1328 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1327);
				(((v1328.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1331 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1332 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1331);
				(((v1332.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1335 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1336 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1335);
				(((v1336.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1339 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1340 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1339);
				(((v1340.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1343 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1344 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1343);
				(((v1344.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1347 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1348 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1347);
				(((v1348.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1351 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1352 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1351);
				(((v1352.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1355 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1356 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1355);
				(((v1356.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1359 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1360 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1359);
				(((v1360.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1363 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1364 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1363);
				(((v1364.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v1367 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1368 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1367);
				(((v1368.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
				v1371 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1372 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1371);
				(((v1372.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1375 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1376 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1375);
				(((v1376.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1379 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1380 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1379);
				(((v1380.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1383 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1384 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1383);
				(((v1384.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1387 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1388 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1387);
				(((v1388.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1391 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1392 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1391);
				(((v1392.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1395 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1396 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1395);
				(((v1396.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1399 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1400 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1399);
				(((v1400.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1403 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1404 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1403);
				(((v1404.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1407 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1408 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1407);
				(((v1408.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1411 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1412 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1411);
				(((v1412.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1415 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1416 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1415);
				(((v1416.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1419 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1420 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1419);
				(((v1420.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1423 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1424 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1423);
				(((v1424.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1427 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1428 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1427);
				(((v1428.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1431 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1432 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1431);
				(((v1432.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1435 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1436 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1435);
				(((v1436.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1439 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1440 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1439);
				(((v1440.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1443 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1444 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1443);
				v1445 = (((v96 as u64)) as *const u64).read_unaligned();
				v1446 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1447 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1445, v1446);
				v1449 = (((v1447.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1444, v1449);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_bloom_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82fdb49151d30da0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v53: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = i1a0a0d277da17bd8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83047c188c3bf212(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8310720a7b166689(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ieef0ac403bdfc1d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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

