//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa38e423f4204dc6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = cle_r(a1, splat(1u32 as u32));
			v26 = and_r(v2, v25);
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				'b10: {
					v35 = ceq_r(a1, splat(2u32 as u32));
					v36 = and_r(v27, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = i2140d444a501ecd2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v36, a0, a2);
							v44 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v40, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
							v45 = v44;
							v46 = and_r(v36, v45);
							v47 = any(&v46);
							if v47 {
								v55 = if056f50d1ba05402(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v46, a0, a2);
								v57 = bsl_r(v46, cne_r(v55, splat(4294967295u32 as u32)), v44);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v44;
								break 'b11;
							}
						}
						v61 = bsl_r(v36, v60, splat(if true { u32::MAX } else { 0 }));
						v62 = orr_r(v26, v36);
						(v50, v51) = (v62, v61);
						break 'b10;
					} else {
						(v50, v51) = (v26, splat(if true { u32::MAX } else { 0 }));
						break 'b10;
					}
				}
				v52 = bic_r(v27, v50);
				v53 = any(&v52);
				if v53 {
					'b18: {
						v65 = ceq_r(a1, splat(3u32 as u32));
						v66 = and_r(v52, v65);
						v67 = any(&v66);
						if v67 {
							'b19: {
								v70 = i5eefe1268527d1d8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a2);
								v71 = v70;
								v72 = and_r(v66, v71);
								v73 = any(&v72);
								if v73 {
									v81 = if056f50d1ba05402(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v72, a0, a2);
									v83 = bsl_r(v72, cne_r(v81, splat(4294967295u32 as u32)), v70);
									v86 = v83;
									break 'b19;
								} else {
									v86 = v70;
									break 'b19;
								}
							}
							v87 = bsl_r(v66, v86, v51);
							v88 = orr_r(v50, v66);
							(v76, v77) = (v88, v87);
							break 'b18;
						} else {
							(v76, v77) = (v50, v51);
							break 'b18;
						}
					}
					v78 = bic_r(v52, v76);
					v79 = any(&v78);
					if v79 {
						'b24: {
							v91 = ceq_r(a1, splat(4u32 as u32));
							v92 = and_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = lda_u64(add64(a0, splat64(16u64 as u64)), v92);
								v102 = lda_u32(add64(v97, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v92);
								v104 = bsl_r(v92, cne_r(v102, splat(0u32 as u32)), v77);
								v105 = orr_r(v76, v92);
								(v108, v109) = (v105, v104);
								break 'b24;
							} else {
								(v108, v109) = (v76, v77);
								break 'b24;
							}
						}
						v110 = bic_r(v78, v108);
						v111 = any(&v110);
						if v111 {
							'b31: {
								v114 = ceq_r(a1, splat(5u32 as u32));
								v115 = and_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									'b32: {
										v119 = fla((cx.fp as u64).wrapping_add(768), 8);
										{ let i = words1(iota(0)); stj_u64(v115, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v121 = i5bcdab5dd4bf83aa(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, a0, a2, v119);
										v122 = v121;
										v123 = bic_r(v115, v122);
										v124 = any(&v123);
										if v124 {
											v133 = fla((cx.fp as u64).wrapping_add(1024), 24);
											v134 = i32a41829663b854d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, a0, a2, v133);
											v135 = bsl_r(v123, v134, v121);
											v138 = v135;
											break 'b32;
										} else {
											v138 = v121;
											break 'b32;
										}
									}
									v139 = bsl_r(v115, v138, v109);
									v140 = orr_r(v108, v115);
									(v127, v128) = (v140, v139);
									break 'b31;
								} else {
									(v127, v128) = (v108, v109);
									break 'b31;
								}
							}
							v129 = bic_r(v110, v127);
							v131 = bsl_r(v129, ceq_r(a2, splat(0u32 as u32)), v128);
							v32 = v131;
							break 'b5;
						} else {
							v32 = v109;
							break 'b5;
						}
					} else {
						v32 = v77;
						break 'b5;
					}
				} else {
					v32 = v51;
					break 'b5;
				}
			} else {
				v32 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = ie70252a9ceb8c344(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa47c79e99d04adc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, splat(a2 as u32));
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa4d877277c5fd87(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	v2 = k;
	v8 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v9 = fla((cx.fp as u64).wrapping_add(14080), 208);
	ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
	v11 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v14 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v15 = a1.wrapping_add(4u64);
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
	v18 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v19 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v20 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
	v22 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v25 = (((v15 as u64)) as *const u32).read_unaligned();
	v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
	v27 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
	v28 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v30 = lda_u32(add64(v27, splat64(12u64 as u64)), v2);
	v32 = clt_r(v30, v28);
	v33 = bic_r(v2, v32);
	return bsl_r(v33, splat(0u32 as u32), v28);
}

/// `merge_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa9db5244dc7ba17(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			ibc866401c427deab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(8u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifab6a9231c4f5f14(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v3 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
		ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
		v12 = fla((cx.fp as u64).wrapping_add(45056), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v3, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v3, 208);
		v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v3, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(25600), 64);
		cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(20736), &v3, 64);
		v30 = ld_u64(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 64);
		v32 = lda_u32(add64(v30, splat64(8u64 as u64)), v3);
		v34 = cne_r(v32, splat(0u32 as u32));
		v35 = bic_r(v3, v34);
		v36 = any(&v35);
		if v36 {
			v38 = fla((cx.fp as u64).wrapping_add(25600), 208);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(7424), &v35, 208);
			v40 = fla((cx.fp as u64).wrapping_add(25784), 208);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(25784)) as *const u8, iota(0), 208);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v35);
			v44 = bsl_r(v35, v43, splat(0u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifada625058aabbed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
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
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb87148c53538764(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = i90cf8c651967c395(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb9b90db762e68a4(cx: Cx) {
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
	i7bf9ada59589f779(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbacd6f881b500d8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v184: bool;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v186: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v187: R<1>;
	let mut v140: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v218: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v266: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v315: bool;
	let mut v333: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	'b5: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v26 = (l64(a0)[first(&v4) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(a5, splat(4294967295u32 as u32));
			v34 = and_r(v4, v33);
			v35 = bic_r(v4, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v35, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v53 = any(&v44);
						if v53 {
							v61 = add64(a0, splat64(176u64 as u64));
							v62 = lda_u64(v61, v44);
							v66 = lda_u32(add64(v62, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v44);
							v67 = bsl_r(v44, v66, v46);
							v68 = clt_r(v45, v67);
							v71 = and_r(v68, clt_r(v47, splat(2u32 as u32)));
							v72 = and_r(v44, v71);
							v73 = any(&v72);
							if v73 {
								'b16: {
									v76 = add64(a0, splat64(184u64 as u64));
									v77 = lda_u64(v76, v72);
									v78 = i992161e2b8aa0bb2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v72, v77, a2, v45);
									v79 = ceq_r(v78, splat(4294967295u32 as u32));
									v80 = v79;
									v81 = bic_r(v72, v80);
									v82 = any(&v81);
									if v82 {
										v85 = lda_u64(v61, v81);
										v90 = bsl_r(v81, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v45)))), v48);
										v93 = lda_u32(add64(v85, cat_w(v90, R([vdupq_n_u32(0); 1]))), v81);
										v95 = bsl_r(v81, cne_r(v93, splat(1u32 as u32)), v79);
										(v98, v99) = (v95, v90);
										break 'b16;
									} else {
										(v98, v99) = (v79, v48);
										break 'b16;
									}
								}
								'b24: {
									v100 = v98;
									v101 = and_r(v72, v100);
									v102 = bic_r(v72, v101);
									v103 = bic_r(v102, v34);
									v104 = any(&v103);
									if v104 {
										'b26: {
											v107 = ceq_r(v47, splat(0u32 as u32));
											v108 = and_r(v103, v107);
											v109 = bic_r(v103, v107);
											v110 = any(&v108);
											if v110 {
												v121 = bsl_r(v108, v78, v49);
												v122 = lda_u64(v76, v108);
												v123 = i85b99a8ef35cb77a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v108, a0, v122, a2, a3, a4, v45);
												v124 = bsl_w(v108, v123, v50);
												(v127, v128) = (v121, v124);
												break 'b26;
											} else {
												(v127, v128) = (v49, v50);
												break 'b26;
											}
										}
										'b36: {
											v129 = any(&v109);
											if v129 {
												v131 = bsl_r(v109, v78, v51);
												v132 = lda_u64(v76, v109);
												v133 = i85b99a8ef35cb77a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v109, a0, v132, a2, a3, a4, v45);
												v134 = bsl_w(v109, v133, v52);
												(v137, v138) = (v131, v134);
												break 'b36;
											} else {
												(v137, v138) = (v51, v52);
												break 'b36;
											}
										}
										v140 = bsl_r(v103, add_r(v47, splat(1u32 as u32)), v47);
										(v113, v114, v115, v116, v117) = (v140, v127, v128, v137, v138);
										break 'b24;
									} else {
										(v113, v114, v115, v116, v117) = (v47, v49, v50, v51, v52);
										break 'b24;
									}
								}
								v118 = bic_r(v72, v34);
								v119 = any(&v118);
								if v119 {
									v143 = bsl_r(v118, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v118, v143, v67, v113, v99, v114, v115, v116, v117);
									continue 'l6;
								} else {
									(v55, v56, v57, v58, v59) = (v113, v114, v116, v115, v117);
									break 'b11;
								}
							} else {
								(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
								break 'b11;
							}
						} else {
							(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
							break 'b11;
						}
					}
					if v36 {
						'b21: {
							v146 = fla((cx.fp as u64).wrapping_add(10752), 352);
							v147 = fla((cx.fp as u64).wrapping_add(22016), 352);
							v148 = (l64(a0)[first(&v35) & 7] as u64);
							v150 = eq64(a0, splat64(v148 as u64));
							v151 = bic_r(v35, v150);
							v152 = any(&v151);
							if v152 {
								i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, a0, a5);
								v156 = fla((cx.fp as u64).wrapping_add(52736), 352);
								cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v35, 352);
								break 'b21;
							} else {
								i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v148, a5);
								v160 = fla((cx.fp as u64).wrapping_add(52736), 352);
								cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v35, 352);
								break 'b21;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22016), &v35, 352);
						v164 = fla((cx.fp as u64).wrapping_add(11052), 352);
						{ let i = words1(iota(0)); stj_u32(v35, v55, |j| (((cx.fp as u64).wrapping_add(11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v166 = fla((cx.fp as u64).wrapping_add(11032), 352);
						v167 = cat_w(v56, R([vdupq_n_u32(0); 1]));
						{ let i = words1(iota(0)); stj_u64(v35, orr_r(v167, shl64(cat_w(v57, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v172 = fla((cx.fp as u64).wrapping_add(11016), 352);
						{ let i = words1(iota(0)); stj_u64(v35, v58, |j| (((cx.fp as u64).wrapping_add(11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v174 = fla((cx.fp as u64).wrapping_add(11024), 352);
						{ let i = words1(iota(0)); stj_u64(v35, v59, |j| (((cx.fp as u64).wrapping_add(11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v176 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v146);
						(v178, v179, v180, v181, v182, v183) = (v35, v176, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
						'l25: loop {
							'b35: {
								v184 = any(&v178);
								if v184 {
									v190 = cne_r(v179, splat(4294967295u32 as u32));
									v191 = and_r(v178, v190);
									v192 = any(&v191);
									if v192 {
										'b40: {
											v196 = cge_r(v179, v180);
											v197 = and_r(v191, v196);
											v198 = bic_r(v191, v197);
											v199 = bic_r(v198, v34);
											v200 = any(&v199);
											if v200 {
												(v212, v213, v214, v215, v216, v217) = (v199, splat(0u32 as u32), v181, splat(if true { u32::MAX } else { 0 }), v182, v183);
												'l39: loop {
													'b47: {
														v218 = any(&v212);
														if v218 {
															v228 = add64(a0, splat64(176u64 as u64));
															v229 = lda_u64(v228, v212);
															v233 = lda_u32(add64(v229, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v212);
															v234 = bsl_r(v212, v233, v214);
															v237 = and_r(clt_r(v213, v234), v215);
															v238 = and_r(v212, v237);
															v239 = any(&v238);
															if v239 {
																'b50: {
																	v246 = bsl_r(v238, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213)))), v216);
																	v247 = lda_u64(v228, v238);
																	v250 = lda_u32(add64(v247, cat_w(v246, R([vdupq_n_u32(0); 1]))), v238);
																	v252 = ceq_r(v250, splat(3u32 as u32));
																	v253 = and_r(v238, v252);
																	v254 = bic_r(v238, v252);
																	v255 = any(&v253);
																	if v255 {
																		v258 = add64(a0, splat64(184u64 as u64));
																		v259 = lda_u64(v258, v253);
																		v260 = i85b99a8ef35cb77a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v259, a2, a5, v179, v213);
																		v261 = lda_u64(v258, v253);
																		v262 = lda_u64(v228, v253);
																		v266 = lda_u32(add64(v262, cat_w(add_r(v246, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v253);
																		v269 = i85b99a8ef35cb77a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v261, a2, a5, v179, and_r(R(core::array::from_fn(|r| vshlq_u32(v266.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v271 = bsl_r(v253, eq64(v260, v269), v215);
																		v274 = v271;
																		break 'b50;
																	} else {
																		v274 = v215;
																		break 'b50;
																	}
																}
																'b55: {
																	v275 = any(&v254);
																	if v275 {
																		'b56: {
																			v277 = ceq_r(v250, splat(4u32 as u32));
																			v280 = orr_r(v277, ceq_r(v250, splat(5u32 as u32)));
																			v281 = and_r(v254, v280);
																			v282 = bic_r(v254, v280);
																			v283 = any(&v281);
																			if v283 {
																				v292 = lda_u64(add64(a0, splat64(184u64 as u64)), v281);
																				v293 = i85b99a8ef35cb77a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v281, a0, v292, a2, a5, v179, v213);
																				v294 = lda_u64(v228, v281);
																				v298 = lda_u32(add64(v294, cat_w(add_r(v246, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v281);
																				v299 = cat_w(v298, R([vdupq_n_u32(0); 1]));
																				v303 = lda_u32(add64(v294, cat_w(add_r(v246, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v281);
																				v308 = bsl_w(v281, orr_r(v299, shl64(cat_w(v303, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v217);
																				v310 = bsl_r(v281, eq64(v293, v308), v274);
																				(v313, v314) = (v310, v308);
																				break 'b56;
																			} else {
																				(v313, v314) = (v274, v217);
																				break 'b56;
																			}
																		}
																		v315 = any(&v282);
																		if v315 {
																			v318 = ceq_r(v250, splat(1u32 as u32));
																			v319 = and_r(v282, v318);
																			v320 = any(&v319);
																			if v320 {
																				v323 = add64(a0, splat64(184u64 as u64));
																				v324 = lda_u64(v323, v319);
																				v325 = i85b99a8ef35cb77a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v324, a2, a5, v179, v213);
																				v326 = lda_u64(v323, v319);
																				v327 = i85b99a8ef35cb77a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v326, a2, a3, a4, v213);
																				v329 = bsl_r(v319, eq64(v325, v327), v313);
																				(v286, v287) = (v329, v314);
																				break 'b55;
																			} else {
																				(v286, v287) = (v313, v314);
																				break 'b55;
																			}
																		} else {
																			(v286, v287) = (v313, v314);
																			break 'b55;
																		}
																	} else {
																		(v286, v287) = (v274, v217);
																		break 'b55;
																	}
																}
																v288 = bic_r(v238, v34);
																v289 = any(&v288);
																if v289 {
																	v333 = bsl_r(v288, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214, v215, v216, v217) = (v288, v333, v234, v286, v246, v287);
																	continue 'l39;
																} else {
																	(v220, v221, v222, v223) = (v286, v234, v246, v287);
																	break 'b47;
																}
															} else {
																(v220, v221, v222, v223) = (v215, v234, v216, v217);
																break 'b47;
															}
														} else {
															(v220, v221, v222, v223) = (v215, v214, v216, v217);
															break 'b47;
														}
													}
													v224 = v220;
													v225 = and_r(v199, v224);
													v226 = bsl_r(v225, v179, v180);
													(v205, v206, v207, v208) = (v226, v221, v222, v223);
													break 'b40;
												}
											} else {
												(v205, v206, v207, v208) = (v180, v181, v182, v183);
												break 'b40;
											}
										}
										v209 = bic_r(v191, v34);
										v210 = any(&v209);
										if v210 {
											v336 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, v146);
											v337 = bsl_r(v209, v336, v179);
											(v178, v179, v180, v181, v182, v183) = (v209, v337, v205, v206, v207, v208);
											continue 'l25;
										} else {
											v186 = v205;
											break 'b35;
										}
									} else {
										v186 = v180;
										break 'b35;
									}
								} else {
									v186 = v180;
									break 'b35;
								}
							}
							v187 = bsl_r(v35, v186, splat(4294967295u32 as u32));
							v40 = v187;
							break 'b5;
						}
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v38 = i9c95626246d5e8fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, a1, a2, a3, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `merge_pscan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc30757d8039fe39(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, v58);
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
			v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
			ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(65536), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(65536), &v7, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
			v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(49152), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(49152), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46080), 64);
			cpyb((cx.fp as u64).wrapping_add(46080), (cx.fp as u64).wrapping_add(34304), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(41984), 104);
			i1a00e0ec928fc01a(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(71680), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(71680), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v7, 104);
			ia682a47ba6bbb48e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v127, v139, a30, a31, a27, v77);
			i23e8b58bcef92b79(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v127, v140, a30, a31, a28);
			return ;
		}
	}
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc5320c03c8af274(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = ib6f49999e7714950(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc6de60d329a909e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v61: bool;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v132: R<1>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: u32;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v231: u64;
	let mut v232: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v286: u64;
	let mut v289: R<1>;
	let mut v291: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v297: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v303: u32;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	let mut v277: R<1>;
	let mut v322: u64;
	let mut v325: R<1>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v331: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v442: u32;
	let mut v446: R<1>;
	let mut v341: R<1>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v362: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v440: R<1>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<1>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v408: R<1>;
	let mut v410: R<2>;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	v17 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 1]);
	v61 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(7936);
	v76 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v17, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v17, v120);
		v122 = bic_r(v17, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v150);
			v152 = v148.wrapping_add(324u64);
			v153 = (((v152 as u64)) as *const u32).read_unaligned();
			v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v103), splat(3u32 as u32))));
			v160 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v122, v157), 1);
			v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v164 = and_r(v122, v163);
			v165 = orr_r(v121, v164);
			v166 = bic_r(v122, v165);
			v167 = any(&v166);
			if v167 {
				v170 = (((v92 as u64)) as *const u32).read_unaligned();
				v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v173 = i97146dbc3a816d5f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170);
				v174 = (((v152 as u64)) as *const u32).read_unaligned();
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
				v182 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v181, v170);
				v184 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v185 = v184.wrapping_sub(1u32);
				v186 = (cx.fp as u64).wrapping_add(22784);
				v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v188);
				v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v191);
				v193 = (cx.fp as u64).wrapping_add(24320);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32);
				v195 = (cx.fp as u64).wrapping_add(36352);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 48);
				core::ptr::copy((v193 as u64) as *const u8, (v186 as u64) as *mut u8, 48);
				v198 = (((v152 as u64)) as *const u32).read_unaligned();
				v202 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v198 as u32), v103), splat(2u32 as u32))));
				v205 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v202), 1);
				v206 = v205;
				v207 = i0bc2f4c1a9b54129(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170);
				v208 = cne_r(v207, splat(4294967295u32 as u32));
				v209 = ib6656c89c59325e9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170, v172);
				v210 = ia9469a600b754b71(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v136, v139, v142, v145, v186, v148, v103, v182, v209);
				v211 = and_r(v210, splat(v185 as u32));
				(v214, v215, v216, v217, v218, v219) = (v166, splat(0u32 as u32), v211, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l13: loop {
					'b18: {
						v220 = any(&v214);
						if v220 {
							v226 = cle_r(v215, splat(v185 as u32));
							v227 = and_r(v214, v226);
							v228 = any(&v227);
							if v228 {
								'b23: {
									v231 = v151.wrapping_add(384u64);
									v232 = mul_r(splat(16u32 as u32), v216);
									v234 = add64(splat64(v231 as u64), cat_w(v232, R([vdupq_n_u32(0); 1])));
									v235 = { let a = at(0u64.wrapping_add((v231 as u64)), v232, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v227); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v236 = bsl_r(v227, v235, v217);
									v238 = ceq_r(v236, splat(0u32 as u32));
									v239 = and_r(v227, v238);
									v240 = any(&v239);
									if v240 {
										v244 = { let a = at(0u64.wrapping_add((v231 as u64)), v232, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v103, splat(1u32 as u32))); let b = bits(&v239); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v245 = bsl_r(v239, v244, v236);
										v248 = v245;
										break 'b23;
									} else {
										v248 = v236;
										break 'b23;
									}
								}
								'b29: {
									v250 = ceq_r(v248, splat(0u32 as u32));
									v251 = and_r(v227, v250);
									v252 = bsl_r(v251, splat(if true { u32::MAX } else { 0 }), v218);
									v253 = orr_r(v219, v251);
									v254 = bic_r(v227, v253);
									v255 = bic_r(v254, v165);
									v256 = any(&v255);
									if v256 {
										v259 = i643153cdd1fc218c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v255, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v186 as u64), splat64(v148 as u64), v103, v182, v209, sub_r(v248, splat(1u32 as u32)), v170, v172);
										v260 = v259;
										v261 = and_r(v255, v260);
										v262 = orr_r(v253, v261);
										v263 = bic_r(v255, v262);
										v264 = bic_r(v263, v165);
										v267 = bsl_r(v264, and_r(add_r(v216, splat(1u32 as u32)), splat(v185 as u32)), v216);
										(v270, v271) = (v262, v267);
										break 'b29;
									} else {
										(v270, v271) = (v253, v216);
										break 'b29;
									}
								}
								v272 = bic_r(v227, v270);
								v273 = bic_r(v272, v165);
								v274 = any(&v273);
								if v274 {
									v277 = bsl_r(v273, add_r(v215, splat(1u32 as u32)), v215);
									(v214, v215, v216, v217, v218, v219) = (v273, v277, v271, v236, v252, v270);
									continue 'l13;
								} else {
									(v222, v223) = (v271, v252);
									break 'b18;
								}
							} else {
								(v222, v223) = (v216, v218);
								break 'b18;
							}
						} else {
							(v222, v223) = (v216, v218);
							break 'b18;
						}
					}
					if v167 {
						'b28: {
							v280 = v208;
							v281 = and_r(v166, v280);
							v282 = bic_r(v166, v280);
							v283 = any(&v281);
							if v283 {
								v286 = v151.wrapping_add(384u64);
								v289 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v222), splat(1u32 as u32)));
								v291 = add64(splat64(v286 as u64), cat_w(v289, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v286 as u64)), v289, 1); let xs = words1(v206); let ys = [0; 8]; let b = bits(&v281); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v296 = v223;
								break 'b28;
							} else {
								v296 = splat(if v61 { u32::MAX } else { 0 });
								break 'b28;
							}
						}
						'b36: {
							v297 = any(&v282);
							if v297 {
								'b37: {
									v299 = and_r(v209, splat(2147483647u32 as u32));
									v301 = add_r(splat(v172.wrapping_mul(8u32) as u32), v299);
									v303 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v306 = add_r(add_r(splat(v303 as u32), mul_r(splat(128u32 as u32), v301)), splat(8u32 as u32));
									v309 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v282, v306), 1);
									v310 = cne_r(v309, splat(0u32 as u32));
									v311 = v310;
									v312 = and_r(v282, v311);
									v313 = any(&v312);
									if v313 {
										v322 = v151.wrapping_add(384u64);
										v325 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v222), splat(2u32 as u32)));
										v327 = add64(splat64(v322 as u64), cat_w(v325, R([vdupq_n_u32(0); 1])));
										v328 = i483330786019d6c9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v312, v75, v136, v145, v186, v148, v103);
										{ let a = at(0u64.wrapping_add((v322 as u64)), v325, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v328)))); let ys = [0; 8]; let b = bits(&v312); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b37;
									} else {
										break 'b37;
									}
								}
								v335 = ceq_r(v223, R([vdupq_n_u32(0); 1]));
								v336 = and_r(v282, v335);
								v337 = bic_r(v282, v335);
								v338 = bsl_r(v336, splat(if false { u32::MAX } else { 0 }), v296);
								v339 = any(&v337);
								if v339 {
									'b46: {
										v341 = and_r(v337, v311);
										v342 = (cx.fp as u64).wrapping_add(22816);
										v343 = (((base_on(&v341, (v342 as u64)) as u64)) as *const u32).read_unaligned();
										v346 = and_r(v310, splat(if ((v343 != 0u32)) { u32::MAX } else { 0 }));
										v347 = and_r(v337, v346);
										v348 = bic_r(v337, v346);
										v349 = any(&v347);
										if v349 {
											'b47: {
												v352 = fla((cx.fp as u64).wrapping_add(27904), 128);
												v353 = i72623f6def7b95a0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v347, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v186 as u64), splat64(v148 as u64), v103, v182, v352);
												v354 = i19c9710c64c34ecc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v347, splat64(v75 as u64), splat64(v145 as u64), splat64(v186 as u64), v299, v352, v353);
												v355 = cne_r(v173, splat(4294967295u32 as u32));
												v356 = v355;
												v357 = and_r(v347, v356);
												v358 = any(&v357);
												if v358 {
													v364 = i41d4e2273131366e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v357, v75, v136, v139, v142, v145, v186, v148, v103, v182, v173);
													v366 = bsl_r(v357, cne_r(v364, splat(4294967295u32 as u32)), v355);
													v369 = v366;
													break 'b47;
												} else {
													v369 = v355;
													break 'b47;
												}
											}
											v371 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v206.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v372 = and_r(v347, v371);
											v373 = bic_r(v347, v371);
											v374 = ceq_r(v354, splat(0u32 as u32));
											v376 = bsl_r(v372, and_r(v374, v369), v338);
											v377 = any(&v373);
											if v377 {
												v379 = v374;
												v380 = and_r(v373, v379);
												v381 = bic_r(v373, v379);
												v383 = bsl_r(v380, ceq_r(v369, R([vdupq_n_u32(0); 1])), v376);
												v384 = any(&v381);
												if v384 {
													'b59: {
														v388 = ceq_r(and_r(v354, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v389 = v388;
														v390 = and_r(v381, v389);
														v391 = any(&v390);
														if v391 {
															v394 = fla((cx.fp as u64).wrapping_add(33280), 176);
															cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v75 as u64); 8], &v390, 176);
															v396 = fla((cx.fp as u64).wrapping_add(38912), 48);
															cpy(at((cx.fp as u64).wrapping_add(38912), iota(0), 48), [(v186 as u64); 8], &v390, 48);
															v398 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 48);
															v399 = fla((cx.fp as u64).wrapping_add(38936), 48);
															v400 = ld_u32(((cx.fp as u64).wrapping_add(38936)) as *const u8, iota(0), 48);
															v405 = lda_u32(add64(v398, mul64(cat_w(add_r(v400, v299), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v390);
															v406 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v390, v394, v405);
															v408 = sub_r(and_r(v354, splat(268435455u32 as u32)), splat(1u32 as u32));
															v410 = lda_u64(add64(v406, splat64(600u64 as u64)), v390);
															v416 = lda_u32(add64(v406, add64(v410, cat_w(mul_r(splat(4u32 as u32), v408), R([vdupq_n_u32(0); 1])))), v390);
															v418 = bsl_r(v390, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v416.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v388);
															v421 = v418;
															break 'b59;
														} else {
															v421 = v388;
															break 'b59;
														}
													}
													v422 = bsl_r(v381, v421, v383);
													v361 = v422;
													break 'b46;
												} else {
													v361 = v383;
													break 'b46;
												}
											} else {
												v361 = v376;
												break 'b46;
											}
										} else {
											v361 = v338;
											break 'b46;
										}
									}
									v362 = any(&v348);
									if v362 {
										'b56: {
											v424 = ceq_r(v173, splat(4294967295u32 as u32));
											v425 = v424;
											v426 = bic_r(v348, v425);
											v427 = any(&v426);
											if v427 {
												v430 = i41d4e2273131366e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v426, v75, v136, v139, v142, v145, v186, v148, v103, v182, v173);
												v431 = cne_r(v430, splat(4294967295u32 as u32));
												v432 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v206.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v433 = and_r(v431, splat(1));
												v436 = bsl_r(v426, ceq_r(v433, and_r(v432, splat(1))), v424);
												v439 = v436;
												break 'b56;
											} else {
												v439 = v424;
												break 'b56;
											}
										}
										v440 = bsl_r(v348, v439, v361);
										v316 = v440;
										break 'b36;
									} else {
										v316 = v361;
										break 'b36;
									}
								} else {
									v316 = v338;
									break 'b36;
								}
							} else {
								v316 = v296;
								break 'b36;
							}
						}
						v318 = ceq_r(v316, R([vdupq_n_u32(0); 1]));
						v319 = and_r(v166, v318);
						v320 = any(&v319);
						if v320 {
							v442 = (((v152 as u64)) as *const u32).read_unaligned();
							v446 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v442 as u32), v103), splat(3u32 as u32))));
							{ let i = words1(v446); stj_u32(v319, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	}
}

/// `one_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcbb71999eaf6c22(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v86: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v80: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v122: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v115: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v233: R<1>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = false;
		v19 = 0i64;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = (l64(a1)[first(&v3) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a0, splat64(184u64 as u64));
			v32 = lda_u64(v31, v3);
			v34 = lda_u32(add64(v32, splat64(0u64 as u64)), v3);
			v35 = sub_r(v34, splat(1u32 as u32));
			v36 = lda_u64(a1, v3);
			v37 = add64(a1, splat64(36u64 as u64));
			v38 = lda_u32(v37, v3);
			v43 = lda_u32(add64(v36, cat_w(add_r(v38, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
			v44 = add_r(a2, splat(1u32 as u32));
			v45 = lda_u64(v31, v3);
			v46 = i786a89dc3c788750(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v45, v35);
			(v52, v53) = (v3, a2);
			'l3: loop {
				'b9: {
					v54 = any(&v52);
					if v54 {
						'b10: {
							v56 = cgt_r(v53, splat(0u32 as u32));
							v57 = v56;
							v58 = and_r(v52, v57);
							v59 = any(&v58);
							if v59 {
								v62 = lda_u64(a1, v58);
								v63 = lda_u32(v37, v58);
								v69 = lda_u32(add64(v62, cat_w(add_r(v63, mul_r(splat(4u32 as u32), sub_r(v53, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
								v70 = i7361ced8e50b9575(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v58, a0, v46, v35, v69, v43);
								v71 = bsl_r(v58, v70, v56);
								v74 = v71;
								break 'b10;
							} else {
								v74 = v56;
								break 'b10;
							}
						}
						v75 = v74;
						v76 = and_r(v52, v75);
						v77 = any(&v76);
						if v77 {
							v80 = bsl_r(v76, sub_r(v53, splat(1u32 as u32)), v53);
							(v52, v53) = (v76, v80);
							continue 'l3;
						} else {
							(v83, v84, v85) = (v3, v44, splat(v10 as u32));
							break 'b9;
						}
					} else {
						(v83, v84, v85) = (v3, v44, splat(v10 as u32));
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v86 = any(&v83);
						if v86 {
							'b18: {
								v88 = lda_u64(a1, v83);
								v90 = lda_u32(add64(v88, splat64(0u64 as u64)), v83);
								v91 = bsl_r(v83, v90, v85);
								v92 = clt_r(v84, v91);
								v93 = v92;
								v94 = and_r(v83, v93);
								v95 = any(&v94);
								if v95 {
									v98 = lda_u64(a1, v94);
									v99 = lda_u32(v37, v94);
									v104 = lda_u32(add64(v98, cat_w(add_r(v99, mul_r(splat(4u32 as u32), v84)), R([vdupq_n_u32(0); 1]))), v94);
									v105 = i7361ced8e50b9575(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v94, a0, v46, v35, v104, v43);
									v106 = bsl_r(v94, v105, v92);
									v109 = v106;
									break 'b18;
								} else {
									v109 = v92;
									break 'b18;
								}
							}
							v110 = v109;
							v111 = and_r(v83, v110);
							v112 = any(&v111);
							if v112 {
								v115 = bsl_r(v111, add_r(v84, splat(1u32 as u32)), v84);
								(v83, v84, v85) = (v111, v115, v91);
								continue 'l9;
							} else {
								(v118, v119, v120, v121) = (v3, v53, splat(if v15 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v118, v119, v120, v121) = (v3, v53, splat(if v15 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v122 = any(&v118);
							if v122 {
								v130 = clt_r(v119, v84);
								v131 = and_r(v118, v130);
								v132 = any(&v131);
								if v132 {
									v135 = cne_r(v119, a2);
									v136 = v135;
									v137 = and_r(v131, v136);
									v138 = lda_u64(a1, v137);
									v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v137);
									v145 = lda_u32(add64(v138, cat_w(add_r(v140, mul_r(splat(4u32 as u32), v119)), R([vdupq_n_u32(0); 1]))), v137);
									v148 = and_r(v135, ceq_r(v145, splat(1u32 as u32)));
									v149 = and_r(v131, v148);
									v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v120);
									v151 = orr_r(v121, v149);
									v152 = bic_r(v131, v151);
									v153 = any(&v152);
									if v153 {
										v157 = bsl_r(v152, add_r(v119, splat(1u32 as u32)), v119);
										(v118, v119, v120, v121) = (v152, v157, v150, v151);
										continue 'l17;
									} else {
										(v124, v125) = (v151, v150);
										break 'b25;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b25;
								}
							} else {
								(v124, v125) = (v121, v120);
								break 'b25;
							}
						}
						v126 = bic_r(v3, v124);
						v127 = any(&v126);
						if v127 {
							'b32: {
								v160 = fla((cx.fp as u64).wrapping_add(10240), 352);
								v161 = add64(a0, splat64(200u64 as u64));
								v162 = lda_u32(v161, v126);
								v164 = lda_u64(add64(a0, splat64(176u64 as u64)), v126);
								v165 = fla((cx.fp as u64).wrapping_add(21504), 352);
								v166 = (l64(a0)[first(&v126) & 7] as u64);
								v168 = eq64(a0, splat64(v166 as u64));
								v169 = bic_r(v126, v168);
								v170 = (l64(v164)[first(&v126) & 7] as u64);
								v172 = eq64(v164, splat64(v170 as u64));
								v173 = bic_r(v126, v172);
								v174 = orr_r(v169, v173);
								v175 = any(&v174);
								if v175 {
									iac5b4383e2424b67(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, a0, v162, v164, v43, v46, v35);
									v179 = fla((cx.fp as u64).wrapping_add(64000), 352);
									cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v126, 352);
									break 'b32;
								} else {
									i8b69ee7fb546ed2b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, v166, v162, v170, v43, v46, v35);
									v183 = fla((cx.fp as u64).wrapping_add(64000), 352);
									cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v126, 352);
									break 'b32;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(21504), &v126, 352);
							v187 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, v160);
							(v189, v190, v191, v192, v193) = (v126, v187, splat64(v19 as u64), v124, v125);
							'l33: loop {
								'b38: {
									v194 = any(&v189);
									if v194 {
										v202 = cne_r(v190, splat(4294967295u32 as u32));
										v203 = and_r(v189, v202);
										v204 = any(&v203);
										if v204 {
											'b41: {
												v207 = lda_u32(v161, v203);
												v208 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, a0, v207, v190);
												v209 = fla((cx.fp as u64).wrapping_add(40704), 80);
												v210 = (l64(a0)[first(&v203) & 7] as u64);
												v212 = eq64(a0, splat64(v210 as u64));
												v213 = bic_r(v203, v212);
												v214 = any(&v213);
												if v214 {
													i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, a0, v208);
													v218 = fla((cx.fp as u64).wrapping_add(52736), 80);
													cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v203, 80);
													break 'b41;
												} else {
													i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, v210, v208);
													v222 = fla((cx.fp as u64).wrapping_add(52736), 80);
													cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v203, 80);
													break 'b41;
												}
											}
											v225 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, v209, v190, v35);
											v226 = bsl_w(v203, v225, v191);
											(v228, v229, v230) = (v203, v53, splat(if false { u32::MAX } else { 0 }));
											'l42: loop {
												'b47: {
													v231 = any(&v228);
													if v231 {
														v243 = clt_r(v229, v84);
														v246 = and_r(v243, ceq_r(v230, R([vdupq_n_u32(0); 1])));
														v247 = and_r(v228, v246);
														v248 = any(&v247);
														if v248 {
															'b52: {
																v251 = lda_u64(a1, v247);
																v253 = lda_u32(add64(a1, splat64(40u64 as u64)), v247);
																v254 = mul_r(splat(4u32 as u32), v229);
																v258 = lda_u32(add64(v251, cat_w(add_r(v253, v254), R([vdupq_n_u32(0); 1]))), v247);
																v259 = cne_r(v258, splat(1u32 as u32));
																v260 = v259;
																v261 = and_r(v247, v260);
																v262 = any(&v261);
																if v262 {
																	v265 = lda_u64(a1, v261);
																	v266 = lda_u32(v37, v261);
																	v270 = lda_u32(add64(v265, cat_w(add_r(v266, v254), R([vdupq_n_u32(0); 1]))), v261);
																	v271 = idc5f41294103e8ef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v261, a0, v270, v35);
																	v273 = bsl_r(v261, eq64(v271, v226), v259);
																	v276 = v273;
																	break 'b52;
																} else {
																	v276 = v259;
																	break 'b52;
																}
															}
															v277 = bsl_r(v247, v276, v230);
															v278 = bic_r(v247, v192);
															v279 = any(&v278);
															if v279 {
																v282 = bsl_r(v278, add_r(v229, splat(1u32 as u32)), v229);
																(v228, v229, v230) = (v278, v282, v277);
																continue 'l42;
															} else {
																v233 = v277;
																break 'b47;
															}
														} else {
															v233 = v230;
															break 'b47;
														}
													} else {
														v233 = v230;
														break 'b47;
													}
												}
												v234 = bic_r(v203, v192);
												v236 = ceq_r(v233, R([vdupq_n_u32(0); 1]));
												v237 = and_r(v234, v236);
												v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v193);
												v239 = orr_r(v192, v237);
												v240 = bic_r(v203, v239);
												v241 = any(&v240);
												if v241 {
													v285 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v240, v160);
													v286 = bsl_r(v240, v285, v190);
													(v189, v190, v191, v192, v193) = (v240, v286, v226, v239, v238);
													continue 'l33;
												} else {
													(v196, v197) = (v239, v238);
													break 'b38;
												}
											}
										} else {
											(v196, v197) = (v192, v193);
											break 'b38;
										}
									} else {
										(v196, v197) = (v192, v193);
										break 'b38;
									}
								}
								v198 = bic_r(v126, v196);
								v199 = bsl_r(v198, splat(if true { u32::MAX } else { 0 }), v197);
								v50 = v199;
								break 'b4;
							}
						} else {
							v50 = v125;
							break 'b4;
						}
					}
				}
			}
		} else {
			v48 = icd33732e2645a6f2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, v24, a2);
			v50 = v48;
			break 'b4;
		}
	}
	return v50;
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifce34df3d475668b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ia11dce16e03608a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i8997c13115d7c45d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd23a88e1de045be(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i22c679cb33c7bf7a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd5e5730173b4521(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<2>;
	v0 = k;
	v6 = i9a22a3995332d863(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i9a6627abd8add975(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<1, 2>(v7)));
}

/// `sk_end_few`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd61303936029fdd(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v14: u32;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: i64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: i64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v72: i64;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v77: bool;
	let mut v99: u32;
	let mut v97: bool;
	let mut v85: R<1>;
	let mut v87: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v115: u32;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v133: R<1>;
	let mut v188: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v190: u32;
	let mut v202: R<1>;
	let mut v216: i64;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v144: R<1>;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: i64;
	let mut v198: i64;
	let mut v219: u32;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v155: R<1>;
	let mut v158: R<2>;
	let mut v159: i64;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: i64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v208: u32;
	let mut v221: u64;
	let mut v171: u32;
	let mut v230: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u64;
	let mut v244: i64;
	let mut v246: i64;
	let mut v264: u32;
	let mut v256: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u8;
	let mut v272: u64;
	let mut v280: u32;
	'b4: {
		v8 = k;
		v14 = 0u32;
		v30 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v31 = a0.wrapping_add(16u64);
		v32 = (((v31 as u64)) as *const u64).read_unaligned();
		v33 = (v32 as u32);
		v34 = ge64s(a1, splat64((0i64 as i64) as u64));
		v37 = and_r(v34, lt64(a1, splat64(4294967296u64 as u64)));
		v38 = (0u32 < v33);
		if v38 {
			(v40, v41, v42) = (v37, 0u32, v37);
			'l3: loop {
				'b11: {
					v43 = v40;
					v44 = and_r(v8, v43);
					v45 = a0.wrapping_add(1360u64);
					v49 = v45.wrapping_add((((v41 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v50 = (((base_on(&v44, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v52 = and_r(v40, ge64s(splat64(v50 as u64), v30));
					v53 = v52;
					v54 = and_r(v8, v53);
					v55 = (((base_on(&v54, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v58 = and_r(v52, lt64s(sub64(splat64(v55 as u64), v30), splat64((4096i64 as i64) as u64)));
					v59 = v42;
					v60 = and_r(v8, v59);
					v61 = any(&v60);
					if v61 {
						'b15: {
							v72 = (((v49 as u64)) as *const i64).read_unaligned();
							v73 = (v72 >= (0i64 as i64));
							if v73 {
								v81 = bsl_r(v60, splat(if ((((v72 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v73 { u32::MAX } else { 0 }));
								v84 = v81;
								break 'b15;
							} else {
								v84 = splat(if v73 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v85 = bsl_r(v60, v84, v42);
						v76 = v85;
						break 'b11;
					} else {
						v76 = v42;
						break 'b11;
					}
				}
				v77 = any(&v8);
				if v77 {
					v87 = v41.wrapping_add(1u32);
					if v77 {
						if ((v87 < v33)) {
							(v40, v41, v42) = (v58, v87, v76);
							continue 'l3;
						} else {
							(v63, v64) = (v58, v76);
							break 'b4;
						}
					} else {
						(v63, v64) = (v58, v76);
						break 'b4;
					}
				} else {
					(v63, v64) = (v58, v76);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v37, v37);
			break 'b4;
		}
	}
	'b14: {
		v65 = v63;
		v66 = and_r(v8, v65);
		v67 = bic_r(v8, v65);
		v68 = any(&v66);
		if v68 {
			'b19: {
				if v68 {
					v99 = 0u32;
					'l18: loop {
						v100 = a0.wrapping_add(2384u64);
						(((v100.wrapping_add((((v99 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v68 {
							v115 = v99.wrapping_add(1u32);
							if v68 {
								if ((v115 < 4096u32)) {
									v99 = v115;
									continue 'l18;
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
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v30)[last(&v66)] as i64));
				v108 = a0.wrapping_add(32u64);
				(((v108 as u64)) as *mut u64).write_unaligned(0u64);
				v110 = a0.wrapping_add(40u64);
				(((v110 as u64)) as *mut u64).write_unaligned(0u64);
				if v68 {
					if v38 {
						(v123, v124) = (0u32, splat(v14 as u32));
						'l42: loop {
							'b53: {
								v125 = a0.wrapping_add(1360u64);
								v128 = v125.wrapping_add((((v123 as u64)).wrapping_mul(16u64)));
								v129 = v128.wrapping_add(8u64);
								v130 = (((v129 as u64)) as *const i64).read_unaligned();
								if ((v130 > (0i64 as i64))) {
									v142 = bsl_r(v66, splat(1u32 as u32), v124);
									v146 = v142;
									break 'b53;
								} else {
									v144 = bsl_r(v66, splat(0u32 as u32), v124);
									v146 = v144;
									break 'b53;
								}
							}
							v147 = cat_w(v146, R([vdupq_n_u32(0); 1]));
							v148 = (((v108 as u64)) as *const u64).read_unaligned();
							(((v108 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v148 as u64), v147))[last(&v66)] as u64));
							v151 = a0.wrapping_add(2384u64);
							v153 = (((v128.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v155 = lo::<1, 2>(sub64(splat64(v153 as u64), v30));
							v158 = add64(splat64(v151 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v159 = (((v129 as u64)) as *const i64).read_unaligned();
							{ let i = words1(v155); stj_u32(v66, splat(((v159 as u32)) as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v162 = (((v129 as u64)) as *const i64).read_unaligned();
							v163 = (v162 as u64);
							v164 = (((v129 as u64)) as *const i64).read_unaligned();
							v166 = v163.wrapping_mul(((v164 as u64)));
							v167 = (((v110 as u64)) as *const u64).read_unaligned();
							(((v110 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							if v68 {
								v171 = v123.wrapping_add(1u32);
								if v68 {
									if ((v171 < v33)) {
										(v123, v124) = (v171, v146);
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v133 = i71caa7a7f439dc51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v31 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v97 = any(&v67);
	if v97 {
		'b39: {
			v179 = v64;
			v180 = and_r(v67, v179);
			v181 = bic_r(v67, v179);
			v182 = any(&v180);
			if v182 {
				'b45: {
					i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0);
					if v182 {
						if v38 {
							v190 = 0u32;
							'l50: loop {
								v191 = a0.wrapping_add(1360u64);
								v194 = v191.wrapping_add((((v190 as u64)).wrapping_mul(16u64)));
								v196 = (((v194.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v198 = (((v194.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								ife6ac61744a9c5a2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, v196, ((v198 as u64)));
								if v182 {
									v208 = v190.wrapping_add(1u32);
									if v182 {
										if ((v208 < v33)) {
											v190 = v208;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v202 = i0ebfbb3124f0a91a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v188 = any(&v181);
		if v188 {
			'b57: {
				v216 = (a0 as i64);
				if v188 {
					v219 = 0u32;
					'l56: loop {
						v221 = ((v216 as u64)).wrapping_add(51536u64);
						(((v221.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v188 {
							v230 = v219.wrapping_add(1u32);
							if v188 {
								if ((v230 < 8192u32)) {
									v219 = v230;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v188 {
					if v38 {
						v238 = 0u32;
						'l79: loop {
							v239 = a0.wrapping_add(1360u64);
							v242 = v239.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
							v244 = (((v242.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v246 = (((v242.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i78557ee43504d1cd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, v244, ((v246 as u64)));
							if v188 {
								v256 = v238.wrapping_add(1u32);
								if v188 {
									if ((v256 < v33)) {
										v238 = v256;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i2b18bd191b75a4ab(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, a1, a2);
				if v188 {
					v264 = 0u32;
					'l84: loop {
						v265 = (v216 as u64);
						v266 = v265.wrapping_add(80u64);
						v268 = v266.wrapping_add(((v264 as u64)));
						v269 = i5546521e7800ff11(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v181, v265, v264);
						(((v268 as u64)) as *mut u8).write_unaligned(v269);
						if v188 {
							v280 = v264.wrapping_add(1u32);
							if v188 {
								if ((v280 < 256u32)) {
									v264 = v280;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v272 = (v216 as u64);
			(((v272.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v272.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd9442a78e50a76b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v9: u32;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	v1 = k;
	v6 = (cx.fp as u64).wrapping_add(7424);
	core::ptr::copy((a2 as u64) as *const u8, (v6 as u64) as *mut u8, 32);
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v9);
	v11 = (cx.fp as u64).wrapping_add(7440);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v16 = (((v10.wrapping_add(((v12 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdee437233e93eee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = if6b9d06247bf2689(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

