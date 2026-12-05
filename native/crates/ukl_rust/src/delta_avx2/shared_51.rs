//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `kill_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia19d72e9bd4786c9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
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
												v95 = i7d6963baa0c9fd67(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v84, a0, v94, v31);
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

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1b3b63be4c1d295(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	let mut v17: u32;
	'b3: {
		v1 = k;
		v8 = ie2aaa09841fb0879(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
		v10 = (v8.wrapping_shr(32u64 as u32) as u32);
		v12 = i85ae3e81ea04a74c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
		if ((v12 < 1u32)) {
			v17 = 1u32;
			break 'b3;
		} else {
			v17 = v12;
			break 'b3;
		}
	}
	return v17;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1bd0fbc9f61066a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v119: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v137: R<1>;
	'b5: {
		v8 = k;
		v23 = (l64(a0)[first(&v8) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = (l64(a1)[first(&v8) & 7] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v8, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v8) & 7] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v8, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v39 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
			v40 = i4e7c320e8af11187(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v39);
			v41 = mul_r(v39, splat(8u32 as u32));
			v42 = sub_r(a3, v41);
			v44 = ceq_r(v42, splat(0u32 as u32));
			v45 = and_r(v8, v44);
			v46 = lo::<1, 2>(v40);
			v47 = bic_r(v8, v45);
			v48 = any(&v47);
			if v48 {
				'b10: {
					v54 = idc47c89245ae1cbc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v47, a0, a1, a2, 1u32);
					v56 = ceq_r(v54, splat(1u32 as u32));
					v57 = and_r(v47, v56);
					v58 = any(&v57);
					if v58 {
						v62 = ie02b4facf359568c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v57, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v64 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v57, a0, v62, and_r(v41, splat(1023u32 as u32)), 8u32);
						v65 = (!0u64);
						v69 = shrv64(splat64(v65 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v42), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v71 = and_r(v69, splat64(((!255u64)) as u64));
						v72 = and_r(v64, v71);
						v73 = mvn_r(v72);
						v81 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v73, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v73)), splat64(9259542123273814144u64 as u64)), v71), splat64(0u64 as u64));
						v82 = and_r(v57, v81);
						v83 = any(&v82);
						if v83 {
							v91 = and_r(v72, splat64(71777214294589695u64 as u64));
							v95 = bsl_w(v82, add64(v91, and_r(shr64(v72, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v72);
							v96 = and_r(v95, splat64(281470681808895u64 as u64));
							v100 = bsl_w(v82, add64(v96, and_r(shr64(v95, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v72);
							v101 = and_r(v100, splat64(4294967295u64 as u64));
							v107 = bsl_r(v82, (lo::<1, 2>(add64(v40, bsl_w(v82, add64(v101, shr64(v100, (32u64 as u32) % 64)), v72)))), v46);
							v108 = orr_r(v45, v82);
							(v86, v87) = (v108, v107);
							break 'b10;
						} else {
							(v86, v87) = (v45, v46);
							break 'b10;
						}
					} else {
						(v86, v87) = (v45, v46);
						break 'b10;
					}
				}
				v88 = bic_r(v47, v86);
				v89 = any(&v88);
				if v89 {
					v111 = add_r(v41, splat(1u32 as u32));
					(v114, v115, v116) = (v88, v111, v40);
					'l13: loop {
						'b18: {
							v117 = any(&v114);
							if v117 {
								v124 = cle_r(v115, a3);
								v125 = and_r(v114, v124);
								v126 = any(&v125);
								if v126 {
									v129 = i4a20f252945ed632(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v125, a0, a1, a2, 1u32, v115);
									v131 = bsl_w(v125, add64(v116, v129), v116);
									v132 = bic_r(v125, v86);
									v133 = any(&v132);
									if v133 {
										v137 = bsl_r(v132, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116) = (v132, v137, v131);
										continue 'l13;
									} else {
										v119 = v131;
										break 'b18;
									}
								} else {
									v119 = v116;
									break 'b18;
								}
							} else {
								v119 = v116;
								break 'b18;
							}
						}
						v121 = bsl_r(v88, (lo::<1, 2>(v119)), v87);
						v52 = v121;
						break 'b5;
					}
				} else {
					v52 = v87;
					break 'b5;
				}
			} else {
				v52 = v46;
				break 'b5;
			}
		} else {
			v50 = i6e5f66eb3083a606(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v23, v27, v32, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `order_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1c80b2e44f5f285(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
								v142 = i6ab5069bb251784b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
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

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia233bdcdeabeb976(cx: Cx) {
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
	i33ca521f660a4f52(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_group_steps`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia29450cea0d9b1e0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5: R<1>, a6: u32, a7: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v54: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v62: R<1>;
	let mut v74: bool;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v76: R<1>;
	let mut v117: R<1>;
	let mut v86: R<1>;
	let mut v77: R<2>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v90: R<2>;
	let mut v96: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v98: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v145: u32;
	let mut v112: R<2>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v21), 4);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = fla((cx.fp as u64).wrapping_add(3072), 8);
					v32 = cne_r(v30, splat(0u32 as u32));
					v33 = v32;
					v34 = bic_r(v3, v33);
					v36 = bsl_r(v34, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v37 = fla((cx.fp as u64).wrapping_add(3328), 8);
					id12495709d1a9783(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, v36, a5, a6, a7);
					v39 = fla((cx.fp as u64).wrapping_add(8704), 8);
					cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(8704), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(3328), &v3, 8);
					v42 = ld_u32(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v44 = cne_r(v42, splat(0u32 as u32));
					v45 = and_r(v3, v44);
					v46 = bic_r(v3, v44);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v49 = bsl_r(v46, v19, sub_r(v47, splat(1u32 as u32)));
					v50 = fla((cx.fp as u64).wrapping_add(3840), 8);
					v51 = and_r(v3, v33);
					v52 = any(&v51);
					if v52 {
						v59 = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 1]));
						(v71, v72, v73) = (v51, v59, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v74 = any(&v71);
								if v74 {
									v80 = ge64(v72, splat64(128u64 as u64));
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										v86 = bsl_r(v81, add_r(v73, splat(1u32 as u32)), v73);
										if v82 {
											v90 = bsl_w(v81, shr64(v72, (7u64 as u32) % 64), v72);
											(v71, v72, v73) = (v81, v90, v86);
											continue 'l7;
										} else {
											v76 = v86;
											break 'b15;
										}
									} else {
										v76 = v73;
										break 'b15;
									}
								} else {
									v76 = v73;
									break 'b15;
								}
							}
							v77 = cat_w(v30, R([vdupq_n_u32(0); 1]));
							(v93, v94, v95) = (v51, v77, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v96 = any(&v93);
									if v96 {
										v102 = ge64(v94, splat64(128u64 as u64));
										v103 = and_r(v93, v102);
										v104 = any(&v103);
										if v104 {
											v108 = bsl_r(v103, add_r(v95, splat(1u32 as u32)), v95);
											if v104 {
												v112 = bsl_w(v103, shr64(v94, (7u64 as u32) % 64), v94);
												(v93, v94, v95) = (v103, v112, v108);
												continue 'l19;
											} else {
												v98 = v108;
												break 'b27;
											}
										} else {
											v98 = v95;
											break 'b27;
										}
									} else {
										v98 = v95;
										break 'b27;
									}
								}
								v99 = add_r(v76, v98);
								v62 = v99;
								break 'b8;
							}
						}
					} else {
						v62 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v63 = bsl_r(v34, splat(0u32 as u32), v62);
					v64 = fla((cx.fp as u64).wrapping_add(4096), 8);
					icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, v63, a5, a6, a7);
					v66 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(8192), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(4096), &v3, 8);
					v69 = (a2 != 0u64);
					if v69 {
						v117 = v32;
						break 'b16;
					} else {
						v117 = splat(if v69 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v118 = v117;
					v119 = and_r(v3, v118);
					v120 = any(&v119);
					if v120 {
						v122 = add_r(splat(a3 as u32), v20);
						v123 = ld_u32(((cx.fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v124 = add_r(v122, v123);
						v127 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a2, v124, cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 1])));
						v129 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a2, v127, cat_w(v30, R([vdupq_n_u32(0); 1])));
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v132 = fla((cx.fp as u64).wrapping_add(3844), 8);
				v133 = ld_u32(((cx.fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v134 = add_r(v20, v133);
				v135 = fla((cx.fp as u64).wrapping_add(3076), 8);
				v136 = ld_u32(((cx.fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v138 = cne_r(v136, splat(0u32 as u32));
				v139 = and_r(v3, v138);
				v140 = ld_u32(((cx.fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v142 = bsl_r(v139, sub_r(v140, splat(1u32 as u32)), v19);
				v143 = any(&v3);
				if v143 {
					v145 = v18.wrapping_add(a6);
					if v143 {
						if ((v145 < a1)) {
							(v18, v19, v20) = (v145, v142, v134);
							continue 'l3;
						} else {
							v54 = v134;
							break 'b4;
						}
					} else {
						v54 = v134;
						break 'b4;
					}
				} else {
					v54 = v134;
					break 'b4;
				}
			}
		} else {
			v54 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2f634df7ffb922d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2f98592ac281a05(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v107 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v94, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v94, 216);
			v112 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v118 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v128 as u64), v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i94136ea543843865(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v124 as u64), v125);
			v141 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v94, 360);
			i33b9170e343e69e4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia369fd2f264d0732(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v79: R<1>;
	let mut v83: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v99: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	'b4: {
		v2 = k;
		v14 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v15 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v17 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v20 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v22);
		v24 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v25 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v26 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v23, v25);
		v28 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v31);
		v33 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v35 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v37 = lda_u32(add64(v35, splat64(8u64 as u64)), v2);
		v39 = cne_r(v37, splat(0u32 as u32));
		v40 = bic_r(v2, v39);
		v41 = any(&v40);
		if v41 {
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v44 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v46 = lda_u32(add64(v44, splat64(0u64 as u64)), v40);
			v47 = fla((cx.fp as u64).wrapping_add(25600), 216);
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v14);
			v49 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v40, 216);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v52 = fla((cx.fp as u64).wrapping_add(32512), 216);
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v14);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v40, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v57 = add_r(v51, v56);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v59 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v61 = lda_u32(add64(v59, splat64(4u64 as u64)), v40);
			v62 = mul_r(v57, v61);
			v64 = cgt_r(v46, v62);
			v65 = bic_r(v40, v64);
			v66 = bsl_r(v65, v62, v46);
			v67 = fla((cx.fp as u64).wrapping_add(7608), 216);
			v68 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 216);
			v69 = ib42a3fa8a922405d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v68);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v71 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v40);
			v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v73, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v81, v82) = (v40, splat(1u32 as u32));
			'l3: loop {
				'b9: {
					v83 = any(&v81);
					if v83 {
						v93 = clt_r(v82, v76);
						v94 = and_r(v81, v93);
						v95 = any(&v94);
						if v95 {
							v99 = bsl_r(v94, mul_r(v82, splat(2u32 as u32)), v82);
							(v81, v82) = (v94, v99);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v85 = mul_r(v69, v82);
				v87 = cgt_r(v66, v85);
				v88 = bic_r(v40, v87);
				v90 = bsl_r(v40, bsl_r(v88, v85, v66), splat(0u32 as u32));
				v79 = v90;
				break 'b4;
			}
		} else {
			v79 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v79;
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

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3b243b5f7b707b4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: u32, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3f6cf1f63849ae0(cx: Cx) {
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
	ie1c93497b91bf333(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia407fd122ba3e7b6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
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
					v41 = ie3a053cb0516126a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i46403865e3e89aa4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ie071c19671407830(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `po_search`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia41dba3862ec4245(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v14: R<1>;
	let mut v19: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v121: bool;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v102: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v201: R<1>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v540: R<1>;
	let mut v545: R<2>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v231: bool;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v233: R<1>;
	let mut v537: R<1>;
	let mut v560: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v562: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v278: bool;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v280: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v590: bool;
	let mut v272: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v592: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v349: bool;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v634: u32;
	let mut v635: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v340: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v636: u64;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v644: R<1>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v649: R<1>;
	let mut v653: R<2>;
	let mut v657: R<1>;
	let mut v660: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v662: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v533: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: u64;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: u64;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v435: R<2>;
	let mut v439: R<2>;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v511: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v526: R<2>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	(v33, v34, v35, v36, v37) = (v6, splat(0u32 as u32), v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v47 = lda_u32(add64(a1, splat64(52u64 as u64)), v33);
				v49 = clt_r(v34, v47);
				v50 = and_r(v33, v49);
				v51 = any(&v50);
				if v51 {
					'b11: {
						v57 = ne64(and_r(shrv64(a2, and_r(lo::<1, 2>(cat_w(v34, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v58 = v57;
						v59 = bic_r(v50, v58);
						v60 = any(&v59);
						if v60 {
							v63 = ifde5800e7c47f73c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v59, a0, a1, v34);
							v65 = bsl_r(v59, ceq_r(v63, R([vdupq_n_u32(0); 1])), v57);
							v68 = v65;
							break 'b11;
						} else {
							v68 = v57;
							break 'b11;
						}
					}
					'b20: {
						v69 = v68;
						v70 = and_r(v50, v69);
						v71 = bic_r(v50, v70);
						v72 = bic_r(v71, v35);
						v73 = any(&v72);
						if v73 {
							v76 = ceq_r(v36, splat(12u32 as u32));
							v77 = and_r(v72, v76);
							v78 = bsl_r(v77, splat(if false { u32::MAX } else { 0 }), v37);
							v79 = orr_r(v35, v77);
							v80 = bic_r(v72, v70);
							v81 = bic_r(v80, v79);
							v82 = any(&v81);
							if v82 {
								v94 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v36), R([vdupq_n_u32(0); 1])));
								sta_u8(v94, v81, and_r(v34, splat(0xff)));
								v98 = bsl_r(v81, add_r(v36, splat(1u32 as u32)), v36);
								(v85, v86, v87) = (v79, v98, v78);
								break 'b20;
							} else {
								(v85, v86, v87) = (v79, v36, v78);
								break 'b20;
							}
						} else {
							(v85, v86, v87) = (v35, v36, v37);
							break 'b20;
						}
					}
					v88 = bic_r(v50, v85);
					v89 = any(&v88);
					if v89 {
						v102 = bsl_r(v88, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34, v35, v36, v37) = (v88, v102, v85, v86, v87);
						continue 'l1;
					} else {
						(v40, v41, v42) = (v85, v86, v87);
						break 'b6;
					}
				} else {
					(v40, v41, v42) = (v35, v36, v37);
					break 'b6;
				}
			} else {
				(v40, v41, v42) = (v35, v36, v37);
				break 'b6;
			}
		}
		'b14: {
			v43 = bic_r(v6, v40);
			v44 = any(&v43);
			if v44 {
				v106 = clt_r(v41, splat(2u32 as u32));
				v107 = and_r(v43, v106);
				v108 = bsl_r(v107, splat(if false { u32::MAX } else { 0 }), v42);
				v109 = orr_r(v40, v107);
				v110 = bic_r(v43, v109);
				v111 = any(&v110);
				if v111 {
					v116 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v41.0[r], vdupq_n_u32(31))))));
					(v119, v120) = (v110, splat(0u32 as u32));
					'l17: loop {
						'b27: {
							v121 = any(&v119);
							if v121 {
								v139 = clt_r(v120, v116);
								v140 = and_r(v119, v139);
								v141 = any(&v140);
								if v141 {
									sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v120)), R([vdupq_n_u32(0); 1]))), v140, splat64(18446744073709551615u64 as u64));
									v149 = bic_r(v140, v109);
									v150 = any(&v149);
									if v150 {
										v154 = bsl_r(v149, add_r(v120, splat(1u32 as u32)), v120);
										(v119, v120) = (v149, v154);
										continue 'l17;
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
						v123 = fla((cx.fp as u64).wrapping_add(10496), 8);
						{ let i = words1(iota(0)); stj_u64(v110, a2, |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v125 = fla((cx.fp as u64).wrapping_add(10752), 8);
						{ let i = words1(iota(0)); stj_u64(v110, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v127 = fla((cx.fp as u64).wrapping_add(11008), 8);
						{ let i = words1(iota(0)); stj_u64(v110, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v129 = ie6e594111283aca2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v110, a0, a1, v123, v125, v127);
						v131 = ceq_r(v129, R([vdupq_n_u32(0); 1]));
						v132 = and_r(v110, v131);
						v133 = bsl_r(v132, splat(if false { u32::MAX } else { 0 }), v108);
						v134 = orr_r(v109, v132);
						v135 = bic_r(v110, v134);
						v136 = any(&v135);
						if v136 {
							v157 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							v158 = i2fc6341965207e20(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v135, a3, a4, v41, v157);
							v160 = add_r(a4, mul_r(splat(24u32 as u32), v158));
							v162 = add64(a3, cat_w(v160, R([vdupq_n_u32(0); 1])));
							v163 = ld64n((cx.fp as u64).wrapping_add(10752) as u64);
							sta_u64(v162, v135, v163);
							v167 = add64(a3, cat_w(add_r(v160, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v168 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
							sta_u64(v167, v135, v168);
							v172 = add64(a3, cat_w(add_r(v160, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v173 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							sta_u64(v172, v135, v173);
							v175 = add_r(a4, splat(98304u32 as u32));
							sta_u32(add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v158)), R([vdupq_n_u32(0); 1]))), v135, splat(4294967295u32 as u32));
							(v183, v184, v185, v186) = (v135, v158, v134, v133);
							'l32: loop {
								'b37: {
									v187 = any(&v183);
									if v187 {
										v195 = clt_r(v184, v116);
										v196 = and_r(v183, v195);
										v197 = any(&v196);
										if v197 {
											'b43: {
												v201 = add_r(a4, mul_r(splat(24u32 as u32), v184));
												v204 = lda_u64(add64(a3, cat_w(v201, R([vdupq_n_u32(0); 1]))), v196);
												v206 = eq64(v204, splat64(18446744073709551615u64 as u64));
												v207 = and_r(v196, v206);
												v208 = bic_r(v196, v207);
												v209 = bic_r(v208, v185);
												v210 = any(&v209);
												if v210 {
													v216 = lda_u64(add64(a3, cat_w(add_r(v201, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v209);
													v220 = lda_u64(add64(a3, cat_w(add_r(v201, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v209);
													(v228, v229, v230) = (v209, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v231 = any(&v228);
															if v231 {
																v236 = clt_r(v229, v41);
																v237 = and_r(v228, v236);
																v238 = any(&v237);
																if v238 {
																	'b62: {
																		v245 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v229), R([vdupq_n_u32(0); 1]))), v237);
																		v246 = v245;
																		v249 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v229.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																		v254 = and_r(v249, eq64(and_r(shrv64(v220, and_r(lo::<1, 2>(cat_w(v245, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v255 = v254;
																		v256 = and_r(v237, v255);
																		v257 = any(&v256);
																		if v257 {
																			v260 = if3996a676f6233c7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v256, a0, a1, v246, v220);
																			v261 = bsl_r(v256, v260, v254);
																			v264 = v261;
																			break 'b62;
																		} else {
																			v264 = v254;
																			break 'b62;
																		}
																	}
																	v265 = v264;
																	v266 = and_r(v237, v265);
																	v267 = bsl_r(v266, splat(if true { u32::MAX } else { 0 }), v230);
																	v268 = bic_r(v237, v185);
																	v269 = any(&v268);
																	if v269 {
																		v272 = bsl_r(v268, add_r(v229, splat(1u32 as u32)), v229);
																		(v228, v229, v230) = (v268, v272, v267);
																		continue 'l42;
																	} else {
																		v233 = v267;
																		break 'b53;
																	}
																} else {
																	v233 = v230;
																	break 'b53;
																}
															} else {
																v233 = v230;
																break 'b53;
															}
														}
														(v275, v276, v277) = (v209, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v278 = any(&v275);
																if v278 {
																	v283 = clt_r(v276, v41);
																	v284 = and_r(v275, v283);
																	v285 = any(&v284);
																	if v285 {
																		'b84: {
																			v292 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v276), R([vdupq_n_u32(0); 1]))), v284);
																			v293 = v292;
																			v296 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v276.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v302 = orr_r(v296, ne64(and_r(shrv64(v220, and_r(lo::<1, 2>(cat_w(v292, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v303 = and_r(v284, v302);
																			v304 = bic_r(v284, v303);
																			v305 = bic_r(v304, v185);
																			v306 = any(&v305);
																			if v306 {
																				'b90: {
																					v309 = v233;
																					v310 = and_r(v305, v309);
																					v311 = any(&v310);
																					if v311 {
																						v318 = if3996a676f6233c7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v310, a0, a1, v293, v220);
																						v320 = bsl_r(v310, ceq_r(v318, R([vdupq_n_u32(0); 1])), v233);
																						v323 = v320;
																						break 'b90;
																					} else {
																						v323 = v233;
																						break 'b90;
																					}
																				}
																				v324 = v323;
																				v325 = and_r(v305, v324);
																				v326 = orr_r(v303, v325);
																				v327 = bic_r(v305, v326);
																				v328 = bic_r(v327, v185);
																				v329 = any(&v328);
																				if v329 {
																					v331 = fla((cx.fp as u64).wrapping_add(13824), 4);
																					v332 = i30311be8ba47c262(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v328, a0, a1, v293, v220, v331);
																					v334 = cne_r(v332, splat(0u32 as u32));
																					v335 = and_r(v328, v334);
																					v336 = bsl_r(v335, splat(if true { u32::MAX } else { 0 }), v277);
																					v314 = v336;
																					break 'b84;
																				} else {
																					v314 = v277;
																					break 'b84;
																				}
																			} else {
																				v314 = v277;
																				break 'b84;
																			}
																		}
																		v315 = bic_r(v284, v185);
																		v316 = any(&v315);
																		if v316 {
																			v340 = bsl_r(v315, add_r(v276, splat(1u32 as u32)), v276);
																			(v275, v276, v277) = (v315, v340, v314);
																			continue 'l58;
																		} else {
																			v280 = v314;
																			break 'b72;
																		}
																	} else {
																		v280 = v277;
																		break 'b72;
																	}
																} else {
																	v280 = v277;
																	break 'b72;
																}
															}
															if v210 {
																(v345, v346, v347, v348) = (v209, splat(0u32 as u32), v185, v186);
																'l85: loop {
																	v349 = any(&v345);
																	if v349 {
																		v352 = clt_r(v346, v41);
																		v353 = and_r(v345, v352);
																		v354 = any(&v353);
																		if v354 {
																			'b108: {
																				v361 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v346), R([vdupq_n_u32(0); 1]))), v353);
																				v362 = v361;
																				v365 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v346.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v366 = cat_w(v361, R([vdupq_n_u32(0); 1]));
																				v371 = orr_r(v365, ne64(and_r(shrv64(v220, and_r(lo::<1, 2>(v366), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v372 = and_r(v353, v371);
																				v373 = bic_r(v353, v372);
																				v374 = bic_r(v373, v347);
																				v375 = any(&v374);
																				if v375 {
																					'b111: {
																						v378 = v233;
																						v379 = and_r(v374, v378);
																						v380 = any(&v379);
																						if v380 {
																							v388 = if3996a676f6233c7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v379, a0, a1, v362, v220);
																							v390 = bsl_r(v379, ceq_r(v388, R([vdupq_n_u32(0); 1])), v233);
																							v393 = v390;
																							break 'b111;
																						} else {
																							v393 = v233;
																							break 'b111;
																						}
																					}
																					v394 = v393;
																					v395 = and_r(v374, v394);
																					v396 = orr_r(v372, v395);
																					v397 = bic_r(v374, v396);
																					v398 = bic_r(v397, v347);
																					v399 = any(&v398);
																					if v399 {
																						'b122: {
																							v401 = v280;
																							v402 = and_r(v398, v401);
																							v403 = any(&v402);
																							if v403 {
																								v406 = fla((cx.fp as u64).wrapping_add(13824), 4);
																								v407 = i30311be8ba47c262(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v402, a0, a1, v362, v220, v406);
																								v409 = bsl_r(v402, ceq_r(v407, splat(0u32 as u32)), v280);
																								v412 = v409;
																								break 'b122;
																							} else {
																								v412 = v280;
																								break 'b122;
																							}
																						}
																						v413 = v412;
																						v414 = and_r(v398, v413);
																						v415 = orr_r(v396, v414);
																						v416 = bic_r(v398, v415);
																						v417 = bic_r(v416, v347);
																						v418 = any(&v417);
																						if v418 {
																							'b127: {
																								v420 = fla((cx.fp as u64).wrapping_add(14080), 48);
																								v421 = fla((cx.fp as u64).wrapping_add(15616), 48);
																								v422 = (l64(a0)[first(&v417) & 7] as u64);
																								v424 = eq64(a0, splat64(v422 as u64));
																								v425 = bic_r(v417, v424);
																								v426 = (l64(a1)[first(&v417) & 7] as u64);
																								v428 = eq64(a1, splat64(v426 as u64));
																								v429 = bic_r(v417, v428);
																								v430 = orr_r(v425, v429);
																								v431 = any(&v430);
																								if v431 {
																									i11d24496ad61f8df(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, a0, a1, v362, v220);
																									v435 = fla((cx.fp as u64).wrapping_add(33280), 48);
																									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(33280), &v417, 48);
																									break 'b127;
																								} else {
																									i4f1d7aff8ba7583a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v422, v426, v362, v220);
																									v439 = fla((cx.fp as u64).wrapping_add(33280), 48);
																									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(33280), &v417, 48);
																									break 'b127;
																								}
																							}
																							cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(15616), &v417, 48);
																							v443 = fla((cx.fp as u64).wrapping_add(14124), 48);
																							v444 = ld_u32(((cx.fp as u64).wrapping_add(14124)) as *const u8, iota(0), 48);
																							v446 = ceq_r(v444, splat(0u32 as u32));
																							v447 = and_r(v417, v446);
																							v448 = bsl_r(v447, splat(if false { u32::MAX } else { 0 }), v348);
																							v449 = orr_r(v347, v447);
																							v450 = bic_r(v417, v415);
																							v451 = bic_r(v450, v449);
																							v452 = any(&v451);
																							if v452 {
																								'b132: {
																									v454 = fla((cx.fp as u64).wrapping_add(17152), 8);
																									v455 = id8ae96e5d06482a4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v451, v420, v204, v216);
																									{ let i = words1(iota(0)); stj_u64(v451, v455, |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v457 = fla((cx.fp as u64).wrapping_add(17408), 8);
																									v458 = fla((cx.fp as u64).wrapping_add(14088), 48);
																									v459 = ld_u64(((cx.fp as u64).wrapping_add(14088)) as *const u8, iota(0), 48);
																									v460 = ge64(splat64(4294967295u64 as u64), v216);
																									v463 = and_r(v460, ge64(splat64(4294967295u64 as u64), v459));
																									v464 = and_r(v451, v463);
																									v466 = shr64(mul64(v216, v459), (16u64 as u32) % 64);
																									v467 = bic_r(v451, v415);
																									v468 = bic_r(v467, v464);
																									v469 = any(&v468);
																									if v469 {
																										v473 = ge64(v216, v459);
																										v474 = bic_r(v468, v473);
																										v475 = bsl_w(v474, v459, v216);
																										v476 = bsl_w(v474, v216, v459);
																										v478 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v468, shr64(v475, (16u64 as u32) % 64), v476);
																										v479 = bsl_w(v468, v478, v466);
																										v482 = v479;
																										break 'b132;
																									} else {
																										v482 = v466;
																										break 'b132;
																									}
																								}
																								{ let i = words1(iota(0)); stj_u64(v451, v482, |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v484 = fla((cx.fp as u64).wrapping_add(17664), 8);
																								{ let i = words1(iota(0)); stj_u64(v451, orr_r(v220, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v366), splat(63)))), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v488 = ie6e594111283aca2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v451, a0, a1, v484, v454, v457);
																								v490 = ceq_r(v488, R([vdupq_n_u32(0); 1]));
																								v491 = and_r(v451, v490);
																								v492 = bsl_r(v491, splat(if false { u32::MAX } else { 0 }), v448);
																								v493 = orr_r(v449, v491);
																								v494 = bic_r(v467, v493);
																								v495 = any(&v494);
																								if v495 {
																									v497 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																									v498 = i2fc6341965207e20(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v494, a3, a4, v41, v497);
																									v500 = add_r(a4, mul_r(splat(24u32 as u32), v498));
																									v501 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																									v503 = add64(a3, cat_w(v500, R([vdupq_n_u32(0); 1])));
																									v504 = lda_u64(v503, v494);
																									v506 = lt64(v501, v504);
																									v507 = and_r(v494, v506);
																									v508 = any(&v507);
																									if v508 {
																										v511 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																										sta_u64(v503, v507, v511);
																										v515 = add64(a3, cat_w(add_r(v500, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																										v516 = ld64n((cx.fp as u64).wrapping_add(17408) as u64);
																										sta_u64(v515, v507, v516);
																										v520 = add64(a3, cat_w(add_r(v500, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																										v521 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																										sta_u64(v520, v507, v521);
																										v526 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v498)), R([vdupq_n_u32(0); 1])));
																										sta_u32(v526, v507, orr_r(v184, R(core::array::from_fn(|r| vshlq_u32(v346.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																										(v383, v384) = (v493, v492);
																										break 'b108;
																									} else {
																										(v383, v384) = (v493, v492);
																										break 'b108;
																									}
																								} else {
																									(v383, v384) = (v493, v492);
																									break 'b108;
																								}
																							} else {
																								(v383, v384) = (v449, v448);
																								break 'b108;
																							}
																						} else {
																							(v383, v384) = (v347, v348);
																							break 'b108;
																						}
																					} else {
																						(v383, v384) = (v347, v348);
																						break 'b108;
																					}
																				} else {
																					(v383, v384) = (v347, v348);
																					break 'b108;
																				}
																			}
																			v385 = bic_r(v353, v383);
																			v386 = any(&v385);
																			if v386 {
																				v533 = bsl_r(v385, add_r(v346, splat(1u32 as u32)), v346);
																				(v345, v346, v347, v348) = (v385, v533, v383, v384);
																				continue 'l85;
																			} else {
																				(v223, v224) = (v383, v384);
																				break 'b43;
																			}
																		} else {
																			(v223, v224) = (v347, v348);
																			break 'b43;
																		}
																	} else {
																		(v223, v224) = (v347, v348);
																		break 'b43;
																	}
																}
															} else {
																(v223, v224) = (v185, v186);
																break 'b43;
															}
														}
													}
												} else {
													(v223, v224) = (v185, v186);
													break 'b43;
												}
											}
											v225 = bic_r(v196, v223);
											v226 = any(&v225);
											if v226 {
												v537 = bsl_r(v225, add_r(v184, splat(1u32 as u32)), v184);
												(v183, v184, v185, v186) = (v225, v537, v223, v224);
												continue 'l32;
											} else {
												(v189, v190) = (v223, v224);
												break 'b37;
											}
										} else {
											(v189, v190) = (v185, v186);
											break 'b37;
										}
									} else {
										(v189, v190) = (v185, v186);
										break 'b37;
									}
								}
								v191 = bic_r(v135, v189);
								v192 = any(&v191);
								if v192 {
									v540 = sub_r(v116, splat(1u32 as u32));
									v545 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v540)), R([vdupq_n_u32(0); 1]))), v191);
									v547 = eq64(v545, splat64(18446744073709551615u64 as u64));
									v548 = and_r(v191, v547);
									v549 = bsl_r(v548, splat(if false { u32::MAX } else { 0 }), v190);
									v550 = orr_r(v189, v548);
									v551 = bic_r(v191, v550);
									v552 = any(&v551);
									if v552 {
										(v557, v558, v559) = (v551, v540, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v560 = any(&v557);
												if v560 {
													v567 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v558)), R([vdupq_n_u32(0); 1])));
													v568 = lda_u32(v567, v557);
													v570 = cne_r(v568, splat(4294967295u32 as u32));
													v571 = and_r(v557, v570);
													v572 = any(&v571);
													if v572 {
														v576 = bsl_r(v571, add_r(v559, splat(1u32 as u32)), v559);
														v577 = bic_r(v571, v550);
														v578 = any(&v577);
														if v578 {
															v581 = lda_u32(v567, v577);
															v583 = bsl_r(v577, and_r(v581, splat(65535u32 as u32)), v558);
															(v557, v558, v559) = (v577, v583, v576);
															continue 'l50;
														} else {
															v562 = v576;
															break 'b61;
														}
													} else {
														v562 = v559;
														break 'b61;
													}
												} else {
													v562 = v559;
													break 'b61;
												}
											}
											(v586, v587, v588, v589) = (v551, v540, v562, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v590 = any(&v586);
													if v590 {
														v597 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v587)), R([vdupq_n_u32(0); 1])));
														v598 = lda_u32(v597, v586);
														v600 = cne_r(v598, splat(4294967295u32 as u32));
														v601 = and_r(v586, v600);
														v602 = any(&v601);
														if v602 {
															v605 = add_r(a4, splat(114688u32 as u32));
															v606 = lda_u32(v597, v601);
															v611 = lda_u8(add64(a3, cat_w(add_r(v605, R(core::array::from_fn(|r| vshlq_u32(v606.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v601);
															v613 = bsl_r(v601, sub_r(v588, splat(1u32 as u32)), v588);
															v615 = lda_u32(add64(a1, splat64(56u64 as u64)), v601);
															sta_u8(add64(a5, cat_w(add_r(add_r(v615, splat(24u32 as u32)), v613), R([vdupq_n_u32(0); 1]))), v601, v611);
															v624 = bsl_w(v601, orr_r(v589, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v611, R([vdupq_n_u32(0); 1]))), splat(63)))), v589);
															v625 = bic_r(v601, v550);
															v626 = any(&v625);
															if v626 {
																v629 = lda_u32(v597, v625);
																v631 = bsl_r(v625, and_r(v629, splat(65535u32 as u32)), v587);
																(v586, v587, v588, v589) = (v625, v631, v613, v624);
																continue 'l67;
															} else {
																v592 = v624;
																break 'b81;
															}
														} else {
															v592 = v589;
															break 'b81;
														}
													} else {
														v592 = v589;
														break 'b81;
													}
												}
												'b96: {
													if v552 {
														(v634, v635) = (0u32, v562);
														'l95: loop {
															'b105: {
																v636 = (v634 as u64);
																v640 = eq64(and_r(shr64(v592, (v636 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v641 = and_r(v551, v640);
																v642 = any(&v641);
																if v642 {
																	v649 = lda_u32(add64(a1, splat64(56u64 as u64)), v641);
																	v653 = add64(a5, cat_w(add_r(add_r(v649, splat(24u32 as u32)), v635), R([vdupq_n_u32(0); 1])));
																	sta_u8(v653, v641, splat(((v634 as u8)) as u32));
																	v657 = bsl_r(v641, add_r(v635, splat(1u32 as u32)), v635);
																	v660 = v657;
																	break 'b105;
																} else {
																	v660 = v635;
																	break 'b105;
																}
															}
															if v552 {
																v662 = v634.wrapping_add(1u32);
																if v552 {
																	if ((v662 < 64u32)) {
																		(v634, v635) = (v662, v660);
																		continue 'l95;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
													} else {
														break 'b96;
													}
												}
												v644 = bsl_r(v551, splat(if true { u32::MAX } else { 0 }), v549);
												v114 = v644;
												break 'b14;
											}
										}
									} else {
										v114 = v549;
										break 'b14;
									}
								} else {
									v114 = v190;
									break 'b14;
								}
							}
						} else {
							v114 = v133;
							break 'b14;
						}
					}
				} else {
					v114 = v108;
					break 'b14;
				}
			} else {
				v114 = v42;
				break 'b14;
			}
		}
		return v114;
	}
}

/// `merge_sort`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia429fa54e21cf34a(cx: Cx) {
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
	idcda6aa9ce12caf3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia444c807fa399949(cx: Cx) {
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
	i843f8448266ebe75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `scan_marked`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia48a00b1911eeab3(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4b67ba38401b892(cx: Cx) {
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
	i5a526fbf5e55147c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4f1a277e2194829(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(82432), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(82432), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(65536), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(65536), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(62464), 64);
		cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v2);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v2, v36);
		v38 = any(&v37);
		if v38 {
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v37);
			v44 = fla((cx.fp as u64).wrapping_add(25600), 216);
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			v46 = fla((cx.fp as u64).wrapping_add(78336), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v48 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v49 = fla((cx.fp as u64).wrapping_add(32512), 216);
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v53 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v54 = add_r(v48, v53);
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v56 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v58 = lda_u32(add64(v56, splat64(4u64 as u64)), v37);
			v59 = mul_r(v54, v58);
			v61 = cgt_r(v43, v59);
			v62 = bic_r(v37, v61);
			v63 = bsl_r(v62, v59, v43);
			v64 = fla((cx.fp as u64).wrapping_add(39424), 216);
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 216);
			v68 = fla((cx.fp as u64).wrapping_add(46336), 480);
			ibc86caf6d0145066(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11, splat64(v29 as u64));
			v70 = fla((cx.fp as u64).wrapping_add(99840), 480);
			cpyb((cx.fp as u64).wrapping_add(46336), (cx.fp as u64).wrapping_add(99840), &v37, 480);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v75 = mul_r(v67, add_r(v73, splat(1u32 as u32)));
			v77 = cgt_r(v63, v75);
			v78 = bic_r(v37, v77);
			v79 = bsl_r(v78, v75, v63);
			v80 = fla((cx.fp as u64).wrapping_add(7608), 216);
			v81 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 216);
			v82 = ib42a3fa8a922405d(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v81);
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v84 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v86 = lda_u32(add64(v84, splat64(4u64 as u64)), v37);
			v87 = mul_r(v82, v86);
			v89 = cgt_r(v79, v87);
			v90 = bic_r(v37, v89);
			v92 = bsl_r(v37, bsl_r(v90, v87, v79), splat(0u32 as u32));
			v95 = v92;
			break 'b3;
		} else {
			v95 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v95;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia51f675b8403b51f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v23: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia523468331e4d1e1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v22: R<1>;
	let mut v48: R<1>;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(a5 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v27, a0, a1, a2);
					v32 = fla((cx.fp as u64).wrapping_add(14080), 80);
					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v27, a0, v31);
					v34 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v27, 80);
					v36 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v27, v32, a2, v15);
					v37 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v27, a3, a4, v15);
					v39 = ne64(v36, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia53a070bf4d850f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
								v142 = ie740f2e3abba91e9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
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

/// `layer_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia54e97cb5e352023(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v4 = fla((cx.fp as u64).wrapping_add(3072), 4);
		v5 = fla((cx.fp as u64).wrapping_add(3328), 4);
		v6 = ia0740f8d9a8d5ac8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, a0, a1, v4, v5);
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = lda_u64(a0, v8);
			v12 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(3072)) as *const u32).add(8 * r))));
			v13 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(3328)) as *const u32).add(8 * r))));
			v14 = i44fc32a4cfecbd75(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, v11, v12, v13, a2);
			v15 = bsl_r(v8, v14, v6);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v6;
			break 'b3;
		}
	}
	return v18;
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia586dd2d7cb7cb0f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = icfdcd876b142068b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = icfdcd876b142068b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	{ let i = words1(v12); stj_u32(v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

