//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ix_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia095f48d55353918(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v110: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v85: R<1>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = mul_r(a4, splat(16u32 as u32));
			v25 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v23); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v23);
			v27 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
			v34 = add_r(v25, sub_r(a5, v27));
			v37 = clt_r(sub_r(a3, v25), v23);
			v38 = bic_r(v0, v37);
			v40 = bsl_r(v38, add_r(v25, v23), a3);
			(v46, v47, v48, v49) = (v0, v25, splat(v8 as u32), v34);
			'l3: loop {
				v50 = any(&v46);
				if v50 {
					v53 = clt_r(v47, v40);
					v54 = and_r(v46, v53);
					v55 = any(&v54);
					if v55 {
						'b12: {
							v59 = ceq_r(v47, v27);
							v60 = and_r(v54, v59);
							v61 = bic_r(v54, v60);
							v62 = any(&v61);
							if v62 {
								v67 = clt_r(sub_r(v40, v47), a4);
								v68 = and_r(v61, v67);
								v69 = bic_r(v61, v67);
								v70 = bsl_r(v68, v40, v48);
								v72 = bsl_r(v69, add_r(v47, a4), v70);
								(v78, v79, v80) = (v61, v47, v72);
								'l11: loop {
									'b19: {
										v81 = any(&v78);
										if v81 {
											v88 = clt_r(v79, v80);
											v89 = and_r(v78, v88);
											v90 = any(&v89);
											if v90 {
												v94 = R(core::array::from_fn(|r| vshlq_u32(add_r(v79, v80).0[r], vdupq_n_s32(-1))));
												v99 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v94)), R([vdupq_n_u32(0); 1]))), v89);
												v100 = i2405da3f1d57c78b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v89, a0, v99, v32);
												v101 = v100;
												v102 = and_r(v89, v101);
												v103 = bic_r(v89, v101);
												v105 = bsl_r(v102, add_r(v94, splat(1u32 as u32)), v79);
												v106 = bsl_r(v103, v94, v80);
												(v78, v79, v80) = (v89, v105, v106);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v85 = bsl_r(v61, add_r(v49, sub_r(v79, v47)), v49);
									(v75, v76) = (v72, v85);
									break 'b12;
								}
							} else {
								(v75, v76) = (v48, v49);
								break 'b12;
							}
						}
						if v55 {
							v110 = bsl_r(v54, add_r(v47, a4), v47);
							(v46, v47, v48, v49) = (v54, v110, v75, v76);
							continue 'l3;
						} else {
							v44 = v76;
							break 'b4;
						}
					} else {
						v44 = v49;
						break 'b4;
					}
				} else {
					v44 = v49;
					break 'b4;
				}
			}
		} else {
			v42 = ie8467edcedc4561c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, v16, a2, a3, a4, a5);
			v44 = v42;
			break 'b4;
		}
	}
	return v44;
}

/// `sk_few_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0a41ecb1aae32ea(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: i64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v37: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v24: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v87: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v13 = 0i64;
	(v15, v16, v17, v18, v19) = (v2, splat(0u32 as u32), v7, splat64(v13 as u64), splat64(v13 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v15);
			if v20 {
				v28 = cat_w(v16, R([vdupq_n_u32(0); 1]));
				v30 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v32 = lt64(v28, splat64(v30 as u64));
				v33 = and_r(v15, v32);
				v34 = any(&v33);
				if v34 {
					'b11: {
						v37 = a0.wrapping_add(1360u64);
						v40 = add64(splat64(v37 as u64), mul64(cat_w(v16, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
						v42 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v33, v16), 16);
						v44 = ne64(v42, a1);
						v45 = and_r(v33, v44);
						v46 = bic_r(v33, v45);
						v47 = bic_r(v46, v17);
						v48 = any(&v47);
						if v48 {
							v51 = add64(v40, splat64(8u64 as u64));
							v52 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v47, v16), 16);
							v54 = ge64s(splat64((0i64 as i64) as u64), v52);
							v55 = and_r(v47, v54);
							v57 = bsl_w(v55, splat64((((-1i64 as i32) as i64)) as u64), v18);
							v58 = orr_r(v17, v55);
							v59 = bic_r(v47, v45);
							v60 = bic_r(v59, v58);
							v61 = any(&v60);
							if v61 {
								v70 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v60, v16), 16);
								v73 = lt64s(splat64((0i64 as i64) as u64), sub64(v70, splat64(a2 as u64)));
								v74 = and_r(v60, v73);
								v75 = bic_r(v60, v73);
								v76 = ld_u64(base_on(&v74, 0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)), ix_on(v74, v16), 16);
								v79 = bsl_w(v75, splat64((0i64 as i64) as u64), bsl_w(v74, sub64(v76, splat64(a2 as u64)), v19));
								{ let i = words1(v16); stj_u64(v60, v79, |j| ((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
								v81 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v60, v16), 16);
								v82 = bsl_w(v60, v81, v57);
								v83 = orr_r(v58, v60);
								(v64, v65, v66) = (v83, v82, v79);
								break 'b11;
							} else {
								(v64, v65, v66) = (v58, v57, v19);
								break 'b11;
							}
						} else {
							(v64, v65, v66) = (v17, v18, v19);
							break 'b11;
						}
					}
					v67 = bic_r(v33, v64);
					v68 = any(&v67);
					if v68 {
						v87 = bsl_r(v67, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18, v19) = (v67, v87, v64, v65, v66);
						continue 'l1;
					} else {
						(v22, v23) = (v64, v65);
						break 'b6;
					}
				} else {
					(v22, v23) = (v17, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v17, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v2, v22);
		return bsl_w(v24, splat64((((-1i64 as i32) as i64)) as u64), v23);
	}
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0b19e2bf5482618(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v111: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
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
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			v111 = (((v68.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v111.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v117 = v65.wrapping_add(8u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, v118);
				v121 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, ((v121 as u32)));
				ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v119, v123);
				v125 = (((v117 as u64)) as *const u32).read_unaligned();
				v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, v125);
				v127 = (((v51 as u64)) as *const u64).read_unaligned();
				v128 = (((v117 as u64)) as *const u32).read_unaligned();
				v129 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v127, v128);
				v131 = (((v129.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v126, v131);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0bc5aeb591c3358(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0d7753ae0c2ee32(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v53: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		iaf6371b1d16cb045(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25088);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (cx.fp as u64).wrapping_add(28416);
		i12b60adc7e8d5bb1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
		v39 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v39 as u64) as *const u8, (v37 as u64) as *mut u8, 104);
		core::ptr::copy((v37 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v43 = (((v32 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v49 = (cx.fp as u64).wrapping_add(25188);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			if ((v50 != 0u32)) {
				v55 = (((v28 as u64)) as *const u64).read_unaligned();
				v56 = (cx.fp as u64).wrapping_add(25148);
				v57 = (((v56 as u64)) as *const u32).read_unaligned();
				v61 = (((v55.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v53 = v61;
				break 'b3;
			} else {
				v53 = 0u32;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia101bfe899893894(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v107: u32;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v17 = i9fa451395d682382(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words1(v17); let l = words1(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
		{ let i = words1(iota(0)); stj_u32(v1, v18, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		{ let i = words1(iota(0)); stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
		{ let i = words1(iota(0)); stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i9fa451395d682382(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			{ let i = words1(iota(0)); stj_u32(v1, v30, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ld_u32(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i9fa451395d682382(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words1(v58); let l = words1(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(iota(0)); stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words1(v56); let l = words1(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				{ let i = words1(iota(0)); stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(iota(0)); stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia158c8fe1b4cab91(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ib50105b7c0541076(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia16408dd4bb3e433(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v9: u32;
	let mut v14: u32;
	let mut v19: u32;
	let mut v24: u32;
	'b3: {
		v0 = k;
		v8 = i1a4a836aee21b083(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
		v9 = i83411f50e0f5bb52(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
		if ((v9 < v8)) {
			v14 = v8;
			break 'b3;
		} else {
			v14 = v9;
			break 'b3;
		}
	}
	'b6: {
		v19 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 < v19)) {
			v24 = v14;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	return v24;
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1afffbeca2b10f2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v33: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v41: R<1>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v100: u32;
	v3 = k;
	v9 = 0u64;
	v14 = and_r(a1, splat(7));
	v15 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v16 = a2.checked_div(8u32).unwrap_or(0);
	(v18, v19) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v20 = i9c7478b35794af6d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v18, v19);
			v22 = cge_r(v14, splat(v19 as u32));
			v23 = and_r(v3, v22);
			v25 = bsl_w(v23, add64(v18, v20), v18);
			v26 = any(&v3);
			if v26 {
				v33 = v19.wrapping_shl(1u32 as u32);
				if v26 {
					if ((v33 < 8u32)) {
						(v18, v19) = (v25, v33);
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
		'b11: {
			v29 = ceq_r(v14, splat(7u32 as u32));
			v30 = and_r(v3, v29);
			v31 = any(&v30);
			if v31 {
				v41 = mul_r(splat(2u32 as u32), v15);
				v44 = add64(splat64(a3 as u64), mul64(cat_w(v41, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v41); stj_u32(v30, (lo::<1, 2>(v25)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = add_r(v41, splat(1u32 as u32));
				v50 = add64(splat64(a3 as u64), mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v47); stj_u32(v30, (lo::<1, 2>(shr64(v25, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v16)) {
				(v59, v60, v61, v62) = (0u32, splat64(v9 as u64), splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v59);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v59 as u32), v15);
					v79 = and_r(v3, v78);
					v80 = bic_r(v3, v78);
					v82 = bsl_w(v80, splat64(0u64 as u64), bsl_w(v79, splat64(v76 as u64), v60));
					v83 = add64(v61, v82);
					v84 = v62.wrapping_add(v76);
					if v26 {
						v100 = v59.wrapping_add(1u32);
						if v26 {
							if ((v100 < v16)) {
								(v59, v60, v61, v62) = (v100, v82, v83, v84);
								continue 'l14;
							} else {
								(v86, v87) = (v83, v84);
								break 'b15;
							}
						} else {
							(v86, v87) = (v83, v84);
							break 'b15;
						}
					} else {
						(v86, v87) = (v83, v84);
						break 'b15;
					}
				}
			} else {
				(v86, v87) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v89 = fla((cx.fp as u64).wrapping_add(2560), 16);
		{ let i = words1(iota(0)); stj_u64(v3, sub64(add64(v86, v25), a0), |j| (((cx.fp as u64).wrapping_add(2560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v93 = fla((cx.fp as u64).wrapping_add(2568), 16);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(v87 as u64), |j| (((cx.fp as u64).wrapping_add(2568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v95 = fla((cx.fp as u64).wrapping_add(3072), 16);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2560), &v3, 16);
		return ;
	}
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1fd564afa0a4b79(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = ib4c7bb1b491ed583(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1ff3547344731dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v63: bool;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	let mut v74: u32;
	let mut v94: u32;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51, v52) = (v3, v47, v10, v8);
	'l1: loop {
		'b4: {
			v54 = v43.wrapping_add(8u32.wrapping_mul(v50));
			v57 = (((base_on(&v49, (v18.wrapping_add(((v54 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v57 == 0u32)) {
				v60 = if any(&v49) { 4294967295u32 } else { v51 };
				v61 = orr_r(v52, v49);
				(v65, v66) = (v61, v60);
				break 'b4;
			} else {
				v63 = any(&v49);
				if v63 {
					v70 = v57.wrapping_sub(1u32);
					v74 = (((v18.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v74 == v45)) {
						if ((v70 >= v24)) {
							if ((v70 < v29)) {
								v85 = iffeba9cd9f64043f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v49, a0, v70.wrapping_sub(v24), a1);
								if v85 {
									v88 = if any(&v49) { v70 } else { v51 };
									v89 = orr_r(v52, v49);
									(v65, v66) = (v89, v88);
									break 'b4;
								} else {
									(v65, v66) = (v52, v51);
									break 'b4;
								}
							} else {
								(v65, v66) = (v52, v51);
								break 'b4;
							}
						} else {
							(v65, v66) = (v52, v51);
							break 'b4;
						}
					} else {
						(v65, v66) = (v52, v51);
						break 'b4;
					}
				} else {
					(v65, v66) = (v52, v51);
					break 'b4;
				}
			}
		}
		v67 = bic_r(v49, v65);
		v68 = any(&v67);
		if v68 {
			v94 = if any(&v67) { ((v50.wrapping_add(1u32) & v33)) } else { v50 };
			if v68 {
				(v49, v50, v51, v52) = (v67, v94, v66, v65);
				continue 'l1;
			} else {
				return v66;
			}
		} else {
			return v66;
		}
	}
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia22b08a83aad3c74(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(768), 4);
	v12 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v12, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((cx.fp as u64).wrapping_add(1024), 4);
				v25 = ie091d2e89065df31(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, v10, v24);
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

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia26b99064a011e78(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i31b3c02f3dbd040d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2c9757aed7becba(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v20: i64;
	let mut v23: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v76: bool;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v78: R<1>;
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v209: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v215: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v242: R<1>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		if ((0u32 < a1)) {
			v23 = 0u32;
			'l3: loop {
				'b8: {
					v24 = fla((cx.fp as u64).wrapping_add(18944), 8);
					v25 = (v23 as u64);
					v27 = add64(a0, splat64(v25.wrapping_mul(80u64) as u64));
					v28 = fla((cx.fp as u64).wrapping_add(19200), 8);
					v29 = (l64(v27)[first(&v3) & 7] as u64);
					v31 = eq64(v27, splat64(v29 as u64));
					v32 = bic_r(v3, v31);
					v33 = any(&v32);
					if v33 {
						i045cefd6e842501d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v27, a2);
						v38 = fla((cx.fp as u64).wrapping_add(23552), 8);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
						break 'b8;
					} else {
						i87011efdd77fc1cf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v29, a2);
						v42 = fla((cx.fp as u64).wrapping_add(23552), 8);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
				v46 = fla((cx.fp as u64).wrapping_add(1536), 260);
				v47 = v25.wrapping_mul(4u64);
				v48 = add64(v46, splat64(v47 as u64));
				v49 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v49, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v51 = fla((cx.fp as u64).wrapping_add(9984), 260);
				v52 = add64(v51, splat64(v47 as u64));
				v53 = fla((cx.fp as u64).wrapping_add(18948), 8);
				v54 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v54, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v56 = any(&v3);
				if v56 {
					v58 = v23.wrapping_add(1u32);
					if v56 {
						if ((v58 < a1)) {
							v23 = v58;
							continue 'l3;
						} else {
							(v66, v67, v68, v69, v70, v71) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v66, v67, v68, v69, v70, v71) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v66, v67, v68, v69, v70, v71) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v66, v67, v68, v69, v70, v71) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		(v73, v74, v75) = (v66, splat(0u32 as u32), splat(4294967295u32 as u32));
		'l7: loop {
			'b15: {
				v76 = any(&v73);
				if v76 {
					v89 = clt_r(v74, splat(a1 as u32));
					v90 = and_r(v73, v89);
					v91 = any(&v90);
					if v91 {
						'b26: {
							v94 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v95 = cat_w(v74, R([vdupq_n_u32(0); 1]));
							v96 = mul64(v95, splat64(4u64 as u64));
							v97 = add64(v94, v96);
							v98 = lda_u32(v97, v90);
							v99 = fla((cx.fp as u64).wrapping_add(9984), 260);
							v101 = lda_u32(add64(v99, v96), v90);
							v102 = clt_r(v98, v101);
							v103 = v102;
							v104 = and_r(v90, v103);
							v105 = any(&v104);
							if v105 {
								'b30: {
									v108 = ceq_r(v75, splat(4294967295u32 as u32));
									v109 = v108;
									v110 = bic_r(v104, v109);
									v111 = any(&v110);
									if v111 {
										v122 = add64(a0, mul64(v95, splat64(80u64 as u64)));
										v123 = lda_u32(v97, v110);
										v124 = cat_w(v75, R([vdupq_n_u32(0); 1]));
										v126 = add64(a0, mul64(v124, splat64(80u64 as u64)));
										v129 = lda_u32(add64(v94, mul64(v124, splat64(4u64 as u64))), v110);
										v130 = ia6f3eb94fe73c335(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v110, v122, v123, v126, v129);
										v131 = bsl_r(v110, v130, v108);
										v134 = v131;
										break 'b30;
									} else {
										v134 = v108;
										break 'b30;
									}
								}
								v135 = bsl_r(v104, v134, v102);
								v114 = v135;
								break 'b26;
							} else {
								v114 = v102;
								break 'b26;
							}
						}
						v115 = v114;
						v116 = and_r(v90, v115);
						v117 = bsl_r(v116, v74, v75);
						v118 = bic_r(v90, v67);
						v119 = any(&v118);
						if v119 {
							v138 = bsl_r(v118, add_r(v74, splat(1u32 as u32)), v74);
							(v73, v74, v75) = (v118, v138, v117);
							continue 'l7;
						} else {
							v78 = v117;
							break 'b15;
						}
					} else {
						v78 = v75;
						break 'b15;
					}
				} else {
					v78 = v75;
					break 'b15;
				}
			}
			'b29: {
				v79 = bic_r(v66, v67);
				v81 = ceq_r(v78, splat(4294967295u32 as u32));
				v82 = and_r(v79, v81);
				v83 = bsl_r(v82, v68, v69);
				v84 = orr_r(v67, v82);
				v85 = bic_r(v79, v84);
				v86 = any(&v85);
				if v86 {
					'b35: {
						v141 = fla((cx.fp as u64).wrapping_add(1536), 260);
						v142 = cat_w(v78, R([vdupq_n_u32(0); 1]));
						v144 = add64(v141, mul64(v142, splat64(4u64 as u64)));
						v145 = lda_u32(v144, v85);
						sta_u32(v144, v85, add_r(v145, splat(1u32 as u32)));
						v149 = add64(a0, mul64(v142, splat64(80u64 as u64)));
						v151 = cne_r(lda_u8(add64(v149, splat64(64u64 as u64)), v85), R([vdupq_n_u32(0); 1]));
						v152 = v151;
						v153 = and_r(v85, v152);
						v154 = any(&v153);
						if v154 {
							'b38: {
								v163 = fla((cx.fp as u64).wrapping_add(19968), 80);
								cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), l64(v149), &v153, 80);
								v165 = fla((cx.fp as u64).wrapping_add(20028), 80);
								v166 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v168 = ceq_r(v166, splat(4294967295u32 as u32));
								v169 = and_r(v153, v168);
								v170 = bic_r(v153, v168);
								v171 = bsl_w(v169, splat64((0i64 as i64) as u64), v70);
								v172 = any(&v170);
								if v172 {
									v184 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
									v185 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v170, v163, v145, v184);
									v186 = bsl_w(v170, v185, v171);
									v189 = v186;
									break 'b38;
								} else {
									v189 = v171;
									break 'b38;
								}
							}
							v190 = bsl_w(v153, v189, v71);
							v192 = bsl_r(v153, ne64(v190, a2), v151);
							(v175, v176, v177) = (v192, v189, v190);
							break 'b35;
						} else {
							(v175, v176, v177) = (v151, v70, v71);
							break 'b35;
						}
					}
					v178 = v175;
					v179 = and_r(v85, v178);
					v180 = bic_r(v85, v179);
					v181 = bic_r(v180, v84);
					v182 = any(&v181);
					if v182 {
						v194 = if5c02419ae07016d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v181, a0, v78, a2, v145);
						v195 = v194;
						v196 = and_r(v181, v195);
						v197 = orr_r(v179, v196);
						v198 = bic_r(v181, v197);
						v199 = bic_r(v198, v84);
						v200 = any(&v199);
						if v200 {
							'b46: {
								if ((a3 != 0u64)) {
									(v211, v212) = (v199, splat(0u32 as u32));
									'l45: loop {
										'b51: {
											v213 = any(&v211);
											if v213 {
												v227 = lda_u32(add64(v149, splat64(56u64 as u64)), v211);
												v229 = clt_r(v212, v227);
												v230 = and_r(v211, v229);
												v231 = any(&v230);
												if v231 {
													v234 = add_r(a4, v68);
													v235 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v149, v145, v212);
													id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, a3, v234, v212, v235);
													v237 = bic_r(v230, v84);
													v238 = any(&v237);
													if v238 {
														v242 = bsl_r(v237, add_r(v212, splat(1u32 as u32)), v212);
														(v211, v212) = (v237, v242);
														continue 'l45;
													} else {
														break 'b51;
													}
												} else {
													break 'b51;
												}
											} else {
												break 'b51;
											}
										}
										v215 = add_r(a4, v68);
										v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v218 = mul_r(splat(4u32 as u32), v215);
										{ let i = words1(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ieff4462bb3b0401f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, a3, v215, a5);
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v209 = bsl_r(v199, add_r(v68, splat(1u32 as u32)), v68);
							(v157, v158, v159) = (v209, v176, v177);
							break 'b29;
						} else {
							(v157, v158, v159) = (v68, v176, v177);
							break 'b29;
						}
					} else {
						(v157, v158, v159) = (v68, v176, v177);
						break 'b29;
					}
				} else {
					(v157, v158, v159) = (v68, v70, v71);
					break 'b29;
				}
			}
			v160 = bic_r(v66, v84);
			v161 = any(&v160);
			if v161 {
				(v66, v67, v68, v69, v70, v71) = (v160, v84, v157, v83, v158, v159);
				continue 'l4;
			} else {
				return v83;
			}
		}
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia345ab205ffa4051(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v7 = 0i64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(176u64 as u64));
				v17 = lda_u64(v16, v1);
				v20 = lda_u32(add64(v17, cat_w(a1, R([vdupq_n_u32(0); 1]))), v1);
				v22 = ceq_r(v20, splat(2u32 as u32));
				v23 = and_r(v1, v22);
				v24 = bic_r(v1, v22);
				v25 = any(&v23);
				if v25 {
					v31 = lda_u64(v16, v23);
					v35 = lda_u32(add64(v31, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v23);
					v36 = i194fae97c8661042(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = any(&v24);
			if v40 {
				v42 = lda_u64(v16, v24);
				v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v56 = bsl_w(v24, orr_r(v47, shl64(cat_w(v51, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v39);
				v29 = v56;
				break 'b5;
			} else {
				v29 = v39;
				break 'b5;
			}
		} else {
			v27 = ibb9384356ec88f82(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `consolidate_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia351d23a185a89de(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v118: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: u32;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: R<2>;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: bool;
	let mut v187: bool;
	let mut v184: u32;
	let mut v185: bool;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v197: u32;
	let mut v198: bool;
	let mut v205: bool;
	let mut v202: u32;
	let mut v203: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(93184);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, v58);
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
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			'b16: {
				v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
				v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
				ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v66, v69, true);
				v124 = fla((cx.fp as u64).wrapping_add(95744), 208);
				cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(95744), &v7, 208);
				cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
				v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
				v128 = v66.wrapping_add(4u64);
				v129 = (((v128 as u64)) as *const u32).read_unaligned();
				v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v129);
				v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
				v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
				v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
				i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v130, v132);
				v135 = fla((cx.fp as u64).wrapping_add(79360), 64);
				cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(79360), &v7, 64);
				cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
				v138 = (((v128 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v138);
				i30c3c5eca716d334(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v127, a30, a31, a27);
				v141 = cne_r(a30, splat(0u32 as u32));
				v142 = v141;
				v143 = bic_r(v7, v142);
				v144 = any(&v143);
				if v144 {
					v146 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v143, 64);
					v148 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v149 = (((cx.fp as u64).wrapping_add(76288).wrapping_add(first(&v143) as u64 * 64)) as *const u64).read_unaligned();
					v151 = (((v149.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = bsl_r(v143, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), v141);
					v156 = v153;
					break 'b16;
				} else {
					v156 = v141;
					break 'b16;
				}
			}
			v157 = v156;
			v158 = and_r(v7, v157);
			v159 = bic_r(v7, v158);
			v160 = any(&v159);
			if v160 {
				'b21: {
					v162 = fla((cx.fp as u64).wrapping_add(38656), 104);
					v164 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v52, v164);
					v166 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v159, 64);
					v168 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v168, splat64(4u64 as u64)), v159);
					v171 = fla((cx.fp as u64).wrapping_add(41984), 104);
					i36ff9686e0356cbd(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v165, v121, v170);
					v173 = fla((cx.fp as u64).wrapping_add(101888), 104);
					cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(101888), &v159, 104);
					cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v159, 104);
					i2bb5572e1955b187(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, v127, v139, v162, 3u32, v77);
					v177 = v77.wrapping_add(360u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					v179 = (v178 != 0u32);
					if v179 {
						v187 = v179;
						break 'b21;
					} else {
						v184 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v185 = (v184 != 0u32);
						v187 = v185;
						break 'b21;
					}
				}
				'b24: {
					if ((!v187)) {
						v190 = fla((cx.fp as u64).wrapping_add(45312), 472);
						i4e93bdc5f78b8e84(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, v139);
						v192 = fla((cx.fp as u64).wrapping_add(113152), 472);
						cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(113152), &v159, 472);
						i3df28dbc0bfe001b(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v139, v190, v77);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v197 = (((v177 as u64)) as *const u32).read_unaligned();
					v198 = (v197 != 0u32);
					if v198 {
						v205 = v198;
						break 'b27;
					} else {
						v202 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v203 = (v202 != 0u32);
						v205 = v203;
						break 'b27;
					}
				}
				if ((!v205)) {
					v208 = fla((cx.fp as u64).wrapping_add(60416), 472);
					i4e93bdc5f78b8e84(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, v139);
					v210 = fla((cx.fp as u64).wrapping_add(113152), 472);
					cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(113152), &v159, 472);
					i4b70332c6c15e36f(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, v139, v208, v77);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia35fcb730f5d5ab6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v26: u64;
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
	let mut v40: bool;
	let mut v42: u32;
	let mut v48: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v122: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v127: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v158: R<2>;
	let mut v210: R<1>;
	'b5: {
		v5 = k;
		v14 = 0u32;
		v16 = 0u64;
		v26 = (l64(a0)[first(&v5) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v5, v28);
		v30 = (l64(a1)[first(&v5) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v5, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a2)[first(&v5) & 7] as u64);
		v37 = eq64(a2, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v42 = 4u32.wrapping_mul(a3);
				v48 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v42).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v54 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v42).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v56 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
				v57 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v54, v56, 4u32);
				v58 = lo::<1, 2>(v57);
				v60 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v54, add_r(v56, splat(4u32 as u32)), 4u32);
				v61 = lo::<1, 2>(v60);
				v66 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v69 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v66, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v56);
				v71 = clt_r(splat(4u32 as u32), v69);
				v72 = bic_r(v5, v71);
				v73 = bsl_r(v72, v69, splat(4u32 as u32));
				v75 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v77 = ceq_r(v75, splat(0u32 as u32));
				v78 = bic_r(v5, v77);
				v79 = any(&v78);
				if v79 {
					v87 = add_r(v58, mul_r(splat(2u32 as u32), sub_r(v75, splat(1u32 as u32))));
					v89 = clt_r(v87, v61);
					v90 = bic_r(v78, v89);
					v92 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v78, a0, v48, bsl_r(v90, v61, v87), 2u32);
					v94 = bsl_r(v78, (lo::<1, 2>(v92)), splat(0u32 as u32));
					v97 = v94;
					break 'b6;
				} else {
					v97 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v99 = add_r(v58, mul_r(splat(2u32 as u32), v75));
			v101 = clt_r(v99, v61);
			v102 = bic_r(v5, v101);
			v104 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v48, bsl_r(v102, v61, v99), 2u32);
			v105 = lo::<1, 2>(v104);
			v107 = add_r(v58, mul_r(splat(2u32 as u32), v73));
			v110 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v112, v113, v114, v115, v116, v117, v118, v119) = (v5, v97, splat(v14 as u32), splat(v14 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(v14 as u32), v97);
			'l7: loop {
				'b12: {
					v120 = any(&v112);
					if v120 {
						v161 = clt_r(v113, v105);
						v162 = and_r(v112, v161);
						v163 = any(&v162);
						if v163 {
							v166 = add_r(v107, v113);
							v168 = clt_r(v166, v61);
							v169 = and_r(v162, v168);
							v170 = bic_r(v162, v168);
							v172 = bsl_r(v170, v61, bsl_r(v169, v166, v114));
							v173 = bsl_r(v162, v172, v115);
							v174 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v162, a0, v48, v173, 8u32);
							v175 = bsl_w(v162, v174, v116);
							v176 = orr_r(v175, splat64(9259542123273814144u64 as u64));
							v179 = sub64(v176, and_r(v110, splat64(((!9259542123273814144u64)) as u64)));
							v181 = and_r(mvn_r(v175), v110);
							v183 = mvn_r(eor_r(v175, v110));
							v187 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v181, and_r(v183, mvn_r(v179))));
							v188 = sub_r(v105, v113);
							v190 = cge_r(v188, splat(8u32 as u32));
							v191 = and_r(v162, v190);
							v192 = bic_r(v162, v190);
							v193 = bsl_w(v191, v187, v117);
							v199 = bsl_w(v192, and_r(v187, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v188), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v193);
							v201 = v199;
							v202 = { let w0 = l64(v201); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v204 = bsl_r(v162, (lo::<1, 2>(v202)), v118);
							v206 = bsl_r(v162, add_r(v119, v204), v119);
							if v163 {
								v210 = bsl_r(v162, add_r(v113, splat(8u32 as u32)), v113);
								(v112, v113, v114, v115, v116, v117, v118, v119) = (v162, v210, v172, v173, v175, v199, v204, v206);
								continue 'l7;
							} else {
								v122 = v206;
								break 'b12;
							}
						} else {
							v122 = v119;
							break 'b12;
						}
					} else {
						v122 = v119;
						break 'b12;
					}
				}
				v127 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v129 = (v42.wrapping_add(16u32) & 31u32);
				v131 = and_r(R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32(-(((v129 as u32) % 32) as i32))))), splat(15u32 as u32));
				v134 = add_r(v58, mul_r(splat(2u32 as u32), sub_r(v73, splat(1u32 as u32))));
				v136 = clt_r(v134, v61);
				v137 = bic_r(v5, v136);
				v139 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v48, bsl_r(v137, v61, v134), 2u32);
				v141 = add_r(v107, (lo::<1, 2>(v139)));
				v143 = add_r(v141, mul_r(v122, v131));
				v145 = clt_r(v143, v61);
				v146 = bic_r(v5, v145);
				v148 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v48, bsl_r(v146, v61, v143), 8u32);
				v150 = cge_r(v131, splat(8u32 as u32));
				v151 = bic_r(v5, v150);
				v152 = (!0u64);
				v158 = and_r(v148, bsl_w(v151, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v131, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v152 as u64)));
				v83 = v158;
				break 'b5;
			}
		} else {
			v81 = i8c53f1e06bd3fd7c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v26, v30, v35, a3, a4);
			v83 = v81;
			break 'b5;
		}
	}
	return v83;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia369451d5d9757a1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v161: R<1>;
	let mut v203: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v163: u32;
	let mut v168: u64;
	let mut v169: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v164: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v182: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v111: bool;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v232: R<2>;
	let mut v236: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v238: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v113: R<2>;
	let mut v247: bool;
	let mut v325: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u64;
	let mut v118: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v240: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v146: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v402: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v279: bool;
	let mut v274: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v404: u32;
	let mut v409: R<1>;
	let mut v411: u64;
	let mut v412: R<1>;
	let mut v357: bool;
	let mut v352: R<1>;
	let mut v396: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v281: R<2>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v359: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: u64;
	let mut v286: R<1>;
	let mut v425: u32;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: u64;
	let mut v364: R<1>;
	let mut v314: R<1>;
	let mut v392: R<1>;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									ib75b6fbf6b5b5143(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, a1, a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72, v73) = (v40, v67, splat(0u32 as u32), splat64(v17 as u64));
									'l18: loop {
										'b31: {
											v74 = any(&v70);
											if v74 {
												v82 = cne_r(v71, splat(4294967295u32 as u32));
												v83 = and_r(v70, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = if4249544f7f38c8f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v83, a0, a1, v71, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v108, v109, v110) = (v89, splat(0u32 as u32), v73);
																	'l52: loop {
																		'b68: {
																			v111 = any(&v108);
																			if v111 {
																				v127 = clt_r(v109, splat(a4 as u32));
																				v128 = and_r(v108, v127);
																				v129 = any(&v128);
																				if v129 {
																					v132 = add_r(a7, v72);
																					v133 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, a1, v71);
																					v134 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, v133);
																					v136 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v128, 80);
																					v138 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, v134, v71, v109);
																					v139 = bsl_w(v128, v138, v110);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v128, a6, v132, v109, v139);
																					v141 = bic_r(v128, v29);
																					v142 = any(&v141);
																					if v142 {
																						v146 = bsl_r(v141, add_r(v109, splat(1u32 as u32)), v109);
																						(v108, v109, v110) = (v141, v146, v139);
																						continue 'l52;
																					} else {
																						v113 = v139;
																						break 'b68;
																					}
																				} else {
																					v113 = v110;
																					break 'b68;
																				}
																			} else {
																				v113 = v110;
																				break 'b68;
																			}
																		}
																		v114 = bic_r(v89, v29);
																		v115 = add_r(a7, v72);
																		v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v118 = mul_r(splat(4u32 as u32), v115);
																		{ let i = words1(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		ieff4462bb3b0401f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v114, a6, v115, (-1i64 as i32));
																		(v103, v104) = (v114, v113);
																		break 'b53;
																	}
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b53;
																}
															}
															v106 = bsl_r(v103, add_r(v72, splat(1u32 as u32)), v72);
															(v96, v97) = (v106, v104);
															break 'b45;
														} else {
															(v96, v97) = (v72, v73);
															break 'b45;
														}
													}
													v98 = bic_r(v83, v29);
													v99 = any(&v98);
													if v99 {
														v149 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v98, v61);
														v150 = bsl_r(v98, v149, v71);
														(v70, v71, v72, v73) = (v98, v150, v96, v97);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v72;
													break 'b31;
												}
											} else {
												v76 = v72;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v163 = 0u32;
										'l39: loop {
											v164 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a2, a3, v163);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a6, a7, v163, v164);
											if v52 {
												v182 = v163.wrapping_add(1u32);
												if v52 {
													if ((v182 < a4)) {
														v163 = v182;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v168 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v169 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v169); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							ieff4462bb3b0401f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v161 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v161;
					break 'b5;
				} else {
					if v52 {
						v190 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v191 = fla((cx.fp as u64).wrapping_add(18688), 352);
						ib75b6fbf6b5b5143(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, a1, a2, a3, a5);
						v193 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v196 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v190);
						(v199, v200, v201, v202) = (v51, v196, v50, v49);
						'l28: loop {
							'b42: {
								v203 = any(&v199);
								if v203 {
									v211 = cne_r(v200, splat(4294967295u32 as u32));
									v212 = and_r(v199, v211);
									v213 = any(&v212);
									if v213 {
										v216 = if4249544f7f38c8f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v212, a0, a1, v200, a2, a3, a4);
										v217 = v216;
										v218 = and_r(v212, v217);
										v219 = bsl_r(v218, splat(0u32 as u32), v201);
										v220 = orr_r(v202, v218);
										v221 = bic_r(v212, v220);
										v222 = any(&v221);
										if v222 {
											v225 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v221, v190);
											v226 = bsl_r(v221, v225, v200);
											(v199, v200, v201, v202) = (v221, v226, v219, v220);
											continue 'l28;
										} else {
											(v205, v206) = (v220, v219);
											break 'b42;
										}
									} else {
										(v205, v206) = (v202, v201);
										break 'b42;
									}
								} else {
									(v205, v206) = (v202, v201);
									break 'b42;
								}
							}
							v207 = bic_r(v51, v205);
							v208 = any(&v207);
							if v208 {
								'b77: {
									if ((a5 > 0u32)) {
										v232 = fla((cx.fp as u64).wrapping_add(30208), 352);
										ib75b6fbf6b5b5143(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v207, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v207, 352);
										v236 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, v190);
										(v243, v244, v245, v246) = (v207, v236, splat(0u32 as u32), splat64(v17 as u64));
										'l64: loop {
											v247 = any(&v243);
											if v247 {
												v250 = cne_r(v244, splat(4294967295u32 as u32));
												v251 = and_r(v243, v250);
												v252 = any(&v251);
												if v252 {
													'b88: {
														v255 = if4249544f7f38c8f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v251, a0, a1, v244, a2, a3, a5);
														v256 = v255;
														v257 = and_r(v251, v256);
														v258 = any(&v257);
														if v258 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v276, v277, v278) = (v257, splat(0u32 as u32), v246);
																	'l95: loop {
																		'b113: {
																			v279 = any(&v276);
																			if v279 {
																				v295 = clt_r(v277, splat(a4 as u32));
																				v296 = and_r(v276, v295);
																				v297 = any(&v296);
																				if v297 {
																					v300 = add_r(a7, v245);
																					v301 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, a1, v244);
																					v302 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, v301);
																					v304 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v296, 80);
																					v306 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, v302, v244, v277);
																					v307 = bsl_w(v296, v306, v278);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v296, a6, v300, v277, v307);
																					v309 = bic_r(v296, v205);
																					v310 = any(&v309);
																					if v310 {
																						v314 = bsl_r(v309, add_r(v277, splat(1u32 as u32)), v277);
																						(v276, v277, v278) = (v309, v314, v307);
																						continue 'l95;
																					} else {
																						v281 = v307;
																						break 'b113;
																					}
																				} else {
																					v281 = v278;
																					break 'b113;
																				}
																			} else {
																				v281 = v278;
																				break 'b113;
																			}
																		}
																		v282 = bic_r(v257, v205);
																		v283 = add_r(a7, v245);
																		v285 = (((base_on(&v282, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v286 = mul_r(splat(4u32 as u32), v283);
																		{ let i = words1(v286); stj_u32(v282, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v285 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		ieff4462bb3b0401f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v282, a6, v283, (-1i64 as i32));
																		(v271, v272) = (v282, v281);
																		break 'b96;
																	}
																} else {
																	(v271, v272) = (v257, v246);
																	break 'b96;
																}
															}
															v274 = bsl_r(v271, add_r(v245, splat(1u32 as u32)), v245);
															(v264, v265) = (v274, v272);
															break 'b88;
														} else {
															(v264, v265) = (v245, v246);
															break 'b88;
														}
													}
													v266 = bic_r(v251, v205);
													v267 = any(&v266);
													if v267 {
														v317 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v266, v190);
														v318 = bsl_r(v266, v317, v244);
														(v243, v244, v245, v246) = (v266, v318, v264, v265);
														continue 'l64;
													} else {
														v240 = v264;
														break 'b77;
													}
												} else {
													v240 = v245;
													break 'b77;
												}
											} else {
												v240 = v245;
												break 'b77;
											}
										}
									} else {
										v238 = i1248549565a8f12d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1);
										(v321, v322, v323, v324) = (v207, splat(0u32 as u32), splat(0u32 as u32), splat64(v17 as u64));
										'l65: loop {
											v325 = any(&v321);
											if v325 {
												v328 = clt_r(v322, v238);
												v329 = and_r(v321, v328);
												v330 = any(&v329);
												if v330 {
													'b94: {
														v333 = i28c92255c5c155d2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v329, a0, a1, v322);
														v334 = v333;
														v335 = and_r(v329, v334);
														v336 = any(&v335);
														if v336 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v354, v355, v356) = (v335, splat(0u32 as u32), v324);
																	'l102: loop {
																		'b118: {
																			v357 = any(&v354);
																			if v357 {
																				v373 = clt_r(v355, splat(a4 as u32));
																				v374 = and_r(v354, v373);
																				v375 = any(&v374);
																				if v375 {
																					v378 = add_r(a7, v323);
																					v379 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, a1, v322);
																					v380 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, v379);
																					v382 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v374, 80);
																					v384 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, v380, v322, v355);
																					v385 = bsl_w(v374, v384, v356);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v374, a6, v378, v355, v385);
																					v387 = bic_r(v374, v205);
																					v388 = any(&v387);
																					if v388 {
																						v392 = bsl_r(v387, add_r(v355, splat(1u32 as u32)), v355);
																						(v354, v355, v356) = (v387, v392, v385);
																						continue 'l102;
																					} else {
																						v359 = v385;
																						break 'b118;
																					}
																				} else {
																					v359 = v356;
																					break 'b118;
																				}
																			} else {
																				v359 = v356;
																				break 'b118;
																			}
																		}
																		v360 = bic_r(v335, v205);
																		v361 = add_r(a7, v323);
																		v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v364 = mul_r(splat(4u32 as u32), v361);
																		{ let i = words1(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		ieff4462bb3b0401f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a6, v361, (-1i64 as i32));
																		(v349, v350) = (v360, v359);
																		break 'b103;
																	}
																} else {
																	(v349, v350) = (v335, v324);
																	break 'b103;
																}
															}
															v352 = bsl_r(v349, add_r(v323, splat(1u32 as u32)), v323);
															(v342, v343) = (v352, v350);
															break 'b94;
														} else {
															(v342, v343) = (v323, v324);
															break 'b94;
														}
													}
													v344 = bic_r(v329, v205);
													v345 = any(&v344);
													if v345 {
														v396 = bsl_r(v344, add_r(v322, splat(1u32 as u32)), v322);
														(v321, v322, v323, v324) = (v344, v396, v342, v343);
														continue 'l65;
													} else {
														v240 = v342;
														break 'b77;
													}
												} else {
													v240 = v323;
													break 'b77;
												}
											} else {
												v240 = v323;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v208 {
												if ((0u32 < a4)) {
													v404 = 0u32;
													'l108: loop {
														v405 = add_r(a7, v240);
														v406 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v404);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, v405, v404, v406);
														if v208 {
															v425 = v404.wrapping_add(1u32);
															if v208 {
																if ((v425 < a4)) {
																	v404 = v425;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v409 = add_r(a7, v240);
										v411 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v412 = mul_r(splat(4u32 as u32), v409);
										{ let i = words1(v412); stj_u32(v207, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v411 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ieff4462bb3b0401f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a6, v409, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v402 = bsl_r(v207, add_r(v240, splat(1u32 as u32)), v206);
								v44 = v402;
								break 'b5;
							} else {
								v44 = v206;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3a61c4f80751619(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3eed1139d8b270a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i7753f51b79ab3c9f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia40cae34cc72bd52(cx: Cx) {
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
	ib1ed19b84d5988d5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia437b83025094809(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v78: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v104: R<1>;
	'b5: {
		v3 = k;
		v12 = 0i64;
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v23 = id2cf5274b27ddaf8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
			v25 = ceq_r(v23, splat(4294967295u32 as u32));
			v26 = and_r(v3, v25);
			v27 = bic_r(v3, v26);
			v28 = any(&v27);
			if v28 {
				v34 = add64(a0, splat64(16u64 as u64));
				v35 = lda_u64(v34, v27);
				v37 = lda_u32(add64(v35, splat64(8u64 as u64)), v27);
				v38 = add64(a0, splat64(8u64 as u64));
				v39 = lda_u64(v38, v27);
				v40 = i2deb632c56b8357c(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v39, 0u32, v23, splat(5u32 as u32), 0u64);
				v43 = add_r(v37, (lo::<1, 2>(v40)));
				v44 = lda_u64(v38, v27);
				v45 = i2deb632c56b8357c(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v44, 0u32, v23, splat(3u32 as u32), 0u64);
				v48 = add_r(v43, (lo::<1, 2>(v45)));
				(v51, v52, v53, v54) = (v27, v43, v48, splat64(v12 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v51);
						if v55 {
							v63 = clt_r(v52, v53);
							v64 = and_r(v51, v63);
							v65 = any(&v64);
							if v65 {
								'b16: {
									v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v52, v53).0[r], vdupq_n_s32(-1))));
									v71 = lda_u64(add64(a0, splat64(72u64 as u64)), v64);
									v73 = ne64(v71, splat64(0u64 as u64));
									v74 = and_r(v64, v73);
									v75 = any(&v74);
									if v75 {
										{ let a = l64(v71); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v74); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b16;
									} else {
										break 'b16;
									}
								}
								v81 = lda_u64(v34, v64);
								v82 = i2deb632c56b8357c(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v64, v81, 0u32, v69, splat(1u32 as u32), 0u64);
								v84 = bsl_w(v64, v82, v54);
								v87 = clt_r((lo::<1, 2>(v84)), a2);
								v88 = and_r(v64, v87);
								v89 = bic_r(v64, v87);
								v91 = bsl_r(v88, add_r(v69, splat(1u32 as u32)), v52);
								v92 = bsl_r(v89, v69, v53);
								v93 = bic_r(v64, v26);
								(v51, v52, v53, v54) = (v93, v91, v92, v84);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b17: {
						v57 = clt_r(v52, v48);
						v58 = v57;
						v59 = and_r(v27, v58);
						v60 = any(&v59);
						if v60 {
							v95 = lda_u64(v34, v59);
							v96 = i2deb632c56b8357c(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v59, v95, 0u32, v52, splat(1u32 as u32), 0u64);
							v100 = bsl_r(v59, ceq_r((lo::<1, 2>(v96)), a2), v57);
							v103 = v100;
							break 'b17;
						} else {
							v103 = v57;
							break 'b17;
						}
					}
					v104 = bsl_r(v27, v103, splat(if false { u32::MAX } else { 0 }));
					v32 = v104;
					break 'b5;
				}
			} else {
				v32 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = i67a271306413befc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia439735bb5771fce(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v22: u32;
	v2 = k;
	v8 = a1.wrapping_add(24u32);
	v11 = (((a0.wrapping_add(((v8 as u64))) as u64)) as *const u32).read_unaligned();
	v13 = (((v11 as i32)) as u32);
	v15 = (v8 & ((18446744073709551608u64 as u32)));
	v17 = v15.wrapping_add(v13.wrapping_mul(8u32));
	v22 = (((a0.wrapping_add(((v17.wrapping_add(a2.wrapping_mul(776u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v22;
}

