//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_rule_row`, called.
pub(super) unsafe extern "C" fn i0f3684e343706a13(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v46: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			'b8: {
				v13 = add64(a0, splat64(176u64 as u64));
				v14 = lda_u32(v13, v0);
				v15 = ceq_r(v14, splat(4294967295u32 as u32));
				v16 = v15;
				v17 = bic_r(v0, v16);
				v18 = any(&v17);
				if v18 {
					'b11: {
						v24 = lda_u32(v13, v17);
						v26 = ceq_r(v24, splat(4294967295u32 as u32));
						v27 = bic_r(v17, v26);
						v28 = any(&v27);
						if v28 {
							'b14: {
								v36 = fla((fp as u64).wrapping_add(13568), 80);
								v37 = (l64(a0)[first(&v27) & 7] as u64);
								v39 = eq64(a0, splat64(v37 as u64));
								v40 = bic_r(v27, v39);
								v41 = any(&v40);
								if v41 {
									v48 = (fp as u64).wrapping_add(13568);
									v49 = (fp as u64).wrapping_add(25600);
									i6098d306b71ec322(cx, fp.wrapping_add(16896), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1], v48.wrapping_sub(v49));
									break 'b14;
								} else {
									v53 = (fp as u64).wrapping_add(13568);
									v54 = (fp as u64).wrapping_add(25600);
									i0cbfdec812daf0ed(cx, fp.wrapping_add(16896), v27[0], v27[1], v37, v24[0], v24[1], v53.wrapping_sub(v54));
									break 'b14;
								}
							}
							v59 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v60 = bsl_r(v27, v59, splat(0u32 as u32));
							v44 = v60;
							break 'b11;
						} else {
							v44 = splat(0u32 as u32);
							break 'b11;
						}
					}
					v46 = bsl_r(v17, cge_r(a1, v44), v15);
					v31 = v46;
					break 'b8;
				} else {
					v31 = v15;
					break 'b8;
				}
			}
			'b15: {
				v32 = v31;
				v33 = bic_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v62 = lda_u32(v13, v33);
					v63 = i941aa7cf90b2bc34(cx, fp.wrapping_add(7680), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], v62[0], v62[1], a1[0], a1[1]);
					v65 = bsl_r(v33, ceq_r(v63, R([vdupq_n_u32(0); 2])), v31);
					v68 = v65;
					break 'b15;
				} else {
					v68 = v31;
					break 'b15;
				}
			}
			v69 = v68;
			v70 = and_r(v0, v69);
			v71 = bic_r(v0, v70);
			v72 = bsl_r(v71, a1, splat(4294967295u32 as u32));
			v22 = v72;
			break 'b5;
		} else {
			v20 = i5839ac5f01fbf431(cx, fp.wrapping_add(0), v0[0], v0[1], v7, a1[0], a1[1]);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `ch_fn_pattern`, called.
pub(super) unsafe extern "C" fn i0f377fce481fa2cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		v162 = fla((fp as u64).wrapping_add(0), 4);
		v163 = (fp as u64).wrapping_add(0);
		v164 = a5.wrapping_sub(v163);
		v165 = add64(v162, splat64(v164 as u64));
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = if628269b5d873025(cx, fp.wrapping_add(4096), v20[0], v20[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v23[0], v23[1]);
			{ let v = v24; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v20, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v38 = if5cd3c2433ed993b(cx, fp.wrapping_add(4096), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], v37[0], v37[1]);
				v40 = sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 2]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `rel_open`, called.
pub(super) unsafe extern "C" fn i0f3c484dc60e0b45(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v48: R<2>;
	let mut v52: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v94: u32;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v113: R<2>;
	let mut v119: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v121: R<2>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = { let c0: R<2> = mul_r(splat(16u32 as u32), v28); i4ea2373f728da1bc(cx, fp.wrapping_add(4096), v4[0], v4[1], a1, a2, c0[0], c0[1], 8u32) };
		v36 = 120u32.wrapping_mul(v33);
		v37 = ia93618731c43fd51(cx, fp.wrapping_add(4096), v4[0], v4[1], a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words2(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words2(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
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
				'b27: {
					{ let c0: R<2> = add_r(a3, splat(120u32 as u32)); i0742a80cc31d8fe5(cx, fp.wrapping_add(4096), v43[0], v43[1], a0, c0[0], c0[1], v35[0], v35[1], v24[0], v24[1], 8u32) };
					{ let c0: R<2> = add_r(a3, splat(112u32 as u32)); ic1ec581939c71b51(cx, fp.wrapping_add(4096), v43[0], v43[1], a0, c0[0], c0[1], v37[0], v37[1], v33, 8u32) };
					if a5 {
						v103 = { let c0: R<2> = mul_r(splat(8u32 as u32), v28); i4ea2373f728da1bc(cx, fp.wrapping_add(4096), v43[0], v43[1], a1, a2, c0[0], c0[1], 8u32) };
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words2(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v121 = add_r(a3, splat(216u32 as u32));
								{ let c0: R<2> = mul_r(splat(8u32 as u32), v24); i0742a80cc31d8fe5(cx, fp.wrapping_add(4096), v108[0], v108[1], a0, v121[0], v121[1], v103[0], v103[1], c0[0], c0[1], 1u32) };
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `clif_rows_at`, called.
pub(super) unsafe extern "C" fn i0f9bb4759789fb19(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = { let c0: R<2> = add_r(v22, splat(a3.wrapping_mul(776u32) as u32)); i5932b3610e6af81a(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, c0[0], c0[1], v12[0], v12[1], a2[0], a2[1]) };
	return v25;
}

/// `atoms_end`, called.
pub(super) unsafe extern "C" fn i0fdf9f1f29314314(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v20: u32;
	let mut v25: u32;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v20 = (v14.wrapping_add(v17.wrapping_mul((8i64 as i32))) as u32);
	v25 = (((v8.wrapping_add(((v20.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `wave_gate_pick_inner`, called.
pub(super) unsafe extern "C" fn i101a72753260b9e2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v134: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(41472);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(24576), v7[0], v7[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(24576), v7[0], v7[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24576), v7[0], v7[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v7, v101);
			v103 = bic_r(v7, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v108 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v103[0], v103[1], v53, v107);
				v110 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v111 = (((v71 as u64)) as *const u32).read_unaligned();
				v112 = (fp as u64).wrapping_add(19968);
				v113 = (fp as u64).wrapping_add(28160);
				i03e130c56ffe4eeb(cx, fp.wrapping_add(24576), v103[0], v103[1], v68, v108, 0u64, 2u32, v110, v111, 0u64, v112.wrapping_sub(v113));
				v116 = fla((fp as u64).wrapping_add(19968), 56);
				v117 = (l64(v116)[first(&v103) & 7] as u64);
				core::ptr::copy((v117 as u64) as *const u8, (v112 as u64) as *mut u8, 56);
				v119 = i64a683c0bfef4bdd(cx, fp.wrapping_add(24576), v103[0], v103[1], v112, v94[0], v94[1]);
				v121 = ceq_r(v119, R([vdupq_n_u32(0); 2]));
				v122 = and_r(v103, v121);
				v123 = orr_r(v102, v122);
				v124 = bic_r(v103, v123);
				v125 = any(&v124);
				if v125 {
					v129 = (((v68.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v124[0], v124[1], v53, v129);
					v132 = { let b = bits(&v124); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					v134 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v132));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v134, 1, v124, v94);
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

/// `k0_doc`, called.
pub(super) unsafe extern "C" fn i103f8cc6016f4096(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v62: u64;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = ifb64803d849ff25c(cx, fp.wrapping_add(17920), v0[0], v0[1], a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = ifb64803d849ff25c(cx, fp.wrapping_add(17920), v0[0], v0[1], a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = ifb64803d849ff25c(cx, fp.wrapping_add(17920), v0[0], v0[1], a0, ((v54 as u32)));
	v57 = (fp as u64).wrapping_add(6400);
	v58 = (fp as u64).wrapping_add(25600);
	i4603ee9da051a32b(cx, fp.wrapping_add(17920), v0[0], v0[1], v22, v28, v36, v42, v48, v56, a2, v57.wrapping_sub(v58));
	v61 = (fp as u64).wrapping_add(12288);
	v62 = a4.wrapping_add(v61);
	core::ptr::copy((v57 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	return ;
}

/// `consolidate_count_inner`, called.
pub(super) unsafe extern "C" fn i1081d6454ce2c389(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v5: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: R<2>;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v124: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: u32;
	let mut v183: u32;
	let mut v184: bool;
	let mut v187: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v202: u32;
	v5 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(57856);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(40960), v5[0], v5[1], v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(8704), 176);
	v62 = (l64(v61)[first(&v5) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(40960), v5[0], v5[1], a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(40960), v5[0], v5[1], v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words2(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			v127 = fla((fp as u64).wrapping_add(27904), 216);
			v128 = (fp as u64).wrapping_add(27904);
			v129 = (fp as u64).wrapping_add(60928);
			i5eb1e57870d622e9(cx, fp.wrapping_add(40960), v5[0], v5[1], v57, v72, v75, true, v128.wrapping_sub(v129));
			v133 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v134 = v72.wrapping_add(4u64);
			v135 = (((v134 as u64)) as *const u32).read_unaligned();
			v136 = ifb64803d849ff25c(cx, fp.wrapping_add(40960), v5[0], v5[1], v57, v135);
			v137 = fla((fp as u64).wrapping_add(36864), 64);
			v138 = (fp as u64).wrapping_add(36864);
			v139 = (fp as u64).wrapping_add(44032);
			i7489e3539928ab5c(cx, fp.wrapping_add(40960), v5[0], v5[1], v136, v133[0], v133[1], v138.wrapping_sub(v139));
			v143 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v145 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v147 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v149 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v150 = (((v134 as u64)) as *const u32).read_unaligned();
			v151 = ifb64803d849ff25c(cx, fp.wrapping_add(40960), v5[0], v5[1], v57, v150);
			(v153, v154, v155) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v158 = add_r(splat(v84.wrapping_mul(64u32).wrapping_add(v153) as u32), a30);
					v160 = clt_r(add_r(splat(v153 as u32), a30), splat(64u32 as u32));
					v163 = and_r(v160, clt_r(v158, v133));
					v164 = and_r(v5, v163);
					v165 = bic_r(v5, v163);
					v170 = lda_u32(add64(v143, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v158)), R([vdupq_n_u32(0); 2]))), v164);
					v171 = bsl_r(v165, splat((0i64 as i32) as u32), v170);
					v173 = cne_r(v171, splat((0i64 as i32) as u32));
					v174 = bic_r(v5, v173);
					v176 = { let c0: R<2> = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32)); ie37235c5b47f07a6(cx, fp.wrapping_add(40960), v5[0], v5[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
					v177 = v154.wrapping_add(v176);
					v179 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v171.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v180 = bic_r(v5, v179);
					v182 = { let c0: R<2> = bsl_r(v180, splat(0u32 as u32), splat(1u32 as u32)); ie37235c5b47f07a6(cx, fp.wrapping_add(40960), v5[0], v5[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
					v183 = v155.wrapping_add(v182);
					v184 = any(&v5);
					if v184 {
						v187 = v153.wrapping_add(a31);
						if v184 {
							if ((v187 < 64u32)) {
								(v153, v154, v155) = (v187, v177, v183);
								continue 'l14;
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
				if v88 {
					v195 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v87) as u64 * 64)) as *const u64).read_unaligned();
					v196 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v87) as u64 * 64)) as *const u32).read_unaligned();
					v197 = 4u32.wrapping_mul(v84);
					(((v195.wrapping_add(((v196.wrapping_add(v197) as u64))) as u64)) as *mut u32).write_unaligned(v177);
					v202 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v87) as u64 * 64)) as *const u32).read_unaligned();
					(((v195.wrapping_add(((v202.wrapping_add(v197) as u64))) as u64)) as *mut u32).write_unaligned(v183);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `delta_group_scan`, called.
pub(super) unsafe extern "C" fn i10a177d4254f7fb8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v30: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: bool;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = (fp as u64).wrapping_add(2560);
					v25 = (fp as u64).wrapping_add(6656);
					i7f14204c8602f79f(cx, fp.wrapping_add(3584), v0[0], v0[1], v23[0], v23[1], a3[0], a3[1], a4, a5, v24.wrapping_sub(v25));
					v28 = any(&v16);
					if v28 {
						v34 = fla((fp as u64).wrapping_add(2560), 8);
						v35 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words2(v19); stj_u32(v16, add_r(v12, v35), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v40 = fla((fp as u64).wrapping_add(2564), 8);
				v41 = ld_u32(((fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v42 = add_r(v12, v41);
				v43 = any(&v0);
				if v43 {
					v45 = v11.wrapping_add(a4);
					if v43 {
						if ((v45 < a2)) {
							(v11, v12) = (v45, v42);
							continue 'l3;
						} else {
							v30 = v42;
							break 'b4;
						}
					} else {
						v30 = v42;
						break 'b4;
					}
				} else {
					v30 = v42;
					break 'b4;
				}
			}
		} else {
			v30 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v30;
}

/// `k0_pass_header_items`'s chunk of every lane.
pub(super) unsafe fn i10b827e5aa1aa821(cx: Cx) {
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
	i0764c56cfb699cb1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_px_code`, called.
pub(super) unsafe extern "C" fn i10f4eae1acf821d5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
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
		v20 = id04ed3da5aad9786(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a3);
		v21 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, v20, a4);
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
							v57 = i493c5b8bad199850(cx, fp.wrapping_add(3072), v1[0], v1[1], a1, v56);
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
											v90 = ied535ed4be035a85(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, v21);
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

/// `packed_get`, called.
pub(super) unsafe extern "C" fn i10fd553636361bce(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i57b0c8c4a34f60d0(cx, fp.wrapping_add(2560), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = i01b6dd993b2d08c3(cx, fp.wrapping_add(2560), v23[0], v23[1], v18[0], v18[1], v18[2], v18[3], a1[0], a1[1]);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = { let c0: R<2> = splat(0u32 as u32); i57b0c8c4a34f60d0(cx, fp.wrapping_add(2560), v35[0], v35[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
				v39 = i01b6dd993b2d08c3(cx, fp.wrapping_add(2560), v35[0], v35[1], v38[0], v38[1], v38[2], v38[3], a1[0], a1[1]);
				v41 = { let c0: R<4> = add64(v18, splat64(8u64 as u64)); i9d95321c1ed2d317(cx, fp.wrapping_add(2560), v35[0], v35[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1]) };
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = { let c0: R<4> = add64(v18, splat64(72u64 as u64)); i9d95321c1ed2d317(cx, fp.wrapping_add(2560), v50[0], v50[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1]) };
					v56 = cat_w(v43, R([vdupq_n_u32(0); 2]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<2, 4>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<2, 4>(cat_w(v43, R([vdupq_n_u32(0); 2]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = ia6a05e61aac27a8e(cx, fp.wrapping_add(0), v5[0], v5[1], v12, a1[0], a1[1], a2[0], a2[1]);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `k0_pass_place_inner`, called.
pub(super) unsafe extern "C" fn i1143092b0deb44b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v9: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v187: u64;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v143: i64;
	let mut v148: u32;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v155: u32;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v166: R<4>;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: R<2>;
	let mut v179: u32;
	v9 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(53760);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(36864), v9[0], v9[1], v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v9) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(36864), v9[0], v9[1], a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(36864), v9[0], v9[1], v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v9, v105);
			v107 = bic_r(v9, v106);
			v108 = any(&v107);
			if v108 {
				'b13: {
					v110 = fla((fp as u64).wrapping_add(29696), 4);
					{ let p = ((fp as u64).wrapping_add(29696)) as *mut u32; let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v107.0[r], v.0[r], o)); } }
					v112 = fla((fp as u64).wrapping_add(19968), 296);
					v113 = fla((fp as u64).wrapping_add(29440), 4);
					v187 = (fp as u64).wrapping_add(29440);
					v114 = { let c0: R<4> = splat64(v57 as u64); i6f96822863796fa9(cx, fp.wrapping_add(36864), v107[0], v107[1], c0[0], c0[1], c0[2], c0[3], v72, v75, v98[0], v98[1], v112[0], v112[1], v112[2], v112[3], v187) };
					v116 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(36864), v107[0], v107[1], v57, v116);
					v118 = (fp as u64).wrapping_add(36864);
					core::ptr::copy((v57 as u64) as *const u8, (v118 as u64) as *mut u8, 176);
					v120 = (((v75 as u64)) as *const u64).read_unaligned();
					v122 = ifb64803d849ff25c(cx, fp.wrapping_add(43520), v107[0], v107[1], v118, ((v120 as u32)));
					v124 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v125 = ifb64803d849ff25c(cx, fp.wrapping_add(36864), v107[0], v107[1], v57, v124);
					v127 = (((v122.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v128 = (v127 as u32);
					v129 = fla((fp as u64).wrapping_add(31232), 152);
					zrob((fp as u64).wrapping_add(31232), &v107, 152);
					zro(at((fp as u64).wrapping_add(31232), iota(0), 152), &v107, 36);
					stj_u32(v107, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(j as u64 * 152)) as *mut u8);
					v133 = fla((fp as u64).wrapping_add(31268), 152);
					zro(at((fp as u64).wrapping_add(31268), iota(0), 152), &v107, 36);
					stj_u32(v107, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31268)).wrapping_add(j as u64 * 152)) as *mut u8);
					v136 = fla((fp as u64).wrapping_add(31304), 152);
					zro(at((fp as u64).wrapping_add(31304), iota(0), 152), &v107, 72);
					stj_u64(v107, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(31304)).wrapping_add(j as u64 * 152)) as *mut u8);
					v139 = fla((fp as u64).wrapping_add(31376), 152);
					stj_u8(v107, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(31376)).wrapping_add(j as u64 * 152)) as *mut u8);
					v141 = fla((fp as u64).wrapping_add(31380), 152);
					v143 = (((v75.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
					stj_u32(v107, splat(((v143 as i32)) as u32), |j| (((fp as u64).wrapping_add(31380)).wrapping_add(j as u64 * 152)) as *mut u8);
					if v108 {
						v148 = 0u32;
						'l12: loop {
							v149 = add64(v129, splat64(36u64 as u64));
							v150 = (v148 as u64);
							v151 = v150.wrapping_mul(4u64);
							v152 = add64(v149, splat64(v151 as u64));
							v155 = 436u32.wrapping_add(4u32.wrapping_mul(v128.wrapping_add(1u32)));
							v159 = add_r(splat(v155 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v98), splat(v148 as u32))));
							v162 = ld_u32((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v107, v159), 1);
							stj_u32(v107, v162, |j| (((fp as u64).wrapping_add(31232).wrapping_add(36u64).wrapping_add((v151 as u64))).wrapping_add(j as u64 * 152)) as *mut u8);
							v164 = add64(v129, splat64(72u64 as u64));
							v165 = v150.wrapping_mul(8u64);
							v166 = add64(v164, splat64(v165 as u64));
							v171 = (((v72.wrapping_add((((4u32.wrapping_add(v148) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v172 = ifb64803d849ff25c(cx, fp.wrapping_add(36864), v107[0], v107[1], v57, v171);
							stj_u64(v107, splat64(v172 as u64), |j| (((fp as u64).wrapping_add(31232).wrapping_add(72u64).wrapping_add((v165 as u64))).wrapping_add(j as u64 * 152)) as *mut u8);
							if v108 {
								v179 = v148.wrapping_add(1u32);
								if v108 {
									if ((v179 < 9u32)) {
										v148 = v179;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v175 = ifd29308106a3d236(cx, fp.wrapping_add(36864), v107[0], v107[1], v112[0], v112[1], v112[2], v112[3], v129[0], v129[1], v129[2], v129[3], v114[0], v114[1], v110[0], v110[1], v110[2], v110[3]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_next`, called.
pub(super) unsafe extern "C" fn i1144a06c9a7e0ba4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = id51de71e2d537073(cx, fp.wrapping_add(1536), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a3[0], a3[1]);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = lda_u32_o(add64(add64(a0, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v39 = clt_r(v34, v37);
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `merge_encsum_items_n`, called.
pub(super) unsafe extern "C" fn i114b68a178836d97(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v53: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i0cabbe0a0052c585(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i155a4e818b410361(cx, fp.wrapping_add(32768), v2[0], v2[1], v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		if2c714872097bb09(cx, fp.wrapping_add(32768), v2[0], v2[1], v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v51 = v42.wrapping_mul(v40).wrapping_mul(6u32);
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `member_kills_n`, called.
pub(super) unsafe extern "C" fn i11ae7b3ae876ad0d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = idba2a47d9283e500(cx, fp.wrapping_add(3072), v1[0], v1[1], v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `own_len`, called.
pub(super) unsafe extern "C" fn i11b9ff473458e71d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u32(add64(a0, splat64(24u64 as u64)), v1);
			v17 = cne_r(v15, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v17);
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v18);
			v23 = lda_u32_o(add64(v21, splat64(4u64 as u64)), v18);
			v24 = any(&v19);
			if v24 {
				v30 = lda_u64(a0, v19);
				v32 = lda_u32(add64(a0, splat64(16u64 as u64)), v19);
				v37 = lda_u32_o(add64(v30, cat_w(add_r(add_r(v32, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
				v38 = bsl_r(v19, v37, v23);
				v28 = v38;
				break 'b5;
			} else {
				v28 = v23;
				break 'b5;
			}
		} else {
			v26 = i2f241aba377c076d(cx, fp.wrapping_add(0), v1[0], v1[1], v8);
			v28 = splat(v26 as u32);
			break 'b5;
		}
	}
	return v28;
}

/// `wave_map_scan_inner`, called.
pub(super) unsafe extern "C" fn i120cd6b09bdceb0c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v166: u32;
	let mut v173: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v226: u32;
	let mut v195: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v199: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v237: u32;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: bool;
	let mut v222: u32;
	let mut v238: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v242: u32;
	let mut v243: u32;
	let mut v248: u64;
	let mut v249: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v218: u32;
	let mut v215: R<2>;
	let mut v216: u32;
	let mut v258: u64;
	let mut v259: bool;
	let mut v220: R<2>;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v274: u32;
	let mut v279: u64;
	let mut v280: bool;
	let mut v289: u64;
	let mut v290: bool;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v311: R<2>;
	let mut v312: u32;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v326: u64;
	let mut v327: u64;
	let mut v328: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v401: R<2>;
	let mut v402: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v345: u32;
	let mut v405: bool;
	let mut v392: u32;
	let mut v351: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v353: R<2>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v357: u32;
	let mut v416: u64;
	let mut v417: u32;
	let mut v424: u32;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v364: u32;
	let mut v361: R<2>;
	let mut v362: u32;
	let mut v434: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v368: u32;
	let mut v370: u32;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v442: u32;
	let mut v448: u64;
	let mut v454: R<2>;
	let mut v456: u32;
	let mut v462: u64;
	let mut v468: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v388: u32;
	let mut v385: R<2>;
	let mut v386: u32;
	let mut v470: u32;
	let mut v390: R<2>;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(44032);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(27136), v13[0], v13[1], v67.wrapping_sub(v68));
	v71 = fla((fp as u64).wrapping_add(7936), 176);
	v72 = (l64(v71)[first(&v13) & 7] as u64);
	core::ptr::copy((v72 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = i21caf6f2fed31640(cx, fp.wrapping_add(27136), v13[0], v13[1], a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v78 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27136), v13[0], v13[1], v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v65) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v95 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 != 0u32);
			if v96 {
				v103 = v96;
				break 'b5;
			} else {
				v100 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v101 = (v100 != 0u32);
				v103 = v101;
				break 'b5;
			}
		}
		if v103 {
			return ;
		} else {
			v108 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(8u32) as u32), a28);
			v113 = (((v92.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v115 = cge_r(v108, splat(v113 as u32));
			v116 = and_r(v13, v115);
			v117 = bic_r(v13, v116);
			v118 = any(&v117);
			if v118 {
				v121 = cne_r(v108, splat(0u32 as u32));
				v122 = and_r(v117, v121);
				v123 = orr_r(v116, v122);
				v124 = bic_r(v117, v123);
				v125 = any(&v124);
				if v125 {
					v129 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v129);
					v132 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v133 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v132);
					v135 = (((v133.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v137 = (((v130.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v138 = 4u32.wrapping_add(v137);
					v139 = (((v85 as u64)) as *const u32).read_unaligned();
					v140 = fla((fp as u64).wrapping_add(22272), 4);
					{ let p = ((fp as u64).wrapping_add(22272)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v124.0[r], v.0[r], o)); } }
					v142 = fla((fp as u64).wrapping_add(22528), 4);
					{ let p = ((fp as u64).wrapping_add(22528)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v124.0[r], v.0[r], o)); } }
					(v146, v147, v148, v149, v150, v151) = (v124, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v152 = any(&v146);
							if v152 {
								v160 = splat(if ((v147 < v135)) { u32::MAX } else { 0 });
								v161 = and_r(v146, v160);
								v162 = any(&v161);
								if v162 {
									'b24: {
										v166 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v173 = (((v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_mul(v147).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v176 = splat(if ((v173.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
										v177 = and_r(v161, v176);
										v178 = bic_r(v161, v177);
										v179 = bic_r(v178, v123);
										v180 = any(&v179);
										if v180 {
											'b27: {
												v183 = icd8ea561c97f5fc5(cx, fp.wrapping_add(27136), v179[0], v179[1], v130, v133, v147, v139);
												if v183 {
													v195 = bsl_r(v179, add_r(v148, splat(((v173 & 268435455u32)) as u32)), v148);
													(v201, v202) = (v195, v149);
													break 'b27;
												} else {
													v199 = bsl_r(v179, add_r(v149, splat(((v173 & 268435455u32)) as u32)), v149);
													(v201, v202) = (v148, v199);
													break 'b27;
												}
											}
											v203 = (l64(v140)[first(&v179) & 7] as u64);
											v204 = (l64(v142)[first(&v179) & 7] as u64);
											v205 = ie9a476e16ff240d8(cx, fp.wrapping_add(27136), v179[0], v179[1], v130, v133, v147, v139, v203, v204);
											if v205 {
												'b39: {
													v208 = bsl_r(v179, add_r(v150, splat(1u32 as u32)), v150);
													v209 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v210 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v179) as u64 * 4)) as *const u32).read_unaligned();
													if ((v210 == 4294967295u32)) {
														v218 = 0u32;
														break 'b39;
													} else {
														v215 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v216 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v179) as u64 * 4)) as *const u32).read_unaligned();
														v218 = v216;
														break 'b39;
													}
												}
												v220 = bsl_r(v179, add_r(v151, splat(v218 as u32)), v151);
												(v186, v187, v188, v189) = (v201, v202, v208, v220);
												break 'b24;
											} else {
												(v186, v187, v188, v189) = (v201, v202, v150, v151);
												break 'b24;
											}
										} else {
											(v186, v187, v188, v189) = (v148, v149, v150, v151);
											break 'b24;
										}
									}
									v190 = bic_r(v161, v123);
									v191 = any(&v190);
									if v191 {
										v222 = v147.wrapping_add(1u32);
										(v146, v147, v148, v149, v150, v151) = (v190, v222, v186, v187, v188, v189);
										continue 'l12;
									} else {
										(v154, v155, v156, v157) = (v187, v186, v188, v189);
										break 'b17;
									}
								} else {
									(v154, v155, v156, v157) = (v149, v148, v150, v151);
									break 'b17;
								}
							} else {
								(v154, v155, v156, v157) = (v149, v148, v150, v151);
								break 'b17;
							}
						}
						if v125 {
							'b30: {
								v226 = (((v85.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v226 != 0u32)) {
									v237 = 0u32;
									break 'b30;
								} else {
									v232 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v233 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v232);
									v235 = (((v233.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v237 = v235;
									break 'b30;
								}
							}
							v238 = v82.wrapping_add(28u64);
							v239 = (((v238 as u64)) as *const u32).read_unaligned();
							v240 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v239);
							v242 = (((v240.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v243 = 4u32.wrapping_mul(v138);
							v248 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v243 as u32), add_r(splat(v237 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v124) & 7] as u64);
							v249 = i03eb0679bee478b4(cx, fp.wrapping_add(27136), v124[0], v124[1], v93, 4u32, v248);
							if ((!v249)) {
								return ;
							} else {
								if v125 {
									v258 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v243 as u32), add_r(splat(v242 as u32), v155))), R([vdupq_n_u32(0); 2])))[first(&v124) & 7] as u64);
									v259 = i03eb0679bee478b4(cx, fp.wrapping_add(27136), v124[0], v124[1], v93, 7u32, v258);
									if ((!v259)) {
										return ;
									} else {
										if v125 {
											v265 = v82.wrapping_add(72u64);
											v266 = (((v265 as u64)) as *const u32).read_unaligned();
											v267 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v266);
											v269 = (((v267.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v270 = v82.wrapping_add(76u64);
											v271 = (((v270 as u64)) as *const u32).read_unaligned();
											v272 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v271);
											v274 = (((v272.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v279 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v269 as u32), v156))), R([vdupq_n_u32(0); 2])))[first(&v124) & 7] as u64);
											v280 = i03eb0679bee478b4(cx, fp.wrapping_add(27136), v124[0], v124[1], v93, 18u32, v279);
											if ((!v280)) {
												return ;
											} else {
												if v125 {
													v289 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v274) as u32), v157), R([vdupq_n_u32(0); 2])))[first(&v124) & 7] as u64);
													v290 = i03eb0679bee478b4(cx, fp.wrapping_add(27136), v124[0], v124[1], v93, 19u32, v289);
													if ((!v290)) {
														return ;
													} else {
														if v125 {
															v297 = (((v82.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
															v298 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v297);
															iea6647f815152591(cx, fp.wrapping_add(27136), v124[0], v124[1], v130, v133, v298, v135, v139, 9u32);
															v300 = (((v265 as u64)) as *const u32).read_unaligned();
															v301 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v300);
															v302 = (((v270 as u64)) as *const u32).read_unaligned();
															v303 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v302);
															v305 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
															v306 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v305);
															v307 = (((v238 as u64)) as *const u32).read_unaligned();
															v308 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v124[0], v124[1], v67, v307);
															(v311, v312, v313, v314) = (v124, 0u32, splat(v269 as u32), splat(v274 as u32));
															'l52: loop {
																'b57: {
																	v315 = any(&v311);
																	if v315 {
																		v321 = splat(if ((v312 < v135)) { u32::MAX } else { 0 });
																		v322 = and_r(v311, v321);
																		v323 = any(&v322);
																		if v323 {
																			'b62: {
																				v326 = (l64(v140)[first(&v322) & 7] as u64);
																				v327 = (l64(v142)[first(&v322) & 7] as u64);
																				v328 = ie9a476e16ff240d8(cx, fp.wrapping_add(27136), v322[0], v322[1], v130, v133, v312, v139, v326, v327);
																				if ((!v328)) {
																					(v334, v335) = (v313, v314);
																					break 'b62;
																				} else {
																					if v323 {
																						'b72: {
																							v340 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v313));
																							v341 = add_r(v340, splat(8u32 as u32));
																							v343 = add64(splat64(v301 as u64), cat_w(v341, R([vdupq_n_u32(0); 2])));
																							v344 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v345 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v322) as u64 * 4)) as *const u32).read_unaligned();
																							if ((v345 == 4294967295u32)) {
																								v351 = splat(4294967295u32 as u32);
																								break 'b72;
																							} else {
																								v351 = v314;
																								break 'b72;
																							}
																						}
																						'b82: {
																							{ let i = words2(v341); stj_u32(v322, v351, |j| ((0u64.wrapping_add((v301 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v353 = add_r(v340, splat(12u32 as u32));
																							v355 = add64(splat64(v301 as u64), cat_w(v353, R([vdupq_n_u32(0); 2])));
																							v356 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v357 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v322) as u64 * 4)) as *const u32).read_unaligned();
																							if ((v357 == 4294967295u32)) {
																								v364 = 0u32;
																								break 'b82;
																							} else {
																								v361 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v362 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v322) as u64 * 4)) as *const u32).read_unaligned();
																								v364 = v362;
																								break 'b82;
																							}
																						}
																						'b90: {
																							{ let i = words2(v353); stj_u32(v322, splat(v364 as u32), |j| ((0u64.wrapping_add((v301 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v366 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22272)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v367 = (((fp as u64).wrapping_add(22272).wrapping_add(first(&v322) as u64 * 4)) as *const u32).read_unaligned();
																							v368 = 4u32.wrapping_add(v367);
																							v370 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							(((v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v370.wrapping_mul(v312).wrapping_add(v368))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v313)[last(&v322)] as u32));
																							v379 = bsl_r(v322, add_r(v313, splat(1u32 as u32)), v313);
																							v380 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v381 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v322) as u64 * 4)) as *const u32).read_unaligned();
																							if ((v381 == 4294967295u32)) {
																								v388 = 0u32;
																								break 'b90;
																							} else {
																								v385 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v386 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v322) as u64 * 4)) as *const u32).read_unaligned();
																								v388 = v386;
																								break 'b90;
																							}
																						}
																						v390 = bsl_r(v322, add_r(v314, splat(v388 as u32)), v314);
																						(v334, v335) = (v379, v390);
																						break 'b62;
																					} else {
																						(v334, v335) = (v313, v314);
																						break 'b62;
																					}
																				}
																			}
																			v336 = bic_r(v322, v123);
																			v337 = any(&v336);
																			if v337 {
																				v392 = v312.wrapping_add(1u32);
																				(v311, v312, v313, v314) = (v336, v392, v334, v335);
																				continue 'l52;
																			} else {
																				(v317, v318) = (v334, v335);
																				break 'b57;
																			}
																		} else {
																			(v317, v318) = (v313, v314);
																			break 'b57;
																		}
																	} else {
																		(v317, v318) = (v313, v314);
																		break 'b57;
																	}
																}
																if v125 {
																	(((v301.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v317)[last(&v124)] as u32));
																	(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v318)[last(&v124)] as u32));
																	(v401, v402, v403, v404) = (v124, 0u32, splat(v242 as u32), splat(v237 as u32));
																	'l65: loop {
																		'b75: {
																			v405 = any(&v401);
																			if v405 {
																				v411 = splat(if ((v402 < v135)) { u32::MAX } else { 0 });
																				v412 = and_r(v401, v411);
																				v413 = any(&v412);
																				if v413 {
																					'b85: {
																						v416 = v133.wrapping_add(324u64);
																						v417 = (((v416 as u64)) as *const u32).read_unaligned();
																						v424 = (((v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v417.wrapping_mul(v402).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v427 = splat(if ((v424.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																						v428 = and_r(v412, v427);
																						v429 = bic_r(v412, v428);
																						v430 = bic_r(v429, v123);
																						v431 = any(&v430);
																						if v431 {
																							v434 = icd8ea561c97f5fc5(cx, fp.wrapping_add(27136), v430[0], v430[1], v130, v133, v402, v139);
																							if v434 {
																								v442 = (((v416 as u64)) as *const u32).read_unaligned();
																								v448 = v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v442.wrapping_mul(v402).wrapping_add(3u32))) as u64)));
																								(((v448 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v403))[last(&v430)] as u32));
																								v454 = bsl_r(v430, add_r(v403, splat(((v424 & 268435455u32)) as u32)), v403);
																								(v437, v438) = (v454, v404);
																								break 'b85;
																							} else {
																								v456 = (((v416 as u64)) as *const u32).read_unaligned();
																								v462 = v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v456.wrapping_mul(v402).wrapping_add(3u32))) as u64)));
																								(((v462 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v404))[last(&v430)] as u32));
																								v468 = bsl_r(v430, add_r(v404, splat(((v424 & 268435455u32)) as u32)), v404);
																								(v437, v438) = (v403, v468);
																								break 'b85;
																							}
																						} else {
																							(v437, v438) = (v403, v404);
																							break 'b85;
																						}
																					}
																					v439 = bic_r(v412, v123);
																					v440 = any(&v439);
																					if v440 {
																						v470 = v402.wrapping_add(1u32);
																						(v401, v402, v403, v404) = (v439, v470, v437, v438);
																						continue 'l65;
																					} else {
																						(v407, v408) = (v438, v437);
																						break 'b75;
																					}
																				} else {
																					(v407, v408) = (v404, v403);
																					break 'b75;
																				}
																			} else {
																				(v407, v408) = (v404, v403);
																				break 'b75;
																			}
																		}
																		if v125 {
																			(((v306.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v407)[last(&v124)] as u32));
																			(((v306.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v138);
																			(((v308.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v408)[last(&v124)] as u32));
																			(((v308.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v138);
																			return ;
																		} else {
																			return ;
																		}
																	}
																} else {
																	return ;
																}
															}
														} else {
															return ;
														}
													}
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
}

/// `wv_own_set_chain`, called.
pub(super) unsafe extern "C" fn i12276e595a755158(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v30 as u32), a1), splat(0u32 as u32))));
		v37 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v3, v34), 1);
		v39 = (((v24.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v41 = add_r(splat(v39 as u32), mul_r(splat(4u32 as u32), v37));
		v44 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v41), 1);
		v45 = add_r(v44, splat(24u32 as u32));
		v48 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v45), 1);
		v49 = ib71d44fe915af7b2(cx, fp.wrapping_add(10752), v3[0], v3[1], v24, v37[0], v37[1], v48[0], v48[1]);
		v52 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v49), 1);
		v53 = cne_r(v52, splat(6u32 as u32));
		v54 = v53;
		v55 = bic_r(v3, v54);
		v56 = any(&v55);
		if v56 {
			v58 = add_r(v49, splat(12u32 as u32));
			v61 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v55, v58), 1);
			v64 = bsl_r(v55, cne_r(and_r(v61, splat(16777216u32 as u32)), splat(0u32 as u32)), v53);
			v67 = v64;
			break 'b3;
		} else {
			v67 = v53;
			break 'b3;
		}
	}
	'b8: {
		v68 = v67;
		v69 = and_r(v3, v68);
		v70 = bic_r(v3, v69);
		v71 = any(&v70);
		if v71 {
			'b9: {
				v73 = add_r(v49, splat(4u32 as u32));
				v76 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v70, v73), 1);
				v77 = i05ad92b8f2721b41(cx, fp.wrapping_add(10752), v70[0], v70[1], v26, v76[0], v76[1]);
				v79 = ceq_r(v77, splat(4294967295u32 as u32));
				v80 = bic_r(v70, v79);
				v81 = any(&v80);
				if v81 {
					v87 = i2dd86d2bc222c0dc(cx, fp.wrapping_add(10752), v80[0], v80[1], v26, a0.wrapping_add(200u64), v77[0], v77[1]);
					v88 = bsl_r(v80, v87, splat(4294967295u32 as u32));
					v91 = v88;
					break 'b9;
				} else {
					v91 = splat(4294967295u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v92 = cne_r(v91, splat(4294967295u32 as u32));
				v93 = v92;
				v94 = and_r(v70, v93);
				v95 = any(&v94);
				if v95 {
					v98 = add_r(splat(v28.wrapping_mul(8u32) as u32), v91);
					v100 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v103 = add_r(add_r(splat(v100 as u32), mul_r(splat(128u32 as u32), v98)), splat(8u32 as u32));
					v106 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v94, v103), 1);
					v108 = bsl_r(v94, cne_r(v106, splat(0u32 as u32)), v92);
					v111 = v108;
					break 'b12;
				} else {
					v111 = v92;
					break 'b12;
				}
			}
			v112 = bsl_r(v70, v111, splat(if false { u32::MAX } else { 0 }));
			v84 = v112;
			break 'b8;
		} else {
			v84 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v84;
}

/// `wave_filter_count_inner`, called.
pub(super) unsafe extern "C" fn i122c98543613f05d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v166: R<2>;
	let mut v168: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v11[0], v11[1], v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v11) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = v73.wrapping_add(24u64);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v99 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v98);
			v101 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v102 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v101);
			v104 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v109 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v108);
			v110 = (fp as u64).wrapping_add(19712);
			v111 = (fp as u64).wrapping_add(28672);
			i03e130c56ffe4eeb(cx, fp.wrapping_add(25088), v11[0], v11[1], v73, v99, v102, 8u32, v104, v106, v109, v110.wrapping_sub(v111));
			v114 = fla((fp as u64).wrapping_add(19712), 56);
			v115 = (l64(v114)[first(&v11) & 7] as u64);
			core::ptr::copy((v115 as u64) as *const u8, (v110 as u64) as *mut u8, 56);
			v119 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v124 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v11, v126);
			v128 = bic_r(v11, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v132);
				v135 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v135);
				v137 = v73.wrapping_add(20u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v138);
				v140 = (((v76 as u64)) as *const u32).read_unaligned();
				v141 = { let c0: R<4> = splat64(v133 as u64); i5361d1fdcd9d73cf(cx, fp.wrapping_add(25088), v128[0], v128[1], c0[0], c0[1], c0[2], c0[3], v139, v136, v119[0], v119[1], v140, 5u32) };
				v143 = ceq_r(v141, splat(4294967295u32 as u32));
				v144 = and_r(v128, v143);
				v145 = orr_r(v127, v144);
				v146 = bic_r(v128, v145);
				v147 = any(&v146);
				if v147 {
					v151 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v146[0], v146[1], v58, v151);
					v154 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v146[0], v146[1], v58, v154);
					v156 = (((v137 as u64)) as *const u32).read_unaligned();
					v157 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v146[0], v146[1], v58, v156);
					v158 = (((v97 as u64)) as *const u32).read_unaligned();
					v159 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v146[0], v146[1], v58, v158);
					v160 = { let c0: R<4> = splat64(v58 as u64); let c1: R<4> = splat64(v152 as u64); i32f058329307bde0(cx, fp.wrapping_add(25088), v146[0], v146[1], c0[0], c0[1], c0[2], c0[3], v133, c1[0], c1[1], c1[2], c1[3], v155, v157, v159, v110, v136, v119[0], v119[1], v141[0], v141[1], 5u32) };
					v162 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v119), splat(3u32 as u32))));
					v168 = add64(splat64(v136 as u64), cat_w(v166, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v166, 1, v146, orr_r(splat(1342177280u32 as u32), v160));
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

/// `one_chunk`, called.
pub(super) unsafe extern "C" fn i127c16aae8aed8f2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `merge_stats_inner`, called.
pub(super) unsafe extern "C" fn i129753db3c8a297e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<2>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: u32;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v120: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(72704);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(55808), v7[0], v7[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(8704), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(55808), v7[0], v7[1], a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(55808), v7[0], v7[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v7, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words2(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 7] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = fla((fp as u64).wrapping_add(20992), 216);
			v124 = (fp as u64).wrapping_add(20992);
			v125 = (fp as u64).wrapping_add(75776);
			i5eb1e57870d622e9(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v68, v71, false, v124.wrapping_sub(v125));
			v129 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = v68.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v131);
			v133 = (fp as u64).wrapping_add(34816);
			v134 = (fp as u64).wrapping_add(58880);
			i7489e3539928ab5c(cx, fp.wrapping_add(55808), v7[0], v7[1], v132, v129[0], v129[1], v133.wrapping_sub(v134));
			v137 = (((v130 as u64)) as *const u32).read_unaligned();
			v138 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v137);
			v140 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v140);
			v142 = fla((fp as u64).wrapping_add(34816), 64);
			v143 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v7, 64);
			v145 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v147 = lda_u32_o(add64(v145, splat64(4u64 as u64)), v7);
			v148 = (fp as u64).wrapping_add(39168);
			v149 = (fp as u64).wrapping_add(69632);
			{ let c0: R<4> = splat64(v141 as u64); ida8bb231b1a445fe(cx, fp.wrapping_add(55808), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v123[0], v123[1], v123[2], v123[3], v147[0], v147[1], v148.wrapping_sub(v149)) };
			v152 = fla((fp as u64).wrapping_add(39168), 104);
			v153 = fla((fp as u64).wrapping_add(45824), 288);
			v154 = (fp as u64).wrapping_add(45824);
			v155 = (fp as u64).wrapping_add(80896);
			{ let c0: R<4> = splat64(v138 as u64); i40aec12d050855a5(cx, fp.wrapping_add(55808), v7[0], v7[1], v123[0], v123[1], v123[2], v123[3], c0[0], c0[1], c0[2], c0[3], v154.wrapping_sub(v155)) };
			{ let c0: R<4> = splat64(v138 as u64); i1b6c0a8993a013f1(cx, fp.wrapping_add(55808), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v152[0], v152[1], v152[2], v152[3], v153[0], v153[1], v153[2], v153[3], v80, a30[0], a30[1], a31, a28) };
			return ;
		}
	}
}

