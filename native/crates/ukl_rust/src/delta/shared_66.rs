//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `text_unicode`, called.
pub(super) unsafe extern "C" fn id202cdb59748eb82(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v57: u8;
	let mut v59: bool;
	let mut v62: bool;
	let mut v88: R<2>;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: u8;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: u8;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v50: bool;
	let mut v117: u32;
	let mut v118: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v66: u32;
	let mut v83: u32;
	let mut v130: u32;
	let mut v128: u32;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v69: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v74: u8;
	let mut v76: bool;
	let mut v79: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v57 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v59 = (((v57 as i32)) != (125i64 as i32));
								v62 = v59;
								break 'b10;
							} else {
								v62 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v62 {
								v49 = v34;
								'l17: loop {
									v50 = any(&v1);
									if v50 {
										v66 = v49.wrapping_add(1u32);
										if v50 {
											'b37: {
												v69 = (v66 < v19);
												if v69 {
													v74 = (((v20.wrapping_add(((v66 as u64))) as u64)) as *const u8).read_unaligned();
													v76 = (((v74 as i32)) != (125i64 as i32));
													v79 = v76;
													break 'b37;
												} else {
													v79 = v69;
													break 'b37;
												}
											}
											if v79 {
												v49 = v66;
												continue 'l17;
											} else {
												v52 = v66;
												break 'b18;
											}
										} else {
											v52 = v66;
											break 'b18;
										}
									} else {
										v52 = v49;
										break 'b18;
									}
								}
							} else {
								v52 = v34;
								break 'b18;
							}
						}
						if ((v52 < v19)) {
							v83 = v52.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v52, v83);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v52, v52);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = ib3041a21e8ca5c03(cx, fp.wrapping_add(3584), v1[0], v1[1], v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v88 = splat(4294967295u32 as u32);
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = { let c0: R<4> = splat64(v20 as u64); let c1: R<2> = splat(v38 as u32); let c2: R<2> = splat(v39 as u32); i42e924d422c18ab2(cx, fp.wrapping_add(3584), v1[0], v1[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c2[0], c2[1]) };
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		v44 = ceq_r(v41, splat(4294967295u32 as u32));
		v45 = and_r(v1, v44);
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			'b27: {
				v90 = cge_r(v41, splat(55296u32 as u32));
				v92 = and_r(v90, clt_r(v41, splat(56320u32 as u32)));
				v93 = v40.wrapping_add(1u32);
				v95 = and_r(v92, splat(if ((v93 < v19)) { u32::MAX } else { 0 }));
				v96 = v95;
				v97 = and_r(v46, v96);
				v100 = (((base_on(&v97, (v20.wrapping_add(((v40 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v103 = and_r(v95, splat(if ((((v100 as i32)) == (92i64 as i32))) { u32::MAX } else { 0 }));
				v104 = v103;
				v105 = and_r(v46, v104);
				v108 = (((base_on(&v105, (v20.wrapping_add(((v93 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v112 = and_r(v103, splat(if ((((v108 as i32)) == (117i64 as i32))) { u32::MAX } else { 0 }));
				v113 = and_r(v46, v112);
				v114 = any(&v113);
				if v114 {
					'b30: {
						v117 = v40.wrapping_add(2u32);
						v118 = ib3041a21e8ca5c03(cx, fp.wrapping_add(3584), v113[0], v113[1], v20, v117, v19, 4u32);
						if ((v118 == 4294967295u32)) {
							v130 = 4294967295u32;
							break 'b30;
						} else {
							v128 = ie3e3b10131311281(cx, fp.wrapping_add(3584), v113[0], v113[1], v20, v117, v118);
							v130 = v128;
							break 'b30;
						}
					}
					if ((v130 >= 56320u32)) {
						if ((v130 < 57344u32)) {
							(((a1 as u64)) as *mut u32).write_unaligned(v118);
							v139 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
							v142 = bsl_r(v113, add_r(v139, splat(v130.wrapping_sub(56320u32) as u32)), splat(4294967295u32 as u32));
							v143 = orr_r(v45, v113);
							(v122, v123) = (v143, v142);
							break 'b27;
						} else {
							(v122, v123) = (v45, splat(4294967295u32 as u32));
							break 'b27;
						}
					} else {
						(v122, v123) = (v45, splat(4294967295u32 as u32));
						break 'b27;
					}
				} else {
					(v122, v123) = (v45, splat(4294967295u32 as u32));
					break 'b27;
				}
			}
			v124 = bic_r(v46, v122);
			v125 = any(&v124);
			if v125 {
				v146 = clt_r(v41, splat(55296u32 as u32));
				v147 = cge_r(v41, splat(57344u32 as u32));
				v151 = orr_r(v146, and_r(v147, cle_r(v41, splat(1114111u32 as u32))));
				v152 = bic_r(v124, v151);
				v154 = bsl_r(v124, bsl_r(v152, splat(4294967295u32 as u32), v41), v123);
				v88 = v154;
				break 'b11;
			} else {
				v88 = v123;
				break 'b11;
			}
		} else {
			v88 = splat(4294967295u32 as u32);
			break 'b11;
		}
	}
	return v88;
}

/// `wv_value`, called.
pub(super) unsafe extern "C" fn id21991ac47865c93(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: u32;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v23 = ceq_r(v19, splat(255u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = ceq_r(v19, splat(253u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					v37 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v38 = add_r(splat(4u32 as u32), v17);
					v40 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v40 as u32), a4), v38)));
					v47 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v44), 1);
					v49 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47));
					v52 = ldg_u64_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v30, v49), 1);
					v54 = bsl_w(v30, v52, a2);
					v55 = orr_r(v24, v30);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v24, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v25, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = ceq_r(v19, splat(6u32 as u32));
					v66 = orr_r(v63, ceq_r(v17, splat(255u32 as u32)));
					v67 = bic_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = add_r(splat(4u32 as u32), v17);
						v73 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v73 as u32), a4), v71)));
						v80 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v67, v77), 1);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = i3595bcdda00f82ea(cx, fp.wrapping_add(3072), v60[0], v60[1], a0, a1, a2[0], a2[1], a2[2], a2[3], v19[0], v19[1], v84[0], v84[1], v21[0], v21[1]);
				v86 = bsl_w(v60, v85, v59);
				v34 = v86;
				break 'b5;
			} else {
				v34 = v59;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_xfits`, called.
pub(super) unsafe extern "C" fn id2199850a532331d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v35: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u32;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v19 = false;
		v20 = (l64(a0)[first(&v2) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34) = (v2, 0u32, splat(if v19 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v42 = add64(a0, splat64(176u64 as u64));
						v43 = lda_u64(v42, v31);
						v47 = lda_u32(add64(v43, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
						v49 = clt_r(splat(v32 as u32), v47);
						v50 = and_r(v31, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v57 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))) as u32));
								v58 = lda_u64(v42, v50);
								v61 = lda_u32(add64(v58, cat_w(v57, R([vdupq_n_u32(0); 2]))), v50);
								v63 = ceq_r(v61, splat(3u32 as u32));
								v64 = and_r(v50, v63);
								v65 = bic_r(v50, v63);
								v66 = any(&v64);
								if v66 {
									v69 = add64(a0, splat64(184u64 as u64));
									v70 = lda_u64(v69, v64);
									v71 = { let c0: R<2> = splat(v32 as u32); id9a1881b14a04982(cx, fp.wrapping_add(11264), v64[0], v64[1], a0[0], a0[1], a0[2], a0[3], v70[0], v70[1], v70[2], v70[3], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], c0[0], c0[1]) };
									v72 = lda_u64(v69, v64);
									v73 = lda_u64(v42, v64);
									v77 = lda_u32(add64(v73, cat_w(add_r(v57, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v64);
									v80 = { let c0: R<2> = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)); id9a1881b14a04982(cx, fp.wrapping_add(11264), v64[0], v64[1], a0[0], a0[1], a0[2], a0[3], v72[0], v72[1], v72[2], v72[3], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], c0[0], c0[1]) };
									v82 = ne64(v71, v80);
									v83 = and_r(v64, v82);
									v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v33);
									v85 = orr_r(v34, v83);
									(v88, v89) = (v84, v85);
									break 'b12;
								} else {
									(v88, v89) = (v33, v34);
									break 'b12;
								}
							}
							'b17: {
								v90 = any(&v65);
								if v90 {
									'b18: {
										v92 = i1b5bdcea8ea58757(cx, fp.wrapping_add(11264), v65[0], v65[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v32);
										v93 = v92;
										v94 = and_r(v65, v93);
										v95 = any(&v94);
										if v95 {
											v104 = lda_u64(add64(a0, splat64(184u64 as u64)), v94);
											v105 = { let c0: R<2> = splat(v32 as u32); id9a1881b14a04982(cx, fp.wrapping_add(11264), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], v104[0], v104[1], v104[2], v104[3], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], c0[0], c0[1]) };
											v106 = i9f3174a993f98236(cx, fp.wrapping_add(11264), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v32);
											v108 = bsl_r(v94, ne64(v105, v106), v92);
											v111 = v108;
											break 'b18;
										} else {
											v111 = v92;
											break 'b18;
										}
									}
									v112 = v111;
									v113 = and_r(v65, v112);
									v114 = bsl_r(v113, splat(if false { u32::MAX } else { 0 }), v88);
									v115 = orr_r(v89, v113);
									(v98, v99) = (v115, v114);
									break 'b17;
								} else {
									(v98, v99) = (v89, v88);
									break 'b17;
								}
							}
							v100 = bic_r(v50, v98);
							v101 = any(&v100);
							if v101 {
								v117 = v32.wrapping_add(1u32);
								(v31, v32, v33, v34) = (v100, v117, v99, v98);
								continue 'l3;
							} else {
								(v37, v38) = (v98, v99);
								break 'b9;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b9;
						}
					} else {
						(v37, v38) = (v34, v33);
						break 'b9;
					}
				}
				v39 = bic_r(v2, v37);
				v40 = bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
				v29 = v40;
				break 'b4;
			}
		} else {
			v27 = if82976442d93e4a3(cx, fp.wrapping_add(0), v2[0], v2[1], v20, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1]);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `delta_runs_shape_of`, called.
pub(super) unsafe extern "C" fn id2392b3d14e17849(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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
}

/// `rl_find`, called.
pub(super) unsafe extern "C" fn id283bf94ed8b0df3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v63: u32;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, 0u32, splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(splat(v29 as u32), v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v29).wrapping_add(0u32))) as u64)) as u64)), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, splat(v29 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v63 = v29.wrapping_add(1u32);
									(v28, v29, v30, v31) = (v59, v63, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = i05ad92b8f2721b41(cx, fp.wrapping_add(0), v1[0], v1[1], v10, a1[0], a1[1]);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `merge_passes_items_n`, called.
pub(super) unsafe extern "C" fn id2afc4916c852f07(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i0cabbe0a0052c585(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		v20 = (fp as u64).wrapping_add(29184);
		i155a4e818b410361(cx, fp.wrapping_add(26112), v2[0], v2[1], v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `fx_hi`, called.
pub(super) unsafe extern "C" fn id2ebeb2a956237c6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v55: R<2>;
	'b3: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(8u64 as u64));
			v21 = lda_u64(v20, v0);
			v27 = lda_u32_o(add64(v21, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
			v30 = ceq_r(v29, splat(2u32 as u32));
			v31 = v30;
			v32 = and_r(v0, v31);
			v34 = lda_u32(add64(a0, splat64(44u64 as u64)), v32);
			v36 = and_r(v30, ceq_r(v34, splat(1u32 as u32)));
			v37 = v36;
			v38 = and_r(v0, v37);
			v40 = lda_u32(add64(a0, splat64(40u64 as u64)), v38);
			v43 = and_r(v36, cne_r(v40, splat(0u32 as u32)));
			v44 = and_r(v0, v43);
			v45 = bic_r(v0, v43);
			v46 = lda_u64(v20, v44);
			v51 = lda_u32_o(add64(v46, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v44);
			v53 = sub_r(v27, bsl_r(v45, splat(0u32 as u32), v51));
			v57 = v53;
			break 'b3;
		} else {
			v55 = i737ba284632ba81a(cx, fp.wrapping_add(0), v0[0], v0[1], v14, a1[0], a1[1]);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `anti_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn id31e4ec8f3f35e82(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i78dc8ce5a77a01d4(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `cache_open_open`'s chunk of every lane.
pub(super) unsafe fn id33257b5822e492e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i167c652ca150d279(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_arg`, called.
pub(super) unsafe extern "C" fn id3dbb187212e3ab7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5: i64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v31: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 368);
			v23 = fla((fp as u64).wrapping_add(19968), 368);
			v24 = (fp as u64).wrapping_add(19968);
			v25 = (fp as u64).wrapping_add(63488);
			ife57c07d947a6150(cx, fp.wrapping_add(32768), v0[0], v0[1], a0, v18, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v24.wrapping_sub(v25));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v29 = i691e8341fed40b62(cx, fp.wrapping_add(32768), v0[0], v0[1], v22[0], v22[1], v22[2], v22[3]);
			(v33, v34, v35, v36) = (v0, v29, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = cne_r(v34, splat(4294967295u32 as u32));
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v50 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(2u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(32768), v46[0], v46[1], a0, c0[0], c0[1], v34[0], v34[1], c1[0], c1[1]) };
								v51 = eq64(v50, a3);
								v52 = v51;
								v53 = and_r(v46, v52);
								v54 = any(&v53);
								if v54 {
									v57 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(3u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(32768), v53[0], v53[1], a0, c0[0], c0[1], v34[0], v34[1], c1[0], c1[1]) };
									v59 = bsl_r(v53, eq64(v57, a4), v51);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v51;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = any(&v64);
								if v65 {
									v67 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(4u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(32768), v64[0], v64[1], a0, c0[0], c0[1], v34[0], v34[1], c1[0], c1[1]) };
									v69 = bsl_r(v64, eq64(v67, splat64(a5 as u64)), v62);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v62;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v46, v73);
								v75 = any(&v74);
								if v75 {
									v77 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(5u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(32768), v74[0], v74[1], a0, c0[0], c0[1], v34[0], v34[1], c1[0], c1[1]) };
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v35);
									v80 = orr_r(v36, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v36, v35);
									break 'b18;
								}
							}
							v85 = bic_r(v46, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i691e8341fed40b62(cx, fp.wrapping_add(32768), v85[0], v85[1], v22[0], v22[1], v22[2], v22[3]);
								(v33, v34, v35, v36) = (v85, v88, v84, v83);
								continue 'l4;
							} else {
								(v39, v40) = (v83, v84);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v0, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v31 = v42;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `clif_tape_end_of`, called.
pub(super) unsafe extern "C" fn id452f5a3df6d985e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ia5c343e72bbdea7a(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i5793ec6c16195f48(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `clif_f17_end_of`, called.
pub(super) unsafe extern "C" fn id45a35fb2f7f0725(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i8599eb3062ef839b(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v22 = i6b198edce0723fe2(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], v21[0], v21[1]);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i59de282018d9dde1(cx, fp.wrapping_add(0), v0[0], v0[1], v5, v9, v14, a3[0], a3[1]);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
pub(super) unsafe fn id47520e5dd7ec773(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i1a0528774cb8f677(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `xt_full`, called.
pub(super) unsafe extern "C" fn id4a77e0eef2e5490(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10_0: uint32x4_t, a10_1: uint32x4_t, a11: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a10 = R([a10_0, a10_1]);
	let mut v0: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v24 = fla((fp as u64).wrapping_add(9728), 280);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 280), l64(a0), &v0, 176);
	v26 = add64(v24, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), l64(a4), &v0, 56);
	v28 = fla((fp as u64).wrapping_add(18944), 280);
	v29 = add64(splat64(a11 as u64), v28);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 280), &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `house_probe`'s chunk of every lane.
pub(super) unsafe fn id4b2d0c724d0d92d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i65f81a00cfe1e014(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `replace_group`, called.
pub(super) unsafe extern "C" fn id4d84196a25b03ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6: u64, a7: u64) {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v40: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v41: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v52: bool;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v68: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v86: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v100: R<2>;
	let mut v90: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v92: R<2>;
	let mut v118: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v140: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v147: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v150: u64;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v181: u32;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v228: u32;
	'b3: {
		v3 = k;
		v19 = 0u32;
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v30 = (v21 as u32);
		v31 = (v23 != 0u32);
		if v31 {
			v40 = 0u32;
			break 'b3;
		} else {
			v35 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v37 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v35 < v37)) {
				v40 = v35;
				break 'b3;
			} else {
				v40 = v37;
				break 'b3;
			}
		}
	}
	'b8: {
		v41 = (v25 != 0u32);
		if v41 {
			v47 = v41;
			break 'b8;
		} else {
			v47 = v31;
			break 'b8;
		}
	}
	'b11: {
		if v47 {
			v49 = (v30 != 4294967295u32);
			v52 = v49;
			break 'b11;
		} else {
			v52 = v47;
			break 'b11;
		}
	}
	'b16: {
		if v52 {
			if ((v30 == 4294967295u32)) {
				v57 = 0u32;
				break 'b16;
			} else {
				v60 = (fp as u64).wrapping_add(17664);
				v61 = (fp as u64).wrapping_add(29696);
				i494f3c76fea64db8(cx, fp.wrapping_add(20992), v3[0], v3[1], a0, v30, v60.wrapping_sub(v61));
				v64 = fla((fp as u64).wrapping_add(17664), 80);
				v65 = (l64(v64)[first(&v3) & 7] as u64);
				core::ptr::copy((v65 as u64) as *const u8, (v60 as u64) as *mut u8, 80);
				v68 = (((v60.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v57 = v68;
				break 'b16;
			}
		} else {
			v57 = 0u32;
			break 'b16;
		}
	}
	(v70, v71, v72) = (v3, a4, splat(0u32 as u32));
	'l17: loop {
		'b22: {
			v73 = any(&v70);
			if v73 {
				v76 = clt_r(v71, splat(v57 as u32));
				v77 = and_r(v70, v76);
				v78 = any(&v77);
				if v78 {
					'b27: {
						if v31 {
							v84 = { let c0: R<2> = splat(0u32 as u32); iee3b6166a1fe0054(cx, fp.wrapping_add(19968), v77[0], v77[1], a0, v30, v71[0], v71[1], a2, v27, v23.wrapping_sub(1u32), 0u64, c0[0], c0[1]) };
							v88 = v84;
							break 'b27;
						} else {
							v86 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(0u32 as u32); ie7122e5a450324c6(cx, fp.wrapping_add(19968), v77[0], v77[1], c0[0], c0[1], c0[2], c0[3], v30, v71[0], v71[1], a2, v27, 0u64, c1[0], c1[1]) };
							v88 = v86;
							break 'b27;
						}
					}
					v90 = bsl_r(v77, add_r(v72, v88), v72);
					if v78 {
						v92 = add_r(v71, splat(a5 as u32));
						(v70, v71, v72) = (v77, v92, v90);
						continue 'l17;
					} else {
						(v95, v96, v97) = (v3, a4, v90);
						break 'b22;
					}
				} else {
					(v95, v96, v97) = (v3, a4, v72);
					break 'b22;
				}
			} else {
				(v95, v96, v97) = (v3, a4, v72);
				break 'b22;
			}
		}
		'l22: loop {
			'b30: {
				v98 = any(&v95);
				if v98 {
					v108 = clt_r(v96, splat(v40 as u32));
					v109 = and_r(v95, v108);
					v110 = any(&v109);
					if v110 {
						v113 = { let c0: R<2> = splat(0u32 as u32); i98ac678b5d94d5b0(cx, fp.wrapping_add(11776), v109[0], v109[1], a0, v30, a2, v96[0], v96[1], v27, v29, 0u64, c0[0], c0[1]) };
						v115 = bsl_r(v109, add_r(v97, v113), v97);
						if v110 {
							v118 = add_r(v96, splat(a5 as u32));
							(v95, v96, v97) = (v109, v118, v115);
							continue 'l22;
						} else {
							v100 = v115;
							break 'b30;
						}
					} else {
						v100 = v97;
						break 'b30;
					}
				} else {
					v100 = v97;
					break 'b30;
				}
			}
			'b37: {
				v101 = iff6d1abd5b5387bc(cx, fp.wrapping_add(11776), v3[0], v3[1], v100[0], v100[1], a4[0], a4[1], a5, a6);
				v103 = ceq_r(a4, splat(0u32 as u32));
				v104 = and_r(v3, v103);
				v105 = any(&v104);
				if v105 {
					v121 = a7.wrapping_add(0u64);
					v122 = i4302870f757a2200(cx, fp.wrapping_add(11776), v104[0], v104[1], a3, v101);
					(((v121 as u64)) as *mut u32).write_unaligned(v122);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b41: {
				v128 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v57)) {
					(v131, v132) = (0u32, splat(0u32 as u32));
					'l40: loop {
						'b48: {
							v133 = add_r(splat(v131 as u32), a4);
							v135 = clt_r(v133, splat(v57 as u32));
							v136 = and_r(v3, v135);
							v137 = bic_r(v3, v135);
							v138 = any(&v136);
							if v138 {
								if v31 {
									v161 = id860ef99cfde32be(cx, fp.wrapping_add(19968), v136[0], v136[1], a0, v30, v133[0], v133[1], a2, v27, v23.wrapping_sub(1u32), 0u64, 0u32);
									v147 = v161;
									break 'b48;
								} else {
									v163 = i58223bf31c136034(cx, fp.wrapping_add(19968), v136[0], v136[1], a0, v30, v133[0], v133[1], a2, v27, 0u64, 0u32);
									v147 = v163;
									break 'b48;
								}
							} else {
								v147 = splat(v19 as u32);
								break 'b48;
							}
						}
						'b56: {
							v148 = bsl_r(v137, splat(0u32 as u32), v147);
							v149 = (fp as u64).wrapping_add(10496);
							v150 = (fp as u64).wrapping_add(14848);
							i0a9796d8669cf7eb(cx, fp.wrapping_add(11776), v3[0], v3[1], v148[0], v148[1], a4[0], a4[1], a5, a6, v149.wrapping_sub(v150));
							v153 = cne_r(v148, splat(0u32 as u32));
							v156 = and_r(v153, splat(if ((v128 != 4294967295u32)) { u32::MAX } else { 0 }));
							v157 = and_r(v3, v156);
							v158 = any(&v157);
							if v158 {
								v165 = add_r(splat(v128 as u32), v132);
								v166 = fla((fp as u64).wrapping_add(10496), 8);
								v167 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v168 = add_r(v165, v167);
								if v31 {
									v177 = iee3b6166a1fe0054(cx, fp.wrapping_add(19968), v157[0], v157[1], a0, v30, v133[0], v133[1], a2, v27, v23.wrapping_sub(1u32), a3, v168[0], v168[1]);
									break 'b56;
								} else {
									v179 = { let c0: R<4> = splat64(a0 as u64); ie7122e5a450324c6(cx, fp.wrapping_add(19968), v157[0], v157[1], c0[0], c0[1], c0[2], c0[3], v30, v133[0], v133[1], a2, v27, a3, v168[0], v168[1]) };
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						v171 = fla((fp as u64).wrapping_add(10500), 8);
						v172 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v173 = add_r(v132, v172);
						v174 = any(&v3);
						if v174 {
							v181 = v131.wrapping_add(a5);
							if v174 {
								if ((v181 < v57)) {
									(v131, v132) = (v181, v173);
									continue 'l40;
								} else {
									v140 = v173;
									break 'b41;
								}
							} else {
								v140 = v173;
								break 'b41;
							}
						} else {
							v140 = v173;
							break 'b41;
						}
					}
				} else {
					v140 = splat(0u32 as u32);
					break 'b41;
				}
			}
			if ((0u32 < v40)) {
				(v189, v190) = (0u32, v140);
				'l49: loop {
					'b57: {
						v191 = add_r(splat(v189 as u32), a4);
						v193 = clt_r(v191, splat(v40 as u32));
						v194 = and_r(v3, v193);
						v195 = bic_r(v3, v193);
						v196 = any(&v194);
						if v196 {
							v200 = i02ee19e9d4b3e66c(cx, fp.wrapping_add(11776), v194[0], v194[1], a0, v30, a2, v191[0], v191[1], v27, v29, 0u64, 0u32);
							v203 = v200;
							break 'b57;
						} else {
							v203 = splat(v19 as u32);
							break 'b57;
						}
					}
					'b64: {
						v204 = bsl_r(v195, splat(0u32 as u32), v203);
						v205 = (fp as u64).wrapping_add(10496);
						v206 = (fp as u64).wrapping_add(14848);
						i0a9796d8669cf7eb(cx, fp.wrapping_add(11776), v3[0], v3[1], v204[0], v204[1], a4[0], a4[1], a5, a6, v205.wrapping_sub(v206));
						v209 = cne_r(v204, splat(0u32 as u32));
						v212 = and_r(v209, splat(if ((v128 != 4294967295u32)) { u32::MAX } else { 0 }));
						v213 = and_r(v3, v212);
						v214 = any(&v213);
						if v214 {
							v216 = add_r(splat(v128 as u32), v190);
							v217 = fla((fp as u64).wrapping_add(10496), 8);
							v218 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
							v220 = { let c0: R<2> = add_r(v216, v218); i98ac678b5d94d5b0(cx, fp.wrapping_add(11776), v213[0], v213[1], a0, v30, a2, v191[0], v191[1], v27, v29, a3, c0[0], c0[1]) };
							break 'b64;
						} else {
							break 'b64;
						}
					}
					v223 = fla((fp as u64).wrapping_add(10500), 8);
					v224 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
					v225 = add_r(v190, v224);
					v226 = any(&v3);
					if v226 {
						v228 = v189.wrapping_add(a5);
						if v226 {
							if ((v228 < v40)) {
								(v189, v190) = (v228, v225);
								continue 'l49;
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
		}
	}
}

/// `desc_row`, called.
pub(super) unsafe extern "C" fn id50c234cb2282c2c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = ia5157e207aa9b7e0(cx, fp.wrapping_add(0), v2[0], v2[1], v9, a1[0], a1[1]);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_head_key`, called.
pub(super) unsafe extern "C" fn id50f8cbb00c911be(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a9_2: uint32x4_t, a9_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1, a9_2, a9_3]);
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	v0 = k;
	v18 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = icb5637449d63244d(cx, fp.wrapping_add(10752), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a8[0], a8[1], v21);
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `k0_doc`, called.
pub(super) unsafe extern "C" fn id53619f83ba2fc65(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: R<4>;
	let mut v48: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: R<4>;
	'b3: {
		v0 = k;
		v14 = mul_r(splat(8u32 as u32), a3);
		v20 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v22 = { let c0: R<2> = (lo::<2, 4>(v20)); i6da35f13e2c95b6a(cx, fp.wrapping_add(17920), v0[0], v0[1], a0, c0[0], c0[1]) };
		v28 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v34 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v36 = { let c0: R<2> = (lo::<2, 4>(v34)); i6da35f13e2c95b6a(cx, fp.wrapping_add(17920), v0[0], v0[1], a0, c0[0], c0[1]) };
		v42 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v48 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v54 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v56 = { let c0: R<2> = (lo::<2, 4>(v54)); i6da35f13e2c95b6a(cx, fp.wrapping_add(17920), v0[0], v0[1], a0, c0[0], c0[1]) };
		v57 = fla((fp as u64).wrapping_add(6400), 176);
		v58 = (l64(v22)[first(&v0) & 7] as u64);
		v60 = eq64(v22, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v36)[first(&v0) & 7] as u64);
		v64 = eq64(v36, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v56)[first(&v0) & 7] as u64);
		v69 = eq64(v56, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = any(&v71);
		if v72 {
			v74 = (fp as u64).wrapping_add(6400);
			v75 = (fp as u64).wrapping_add(25600);
			{ let c0: R<4> = splat64(a2 as u64); i5b77f2f16dce62bf(cx, fp.wrapping_add(17920), v0[0], v0[1], v22[0], v22[1], v22[2], v22[3], v28[0], v28[1], v28[2], v28[3], v36[0], v36[1], v36[2], v36[3], v42[0], v42[1], v42[2], v42[3], v48[0], v48[1], v48[2], v48[3], v56[0], v56[1], v56[2], v56[3], c0[0], c0[1], c0[2], c0[3], v74.wrapping_sub(v75)) };
			break 'b3;
		} else {
			v79 = (fp as u64).wrapping_add(6400);
			v80 = (fp as u64).wrapping_add(25600);
			iaa6dddd6ad7f4fbf(cx, fp.wrapping_add(17920), v0[0], v0[1], v58, v28[0], v28[1], v28[2], v28[3], v62, v42[0], v42[1], v42[2], v42[3], v48[0], v48[1], v48[2], v48[3], v67, a2, v79.wrapping_sub(v80));
			break 'b3;
		}
	}
	v84 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 176);
	return ;
}

/// `merge_open_inner`, called.
pub(super) unsafe extern "C" fn id56af870f9f80d72(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v123: R<2>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: bool;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<4>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v209: bool;
	let mut v206: u32;
	let mut v207: bool;
	let mut v212: R<4>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v231: R<4>;
	let mut v232: u64;
	let mut v233: u64;
	v8 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(94208);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(77312), v8[0], v8[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v8) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(77312), v8[0], v8[1], a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(77312), v8[0], v8[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v8, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words2(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			'b16: {
				v126 = fla((fp as u64).wrapping_add(20992), 216);
				v127 = (fp as u64).wrapping_add(20992);
				v128 = (fp as u64).wrapping_add(97280);
				i16f2f9b1bb968194(cx, fp.wrapping_add(77312), v8[0], v8[1], v56, v71, v74, false, v127.wrapping_sub(v128));
				v132 = ld_u64(((fp as u64).wrapping_add(20992).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = v71.wrapping_add(4u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = ifb64803d849ff25c(cx, fp.wrapping_add(77312), v8[0], v8[1], v56, v136);
				v138 = (fp as u64).wrapping_add(34816);
				v139 = (fp as u64).wrapping_add(80384);
				iee0448bf5190c878(cx, fp.wrapping_add(77312), v8[0], v8[1], v137, v134[0], v134[1], v138.wrapping_sub(v139));
				v142 = (((v135 as u64)) as *const u32).read_unaligned();
				v143 = ifb64803d849ff25c(cx, fp.wrapping_add(77312), v8[0], v8[1], v56, v142);
				v144 = fla((fp as u64).wrapping_add(34816), 64);
				i87363f313dafb780(cx, fp.wrapping_add(77312), v8[0], v8[1], v144[0], v144[1], v144[2], v144[3], a30[0], a30[1], a31, a27);
				v146 = cne_r(a30, splat(0u32 as u32));
				v147 = v146;
				v148 = bic_r(v8, v147);
				v149 = any(&v148);
				if v149 {
					v151 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v148, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					v154 = (((fp as u64).wrapping_add(77312).wrapping_add(first(&v148) as u64 * 64)) as *const u64).read_unaligned();
					v156 = (((v154.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v158 = bsl_r(v148, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), v146);
					v161 = v158;
					break 'b16;
				} else {
					v161 = v146;
					break 'b16;
				}
			}
			v162 = v161;
			v163 = and_r(v8, v162);
			v164 = bic_r(v8, v163);
			v165 = any(&v164);
			if v165 {
				v168 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v169 = ifb64803d849ff25c(cx, fp.wrapping_add(77312), v164[0], v164[1], v56, v168);
				v171 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v172 = v143.wrapping_add(432u64);
				v173 = (((fp as u64).wrapping_add(20992).wrapping_add(192u64).wrapping_add(first(&v164) as u64 * 216)) as *const u64).read_unaligned();
				v174 = if53b803fc82be3d1(cx, fp.wrapping_add(77312), v164[0], v164[1], v173, v169, v171, v172);
				if ((!v174)) {
					v178 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v164, 64);
					v180 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v180, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v164); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					return ;
				} else {
					if v165 {
						'b25: {
							v186 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v187 = ifb64803d849ff25c(cx, fp.wrapping_add(77312), v164[0], v164[1], v56, v186);
							v188 = fla((fp as u64).wrapping_add(77312), 64);
							cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v164, 64);
							v190 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
							v192 = lda_u32_o(add64(v190, splat64(4u64 as u64)), v164);
							v193 = (fp as u64).wrapping_add(39168);
							v194 = (fp as u64).wrapping_add(103424);
							{ let c0: R<4> = splat64(v187 as u64); icaaadf0a52ad57b8(cx, fp.wrapping_add(77312), v164[0], v164[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v192[0], v192[1], v193.wrapping_sub(v194)) };
							v197 = fla((fp as u64).wrapping_add(39168), 104);
							ifaa25a85f9fe3056(cx, fp.wrapping_add(77312), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], v144[0], v144[1], v144[2], v144[3], v143, v197[0], v197[1], v197[2], v197[3], 2u32, v82);
							v199 = v82.wrapping_add(360u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = (v200 != 0u32);
							if v201 {
								v209 = v201;
								break 'b25;
							} else {
								v206 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v207 = (v206 != 0u32);
								v209 = v207;
								break 'b25;
							}
						}
						'b28: {
							if ((!v209)) {
								v212 = fla((fp as u64).wrapping_add(45824), 480);
								v213 = (fp as u64).wrapping_add(45824);
								v214 = (fp as u64).wrapping_add(114688);
								{ let c0: R<4> = splat64(v143 as u64); i92bbccf4e2a84c79(cx, fp.wrapping_add(77312), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], c0[0], c0[1], c0[2], c0[3], v213.wrapping_sub(v214)) };
								i74ec1c1418fe78dc(cx, fp.wrapping_add(77312), v164[0], v164[1], v143, v212[0], v212[1], v212[2], v212[3], v82);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v220 = (((v199 as u64)) as *const u32).read_unaligned();
							v221 = (v220 != 0u32);
							if v221 {
								v228 = v221;
								break 'b31;
							} else {
								v225 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								v228 = v226;
								break 'b31;
							}
						}
						if ((!v228)) {
							v231 = fla((fp as u64).wrapping_add(61184), 480);
							v232 = (fp as u64).wrapping_add(61184);
							v233 = (fp as u64).wrapping_add(114688);
							{ let c0: R<4> = splat64(v143 as u64); i92bbccf4e2a84c79(cx, fp.wrapping_add(77312), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], c0[0], c0[1], c0[2], c0[3], v232.wrapping_sub(v233)) };
							ic1bf24b2e8868c15(cx, fp.wrapping_add(77312), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], v143, v231[0], v231[1], v231[2], v231[3], v82);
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
		}
	}
}

/// `phase_segments`, called.
pub(super) unsafe extern "C" fn id598f3a559322481(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v136: R<2>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32_o(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32_o(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32_o(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v29);
			v45 = i99616313cf067aa1(cx, fp.wrapping_add(10752), v29[0], v29[1], a0[0], a0[1], a0[2], a0[3], v38[0], v38[1], v44[0], v44[1]);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32_o(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(212u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v94);
									v115 = i99616313cf067aa1(cx, fp.wrapping_add(10752), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], v108[0], v108[1], v114[0], v114[1]);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v100);
						v129 = i85d470a8f11a9674(cx, fp.wrapping_add(10752), v100[0], v100[1], a0[0], a0[1], a0[2], a0[3], v128[0], v128[1]);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v136 = add_r(v72, splat(1u32 as u32));
							(v71, v72, v73) = (v132, v136, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v139 = lda_u64(a1, v81);
					{ let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v144 = lda_u64(a1, v66);
			v146 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v150 = add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2])));
			v151 = v77;
			v152 = bic_r(v66, v151);
			v153 = v78;
			v154 = bic_r(v152, v153);
			sta_u32_o(v150, v66, bsl_r(v152, bsl_r(v154, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `k0_index_for`, called.
pub(super) unsafe extern "C" fn id59983f382817166(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `ic_run_start`, called.
pub(super) unsafe extern "C" fn id5b1fcff769c4248(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v7: R<2>;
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
				v23 = i729336f92c7873b8(cx, fp.wrapping_add(1536), v7[0], v7[1], a0);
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

