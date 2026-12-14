//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07a6a1639c4d8d6f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v24: i32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v127: bool;
	let mut v136: R<1>;
	let mut v139: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	'b3: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v24 = 0i32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = add_r(a2, splat(12u32 as u32));
		v36 = add64(splat64(v29 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
		v37 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v3, v34), 1);
		v40 = ceq_r(and_r(v37, splat(536870912u32 as u32)), splat(0u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			v44 = ic3d8531e3599042a(cx, fp.wrapping_add(12288), v41, a0, a1, a2, a3, a4, a5, false);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v14, splat(v15 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v3, v47);
		v50 = any(&v49);
		if v50 {
			v52 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v34), 1);
			v54 = and_r(R([{ let r = 0usize; vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
			v55 = add_r(a2, splat(4u32 as u32));
			v58 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v55), 1);
			v59 = i66bf22d8191d49a1(cx, fp.wrapping_add(12288), v49, v31, v58);
			v61 = ceq_r(v59, splat(4294967295u32 as u32));
			v62 = and_r(v49, v61);
			v63 = bsl_r(v62, splat(0u32 as u32), v48);
			v64 = orr_r(v47, v62);
			v65 = bic_r(v49, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v72 = ceq_r(v54, splat(2u32 as u32));
					v73 = and_r(v65, v72);
					v74 = any(&v73);
					if v74 {
						v77 = ic3d8531e3599042a(cx, fp.wrapping_add(12288), v73, a0, a1, a2, a3, a4, a5, true);
						v78 = bsl_r(v73, v77, v63);
						v79 = orr_r(v64, v73);
						(v82, v83) = (v79, v78);
						break 'b11;
					} else {
						(v82, v83) = (v64, v63);
						break 'b11;
					}
				}
				v84 = bic_r(v65, v82);
				v85 = any(&v84);
				if v85 {
					'b16: {
						v87 = ic3d8531e3599042a(cx, fp.wrapping_add(12288), v84, a0, a1, a2, a3, a4, a5, false);
						if a3 {
							v90 = cgt_r(v87, splat(0u32 as u32));
							v93 = v90;
							break 'b16;
						} else {
							v93 = splat(if a3 { u32::MAX } else { 0 });
							break 'b16;
						}
					}
					'b19: {
						v94 = v93;
						v95 = bic_r(v84, v94);
						v96 = any(&v95);
						if v96 {
							v98 = iac8d1bdfa7d957ac(cx, fp.wrapping_add(12288), v95, a0, a1, a2);
							v100 = bsl_r(v95, ceq_r(v98, R([vdupq_n_u32(0); 1])), v93);
							v103 = v100;
							break 'b19;
						} else {
							v103 = v93;
							break 'b19;
						}
					}
					v104 = v103;
					v105 = and_r(v84, v104);
					v106 = bsl_r(v105, v87, v83);
					v107 = orr_r(v82, v105);
					v108 = bic_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b26: {
							v112 = ceq_r(v54, splat(4u32 as u32));
							v113 = and_r(v108, v112);
							v114 = bic_r(v108, v112);
							v115 = any(&v113);
							if v115 {
								'b27: {
									v118 = idb14c22a65d09d86(cx, fp.wrapping_add(12288), v113, a0, a1, v59, 1u32, (1i64 as i32));
									v119 = i293374c3b903386d(cx, fp.wrapping_add(12288), v113, a0, a1, a2, v59, v118, 4294967295u32, 4294967295u32);
									v120 = ceq_r(v119, R([vdupq_n_u32(0); 1]));
									v121 = v120;
									v122 = and_r(v113, v121);
									v123 = any(&v122);
									if v123 {
										v129 = idb14c22a65d09d86(cx, fp.wrapping_add(12288), v122, a0, a1, v59, 0u32, (1i64 as i32));
										v130 = i293374c3b903386d(cx, fp.wrapping_add(12288), v122, a0, a1, a2, v59, v129, 4294967295u32, 4294967295u32);
										v132 = bsl_r(v122, ceq_r(v130, R([vdupq_n_u32(0); 1])), v120);
										v135 = v132;
										break 'b27;
									} else {
										v135 = v120;
										break 'b27;
									}
								}
								v136 = and_r(v135, splat(1));
								v126 = v136;
								break 'b26;
							} else {
								v126 = splat(v24 as u32);
								break 'b26;
							}
						}
						'b30: {
							v127 = any(&v114);
							if v127 {
								v139 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), a1), splat(2u32 as u32))));
								v146 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v114, v143), 1);
								v148 = i3d03c34cab75785f(cx, fp.wrapping_add(12288), v114, a0, a1, v59, v54, v146);
								v149 = i293374c3b903386d(cx, fp.wrapping_add(12288), v114, a0, a1, a2, v59, v148, 4294967295u32, 4294967295u32);
								v152 = bsl_r(v114, and_r(ceq_r(v149, R([vdupq_n_u32(0); 1])), splat(1)), v126);
								v155 = v152;
								break 'b30;
							} else {
								v155 = v126;
								break 'b30;
							}
						}
						'b33: {
							v157 = cne_r(v155, R([vdupq_n_u32(0); 1]));
							v158 = and_r(v108, v157);
							v159 = bic_r(v108, v157);
							v160 = any(&v158);
							if v160 {
								v162 = ib2af3a54f6073a00(cx, fp.wrapping_add(12288), v158, a0, a1, a2, splat(2147483647u32 as u32), splat((1i64 as i32) as u32), a4, a5, v87);
								v165 = v162;
								break 'b33;
							} else {
								v165 = splat(v15 as u32);
								break 'b33;
							}
						}
						v167 = bsl_r(v108, bsl_r(v159, v87, v165), v106);
						v69 = v167;
						break 'b8;
					} else {
						v69 = v106;
						break 'b8;
					}
				} else {
					v69 = v83;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = v48;
			break 'b8;
		}
	}
	return v69;
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07e6bb15cd862a35(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i3da52405010071fc(cx, fp.wrapping_add(8704), v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07fa3276f37b5067(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: i64;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v16 = ia3704515e25cf298(cx, fp.wrapping_add(17408), v1, a0, v15, a4, 2u32);
		v17 = ia3704515e25cf298(cx, fp.wrapping_add(17408), v1, a0, v15, a4, 3u32);
		v18 = ia3704515e25cf298(cx, fp.wrapping_add(9728), v1, a0, v15, a4, 4u32);
		v20 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
		v22 = eq64(v18, splat64(((v20 as i64)) as u64));
		v23 = v22;
		v24 = and_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = add_r(a5, splat(1u32 as u32));
			v28 = i3e03084596fe6114(cx, fp.wrapping_add(9728), v24, a0, a2, a3, v16, v17);
			v30 = bsl_r(v24, ceq_r(v27, v28), v22);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v22;
			break 'b3;
		}
	}
	v34 = v33;
	v35 = bic_r(v1, v34);
	v36 = ((-1i64 as i32) as i64);
	v39 = i5a176ffb2509ab64(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v16, v17, bsl_w(v35, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v36 as u64)));
	return v39;
}

/// `wv_xany`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08002839c0d7aca0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v21 = add_r(a2, splat(4u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v21), 1);
		v25 = i66bf22d8191d49a1(cx, fp.wrapping_add(36352), v3, v16, v24);
		v27 = ceq_r(v25, splat(4294967295u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v33 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v33 as u32), a1), splat(2u32 as u32))));
			v40 = ldg_u32_o((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v29, v37), 1);
			v42 = ic29fa4b1e276faa0(cx, fp.wrapping_add(36352), v29, a0, a1, v25, a3, v40);
			v44 = ceq_r(v42, splat(4294967295u32 as u32));
			v45 = and_r(v29, v44);
			v46 = orr_r(v28, v45);
			v47 = bic_r(v29, v46);
			v48 = any(&v47);
			if v48 {
				v53 = fla((fp as u64).wrapping_add(10752), 384);
				v54 = fla((fp as u64).wrapping_add(23040), 384);
				v55 = (fp as u64).wrapping_add(23040);
				v56 = (fp as u64).wrapping_add(72704);
				i722c8393890c5cb5(cx, fp.wrapping_add(36352), v47, a0, a1, a2, v25, v42, v55.wrapping_sub(v56));
				cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(23040), &v47, 384);
				v60 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(36352), v47, v53);
				(v63, v64, v65, v66) = (v47, v60, splat(if false { u32::MAX } else { 0 }), v46);
				'l6: loop {
					'b11: {
						v67 = any(&v63);
						if v67 {
							v75 = cne_r(v64, splat(4294967295u32 as u32));
							v76 = and_r(v63, v75);
							v77 = any(&v76);
							if v77 {
								v80 = if56e2710479f15f6(cx, fp.wrapping_add(47616), v76, a0, a1, a2, v25, v42, v64, splat(4294967295u32 as u32));
								v81 = v80;
								v82 = and_r(v76, v81);
								v83 = bsl_r(v82, splat(if true { u32::MAX } else { 0 }), v65);
								v84 = orr_r(v66, v82);
								v85 = bic_r(v76, v84);
								v86 = any(&v85);
								if v86 {
									v89 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(36352), v85, v53);
									(v63, v64, v65, v66) = (v85, v89, v83, v84);
									continue 'l6;
								} else {
									(v69, v70) = (v84, v83);
									break 'b11;
								}
							} else {
								(v69, v70) = (v66, v65);
								break 'b11;
							}
						} else {
							(v69, v70) = (v66, v65);
							break 'b11;
						}
					}
					v71 = bic_r(v47, v69);
					v72 = bsl_r(v71, splat(if false { u32::MAX } else { 0 }), v70);
					v51 = v72;
					break 'b5;
				}
			} else {
				v51 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v51;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0806fa5a24c38814(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v49 = any(&v48);
					if v49 {
						v53 = ceq_r(a0, splat(4u32 as u32));
						v54 = and_r(v48, v53);
						v55 = v20;
						v60 = bsl_w(v54, sub64(v55, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
						v61 = orr_r(v47, v54);
						v62 = bic_r(v48, v61);
						v65 = bsl_w(v62, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v60);
						v27 = v65;
						break 'b5;
					} else {
						v27 = v46;
						break 'b5;
					}
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0808ad68784b2298(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v19: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v3 = k;
		v16 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const i64).read_unaligned();
		v19 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v21 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v24 = (fp as u64).wrapping_add(8192);
		v25 = (fp as u64).wrapping_add(17920);
		i1e8dd18ce32e7a9d(cx, fp.wrapping_add(15360), v3, v16, v17, v24.wrapping_sub(v25));
		if v19 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v16 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v21 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v23)) {
					v57 = (fp as u64).wrapping_add(13312);
					v58 = a2.wrapping_add(v57);
					core::ptr::copy((v24 as u64) as *const u8, (v58 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v24 as u64)) as *mut u32).write_unaligned(5u32);
					v62 = (fp as u64).wrapping_add(8196);
					(((v62 as u64)) as *mut u32).write_unaligned(v21);
					v64 = (fp as u64).wrapping_add(8200);
					(((v64 as u64)) as *mut u32).write_unaligned(v41);
					v66 = (fp as u64).wrapping_add(8204);
					(((v66 as u64)) as *mut u32).write_unaligned(a1);
					v68 = (fp as u64).wrapping_add(8240);
					(((v68 as u64)) as *mut u64).write_unaligned(v47);
					v70 = (fp as u64).wrapping_add(8248);
					(((v70 as u64)) as *mut u64).write_unaligned(v53);
					v72 = (fp as u64).wrapping_add(13312);
					v73 = a2.wrapping_add(v72);
					core::ptr::copy((v24 as u64) as *const u8, (v73 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v29 = (fp as u64).wrapping_add(13312);
	v30 = a2.wrapping_add(v29);
	core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i085a94d922437ba8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: R<1>;
	'b4: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v19 = v16.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v19)) {
			v22 = 1u32;
			'l3: loop {
				v23 = v22.wrapping_mul(2u32);
				v24 = any(&v1);
				if v24 {
					if ((v23 < v19)) {
						v22 = v23;
						continue 'l3;
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = 1u32;
			break 'b4;
		}
	}
	v27 = ib19aa41dd81c2354(cx, fp.wrapping_add(17408), v1, a1, v14, v26, a3);
	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v27, 1, v1, splat64(0u64 as u64));
	return ;
}

/// `anti_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0869f5f8fec52cd2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib7d549cde0418453(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i088e32fc70df2348(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: bool) -> R<1> {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v409: bool;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v198: u64;
	let mut v199: u64;
	let mut v203: u64;
	let mut v204: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v424: R<2>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v509: R<2>;
	let mut v510: u64;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v432: R<1>;
	let mut v538: u64;
	let mut v539: u64;
	let mut v543: u64;
	let mut v544: u64;
	let mut v518: R<2>;
	let mut v520: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v237: u64;
	let mut v238: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v444: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: u64;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v256: bool;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v577: u64;
	let mut v578: u64;
	let mut v582: u64;
	let mut v583: u64;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v465: R<1>;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v663: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v595: bool;
	let mut v666: R<2>;
	let mut v667: u64;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v664: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v674: u64;
	let mut v675: u64;
	let mut v679: u64;
	let mut v680: u64;
	let mut v693: bool;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v622: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v714: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v317: R<2>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v339: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v782: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v789: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v738: R<1>;
	let mut v797: R<2>;
	let mut v798: u64;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v805: u64;
	let mut v806: u64;
	let mut v810: u64;
	let mut v811: u64;
	let mut v820: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v835: bool;
	let mut v826: R<1>;
	let mut v827: bool;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v966: R<1>;
	let mut v967: u32;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: u64;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v971: bool;
	let mut v856: u64;
	let mut v857: u64;
	let mut v861: u64;
	let mut v862: u64;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v873: u32;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: bool;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v877: bool;
	let mut v992: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1005: R<1>;
	let mut v898: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: bool;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v1010: R<1>;
	let mut v1012: R<1>;
	let mut v1015: R<1>;
	let mut v909: R<1>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: bool;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v1020: R<1>;
	let mut v1022: R<1>;
	let mut v1025: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: bool;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v934: R<1>;
	let mut v1043: R<1>;
	let mut v1046: R<1>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1052: u32;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v952: R<1>;
	let mut v955: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v961: u32;
	'b5: {
		v3 = k;
		v18 = 0u32;
		v34 = (l64(a0)[first(&v3) & 7] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v3, v36);
		v38 = (l64(a4)[first(&v3) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v3, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = add64(a0, splat64(184u64 as u64));
				v46 = lda_u64(v45, v3);
				v47 = add64(a0, splat64(176u64 as u64));
				v48 = lda_u64(v47, v3);
				v52 = lda_u32_o(add64(v48, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v53 = idebbd5fad8a1e61e(cx, fp.wrapping_add(39424), v3, v46, v52);
				if a6 {
					v59 = lda_u64(v47, v3);
					v63 = lda_u32_o(add64(v59, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
					v64 = sub_r(v63, splat(1u32 as u32));
					v67 = v64;
					break 'b6;
				} else {
					v67 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v69 = ceq_r(v53, splat(4294967295u32 as u32));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				'b13: {
					v74 = lda_u64(v47, v71);
					v76 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v78 = lda_u32_o(add64(v74, v76), v71);
					v82 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v78.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
					v83 = and_r(v71, v82);
					v84 = any(&v83);
					if v84 {
						'b16: {
							v87 = lda_u64(v47, v83);
							v89 = lda_u32_o(add64(v87, v76), v83);
							v91 = and_r(R([{ let r = 0usize; vshlq_u32(v89.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
							v92 = add64(a0, splat64(192u64 as u64));
							v93 = lda_u64(v92, v83);
							v94 = lda_u64(v92, v83);
							v96 = lda_u32_o(add64(v94, splat64(324u64 as u64)), v83);
							v103 = lda_u32_o(add64(v93, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v96, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v83);
							v105 = i963c4cc828d1f90a(cx, fp.wrapping_add(39424), v83, a0, a1, v53, v91, v103);
							v106 = lda_u64(v45, v83);
							v107 = add64(a0, splat64(200u64 as u64));
							v108 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(39424), v83, v106, v107, v53);
							v110 = ceq_r(v105, splat(4294967295u32 as u32));
							v111 = and_r(v83, v110);
							v112 = any(&v111);
							if v112 {
								'b19: {
									v122 = cne_r(v108, splat(4294967295u32 as u32));
									v123 = and_r(v111, v122);
									v124 = bic_r(v111, v122);
									v125 = any(&v123);
									if v125 {
										v133 = i06c4baba7b3f38ef(cx, fp.wrapping_add(39424), v123, a0, a1, a2, v108, a3, a4, a5, splat(0u32 as u32));
										v136 = v133;
										break 'b19;
									} else {
										v136 = splat(v18 as u32);
										break 'b19;
									}
								}
								v138 = bsl_r(v111, bsl_r(v124, splat(0u32 as u32), v136), splat(0u32 as u32));
								v139 = orr_r(v70, v111);
								(v128, v129) = (v139, v138);
								break 'b16;
							} else {
								(v128, v129) = (v70, splat(0u32 as u32));
								break 'b16;
							}
						}
						v130 = bic_r(v83, v128);
						v131 = any(&v130);
						if v131 {
							v141 = lda_u64(v47, v130);
							v143 = lda_u32_o(add64(v141, v76), v130);
							v146 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
							v147 = lda_u64(v45, v130);
							v154 = lda_u32_o(add64(v147, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v130);
							v155 = ceq_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v146, v155);
							v158 = and_r(v130, v157);
							v159 = bsl_r(v158, splat(0u32 as u32), v129);
							v160 = orr_r(v128, v158);
							v161 = bic_r(v130, v160);
							v162 = any(&v161);
							if v162 {
								'b36: {
									v165 = v146;
									v166 = and_r(v161, v165);
									v167 = bic_r(v161, v165);
									v168 = any(&v166);
									if v168 {
										v171 = v155;
										v172 = bic_r(v166, v171);
										v173 = any(&v172);
										if v173 {
											'b50: {
												v190 = fla((fp as u64).wrapping_add(45312), 80);
												v191 = (l64(a0)[first(&v172) & 7] as u64);
												v193 = eq64(a0, splat64(v191 as u64));
												v194 = bic_r(v172, v193);
												v195 = any(&v194);
												if v195 {
													v198 = (fp as u64).wrapping_add(45312);
													v199 = (fp as u64).wrapping_add(57344);
													i84ce7911960dc407(cx, fp.wrapping_add(48640), v172, a0, v154, v198.wrapping_sub(v199));
													break 'b50;
												} else {
													v203 = (fp as u64).wrapping_add(45312);
													v204 = (fp as u64).wrapping_add(57344);
													ib98c7d81f1ec0611(cx, fp.wrapping_add(48640), v172, v191, v154, v203.wrapping_sub(v204));
													break 'b50;
												}
											}
											v209 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v210 = bsl_r(v172, v209, splat(0u32 as u32));
											v176 = v210;
											break 'b36;
										} else {
											v176 = splat(0u32 as u32);
											break 'b36;
										}
									} else {
										v176 = splat(v18 as u32);
										break 'b36;
									}
								}
								'b51: {
									v177 = bsl_r(v167, splat(0u32 as u32), v176);
									v178 = lda_u64(v45, v161);
									v179 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(39424), v161, v178, v107, v53);
									v180 = lda_u64(v47, v161);
									v182 = lda_u32_o(add64(v180, v76), v161);
									v185 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v182.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
									v186 = v185;
									v187 = and_r(v161, v186);
									v188 = any(&v187);
									if v188 {
										v212 = lda_u64(v92, v187);
										v213 = lda_u64(v92, v187);
										v215 = lda_u32_o(add64(v213, splat64(324u64 as u64)), v187);
										v222 = lda_u32_o(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v215, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v187);
										v225 = bsl_r(v187, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v222.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v185);
										v228 = v225;
										break 'b51;
									} else {
										v228 = v185;
										break 'b51;
									}
								}
								'b63: {
									v229 = fla((fp as u64).wrapping_add(13568), 384);
									v230 = fla((fp as u64).wrapping_add(25856), 384);
									v231 = (l64(a0)[first(&v161) & 7] as u64);
									v233 = eq64(a0, splat64(v231 as u64));
									v234 = bic_r(v161, v233);
									v235 = any(&v234);
									if v235 {
										v237 = (fp as u64).wrapping_add(25856);
										v238 = (fp as u64).wrapping_add(75776);
										i0cf71d4e4c377c0a(cx, fp.wrapping_add(39424), v161, a0, a1, a2, v53, v105, v237.wrapping_sub(v238));
										break 'b63;
									} else {
										v242 = (fp as u64).wrapping_add(25856);
										v243 = (fp as u64).wrapping_add(75776);
										i722c8393890c5cb5(cx, fp.wrapping_add(39424), v161, v231, a1, a2, v53, v105, v242.wrapping_sub(v243));
										break 'b63;
									}
								}
								cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v161, 384);
								ib68f5d276ad34479(cx, fp.wrapping_add(39424), v161, a0, a1, v229, a2, v53, v179);
								v249 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(39424), v161, v229);
								(v251, v252, v253, v254, v255) = (v161, v249, v160, splat(0u32 as u32), v159);
								'l69: loop {
									'b86: {
										v256 = any(&v251);
										if v256 {
											v265 = cne_r(v252, splat(4294967295u32 as u32));
											v266 = and_r(v251, v265);
											v267 = any(&v266);
											if v267 {
												'b102: {
													v270 = and_r(v266, v165);
													v271 = any(&v270);
													if v271 {
														'b111: {
															v274 = cge_r(v252, v177);
															v275 = v274;
															v276 = bic_r(v270, v275);
															v277 = any(&v276);
															if v277 {
																v287 = ia69503b155712b21(cx, fp.wrapping_add(39424), v276, a0, v154, v252);
																v289 = bsl_r(v276, ceq_r(v287, R([vdupq_n_u32(0); 1])), v274);
																v292 = v289;
																break 'b111;
															} else {
																v292 = v274;
																break 'b111;
															}
														}
														v293 = bsl_r(v270, v292, v146);
														v280 = v293;
														break 'b102;
													} else {
														v280 = v146;
														break 'b102;
													}
												}
												'b122: {
													v281 = v280;
													v282 = and_r(v266, v281);
													v283 = bic_r(v266, v282);
													v284 = bic_r(v283, v253);
													v285 = any(&v284);
													if v285 {
														v295 = i09d3282f274d54f1(cx, fp.wrapping_add(50688), v284, a0, a1, a2, v53, v105, v252, splat(4294967295u32 as u32));
														v297 = ceq_r(v295, R([vdupq_n_u32(0); 1]));
														v298 = and_r(v284, v297);
														v299 = orr_r(v282, v298);
														v300 = bic_r(v284, v299);
														v301 = bic_r(v300, v253);
														v302 = any(&v301);
														if v302 {
															'b137: {
																v311 = cne_r(v179, splat(4294967295u32 as u32));
																v312 = v311;
																v313 = and_r(v301, v312);
																v314 = any(&v313);
																if v314 {
																	v317 = lda_u64(v45, v313);
																	v318 = ibaa32662e3332fe5(cx, fp.wrapping_add(39424), v313, a0, v317, v107, v53, v179, v105, v252, v228);
																	v320 = bsl_r(v313, ceq_r(v318, R([vdupq_n_u32(0); 1])), v311);
																	v323 = v320;
																	break 'b137;
																} else {
																	v323 = v311;
																	break 'b137;
																}
															}
															v324 = v323;
															v325 = and_r(v301, v324);
															v326 = orr_r(v299, v325);
															v327 = bic_r(v301, v326);
															v328 = bic_r(v327, v253);
															v329 = any(&v328);
															if v329 {
																v331 = i73fc007295305bc5(cx, fp.wrapping_add(39424), v328, a0, a1, a2, v252, splat((1i64 as i32) as u32), a4, a5, v254);
																v332 = bsl_r(v328, v331, v254);
																if a3 {
																	v335 = bsl_r(v328, v331, v255);
																	v336 = orr_r(v253, v328);
																	(v305, v306, v307) = (v336, v332, v335);
																	break 'b122;
																} else {
																	(v305, v306, v307) = (v253, v332, v255);
																	break 'b122;
																}
															} else {
																(v305, v306, v307) = (v253, v254, v255);
																break 'b122;
															}
														} else {
															(v305, v306, v307) = (v253, v254, v255);
															break 'b122;
														}
													} else {
														(v305, v306, v307) = (v253, v254, v255);
														break 'b122;
													}
												}
												v308 = bic_r(v266, v305);
												v309 = any(&v308);
												if v309 {
													v339 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(39424), v308, v229);
													(v251, v252, v253, v254, v255) = (v308, v339, v305, v306, v307);
													continue 'l69;
												} else {
													(v258, v259, v260) = (v305, v306, v307);
													break 'b86;
												}
											} else {
												(v258, v259, v260) = (v253, v254, v255);
												break 'b86;
											}
										} else {
											(v258, v259, v260) = (v253, v254, v255);
											break 'b86;
										}
									}
									v261 = bic_r(v161, v258);
									v262 = any(&v261);
									if v262 {
										'b114: {
											v343 = cne_r(v179, splat(4294967295u32 as u32));
											v344 = and_r(v261, v343);
											v345 = bic_r(v261, v343);
											v346 = any(&v344);
											if v346 {
												v349 = i06c4baba7b3f38ef(cx, fp.wrapping_add(39424), v344, a0, a1, a2, v179, a3, a4, a5, v259);
												v352 = v349;
												break 'b114;
											} else {
												v352 = splat(v18 as u32);
												break 'b114;
											}
										}
										v354 = bsl_r(v261, bsl_r(v345, v259, v352), v260);
										v355 = orr_r(v258, v261);
										(v115, v116, v117) = (v355, v354, v259);
										break 'b13;
									} else {
										(v115, v116, v117) = (v258, v260, v259);
										break 'b13;
									}
								}
							} else {
								(v115, v116, v117) = (v160, v159, splat(0u32 as u32));
								break 'b13;
							}
						} else {
							(v115, v116, v117) = (v128, v129, splat(0u32 as u32));
							break 'b13;
						}
					} else {
						(v115, v116, v117) = (v70, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					}
				}
				v118 = bic_r(v71, v115);
				v119 = any(&v118);
				if v119 {
					'b28: {
						v357 = lda_u64(v45, v118);
						v358 = add64(a0, splat64(200u64 as u64));
						v359 = i06eb4fff08c6e271(cx, fp.wrapping_add(39424), v118, v357, v358, v53);
						v361 = cne_r(v359, splat(4294967295u32 as u32));
						v362 = and_r(v118, v361);
						v363 = any(&v362);
						if v363 {
							v366 = fla((fp as u64).wrapping_add(39424), 56);
							cpy(at((fp as u64).wrapping_add(39424), iota(0), 56), l64(v358), &v362, 56);
							v368 = fla((fp as u64).wrapping_add(39432), 56);
							v369 = ld_u64(((fp as u64).wrapping_add(39432)) as *const u8, iota(0), 56);
							v374 = lda_u32_o(add64(v369, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v359)), R([vdupq_n_u32(0); 1]))), v362);
							v375 = ie436c6abc990230f(cx, fp.wrapping_add(39424), v362, v358, v359);
							v377 = cge_r(v374, v375);
							v378 = and_r(v362, v377);
							v379 = bsl_r(v378, splat(0u32 as u32), v116);
							v380 = orr_r(v115, v378);
							v381 = bic_r(v362, v380);
							v382 = any(&v381);
							if v382 {
								v391 = fla((fp as u64).wrapping_add(45056), 56);
								cpy(at((fp as u64).wrapping_add(45056), iota(0), 56), l64(v358), &v381, 56);
								v393 = ld_u64(((fp as u64).wrapping_add(45056)) as *const u8, iota(0), 56);
								v394 = fla((fp as u64).wrapping_add(45088), 56);
								v395 = ld_u32(((fp as u64).wrapping_add(45088)) as *const u8, iota(0), 56);
								v400 = lda_u32_o(add64(v393, mul64(cat_w(add_r(v395, v359), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v381);
								v401 = i1a9b9e697edaab4d(cx, fp.wrapping_add(47616), v381, a0, v400);
								(v404, v405, v406, v407, v408) = (v381, v374, v380, v117, v379);
								'l31: loop {
									'b47: {
										v409 = any(&v404);
										if v409 {
											v419 = clt_r(v405, v375);
											v420 = and_r(v404, v419);
											v421 = any(&v420);
											if v421 {
												'b59: {
													v424 = i7078b09201ec8cd3(cx, fp.wrapping_add(39424), v420, a0);
													v426 = ne64(v424, splat64(0u64 as u64));
													v427 = and_r(v420, v426);
													v428 = any(&v427);
													if v428 {
														{ let mut b = bits(&v427); if b != 0 { let a = l64(add64(v424, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b59;
													} else {
														break 'b59;
													}
												}
												'b72: {
													v435 = i6c592c32a5f729ce(cx, fp.wrapping_add(39424), v420, a0, a1, a2, v401, v405);
													v437 = ceq_r(v435, R([vdupq_n_u32(0); 1]));
													v438 = and_r(v420, v437);
													v439 = bic_r(v420, v438);
													v440 = bic_r(v439, v406);
													v441 = any(&v440);
													if v441 {
														v444 = lda_u64(add64(v401, splat64(600u64 as u64)), v440);
														v450 = lda_u32(add64(v401, add64(v444, mul64(splat64(4u64 as u64), cat_w(v405, R([vdupq_n_u32(0); 1]))))), v440);
														v451 = i73fc007295305bc5(cx, fp.wrapping_add(39424), v440, a0, a1, a2, v405, v450, a4, a5, v407);
														v452 = bsl_r(v440, v451, v407);
														if a3 {
															v461 = bsl_r(v440, v451, v408);
															v462 = orr_r(v406, v440);
															(v455, v456, v457) = (v462, v452, v461);
															break 'b72;
														} else {
															(v455, v456, v457) = (v406, v452, v408);
															break 'b72;
														}
													} else {
														(v455, v456, v457) = (v406, v407, v408);
														break 'b72;
													}
												}
												v458 = bic_r(v420, v455);
												v459 = any(&v458);
												if v459 {
													v465 = add_r(v405, splat(1u32 as u32));
													(v404, v405, v406, v407, v408) = (v458, v465, v455, v456, v457);
													continue 'l31;
												} else {
													(v411, v412, v413) = (v455, v456, v457);
													break 'b47;
												}
											} else {
												(v411, v412, v413) = (v406, v407, v408);
												break 'b47;
											}
										} else {
											(v411, v412, v413) = (v406, v407, v408);
											break 'b47;
										}
									}
									v414 = bic_r(v381, v411);
									v415 = bsl_r(v414, v412, v413);
									v416 = orr_r(v411, v414);
									(v385, v386, v387) = (v416, v415, v412);
									break 'b28;
								}
							} else {
								(v385, v386, v387) = (v380, v379, v117);
								break 'b28;
							}
						} else {
							(v385, v386, v387) = (v115, v116, v117);
							break 'b28;
						}
					}
					v388 = bic_r(v118, v385);
					v389 = any(&v388);
					if v389 {
						v468 = fla((fp as u64).wrapping_add(39424), 56);
						cpy(at((fp as u64).wrapping_add(39424), iota(0), 56), l64(v358), &v388, 56);
						v470 = fla((fp as u64).wrapping_add(39464), 56);
						v471 = ld_u32(((fp as u64).wrapping_add(39464)) as *const u8, iota(0), 56);
						v472 = cle_r(v471, splat(1u32 as u32));
						v473 = v472;
						v474 = bic_r(v388, v473);
						v475 = fla((fp as u64).wrapping_add(39468), 56);
						v476 = ld_u32(((fp as u64).wrapping_add(39468)) as *const u8, iota(0), 56);
						v480 = ceq_r(orr_r(v472, ceq_r(v476, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v481 = and_r(v388, v480);
						v482 = bsl_r(v481, splat(0u32 as u32), v386);
						v483 = orr_r(v385, v481);
						v484 = bic_r(v388, v483);
						v485 = any(&v484);
						if v485 {
							'b56: {
								v488 = lda_u64(v45, v484);
								v489 = mul_r(splat(8u32 as u32), v53);
								v495 = lda_u32_o(add64(v488, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v489, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v484);
								v496 = lda_u64(v45, v484);
								v502 = lda_u32_o(add64(v496, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v489, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v484);
								v503 = ceq_r(v495, splat(4294967295u32 as u32));
								v504 = v503;
								v505 = bic_r(v484, v504);
								v506 = any(&v505);
								if v506 {
									'b60: {
										v509 = fla((fp as u64).wrapping_add(45312), 80);
										v510 = (l64(a0)[first(&v505) & 7] as u64);
										v512 = eq64(a0, splat64(v510 as u64));
										v513 = bic_r(v505, v512);
										v514 = any(&v513);
										if v514 {
											v538 = (fp as u64).wrapping_add(45312);
											v539 = (fp as u64).wrapping_add(57344);
											i84ce7911960dc407(cx, fp.wrapping_add(48640), v505, a0, v495, v538.wrapping_sub(v539));
											break 'b60;
										} else {
											v543 = (fp as u64).wrapping_add(45312);
											v544 = (fp as u64).wrapping_add(57344);
											ib98c7d81f1ec0611(cx, fp.wrapping_add(48640), v505, v510, v495, v543.wrapping_sub(v544));
											break 'b60;
										}
									}
									v549 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v550 = bsl_r(v505, v549, splat(0u32 as u32));
									v517 = v550;
									break 'b56;
								} else {
									v517 = splat(0u32 as u32);
									break 'b56;
								}
							}
							'b68: {
								v518 = lda_u64(v47, v484);
								v520 = lda_u32_o(add64(v518, v76), v484);
								v524 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v520.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v525 = bic_r(v484, v524);
								v527 = bsl_r(v525, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v528 = if226792124e99062(cx, fp.wrapping_add(39424), v484, a0, a1);
								v529 = v527;
								v530 = ia2680089e86b482d(cx, fp.wrapping_add(39424), v484, v358, v529, v528);
								v531 = sub_r(R([vdupq_n_u32(0); 1]), v529);
								v532 = ia2680089e86b482d(cx, fp.wrapping_add(39424), v484, v358, v531, v528);
								v534 = ceq_r(v502, splat(4294967295u32 as u32));
								v535 = and_r(v484, v534);
								v536 = any(&v535);
								if v536 {
									v554 = orr_r(v503, ceq_r(v532, R([vdupq_n_u32(0); 1])));
									v555 = and_r(v535, v554);
									v556 = bsl_r(v555, splat(0u32 as u32), v482);
									v557 = orr_r(v483, v555);
									v558 = bic_r(v535, v557);
									v559 = any(&v558);
									if v559 {
										'b81: {
											v568 = fla((fp as u64).wrapping_add(13824), 384);
											v569 = fla((fp as u64).wrapping_add(26112), 384);
											v570 = (l64(a0)[first(&v558) & 7] as u64);
											v572 = eq64(a0, splat64(v570 as u64));
											v573 = bic_r(v558, v572);
											v574 = any(&v573);
											if v574 {
												v577 = (fp as u64).wrapping_add(26112);
												v578 = (fp as u64).wrapping_add(57856);
												i649781273845d37e(cx, fp.wrapping_add(39424), v558, a0, v495, v577.wrapping_sub(v578));
												break 'b81;
											} else {
												v582 = (fp as u64).wrapping_add(26112);
												v583 = (fp as u64).wrapping_add(57856);
												if11508a1931ee4d0(cx, fp.wrapping_add(39424), v558, v570, v495, v582.wrapping_sub(v583));
												break 'b81;
											}
										}
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v558, 384);
										v588 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(39424), v558, v568);
										(v590, v591, v592, v593, v594) = (v558, v588, v557, v387, v556);
										'l87: loop {
											'b107: {
												v595 = any(&v590);
												if v595 {
													v605 = cne_r(v591, splat(4294967295u32 as u32));
													v606 = and_r(v590, v605);
													v607 = any(&v606);
													if v607 {
														'b123: {
															v610 = i09d3282f274d54f1(cx, fp.wrapping_add(39424), v606, a0, a1, a2, v53, v495, v591, v67);
															v611 = ceq_r(v610, R([vdupq_n_u32(0); 1]));
															v612 = v611;
															v613 = bic_r(v606, v612);
															v614 = any(&v613);
															if v614 {
																v617 = i2774f36cadd6cde4(cx, fp.wrapping_add(39424), v613, a0, a1, a2, v53, v591, (-1i64 as i32));
																v619 = bsl_r(v613, ceq_r(v617, R([vdupq_n_u32(0); 1])), v611);
																v622 = v619;
																break 'b123;
															} else {
																v622 = v611;
																break 'b123;
															}
														}
														'b140: {
															v623 = v622;
															v624 = and_r(v606, v623);
															v625 = bic_r(v606, v624);
															v626 = bic_r(v625, v592);
															v627 = any(&v626);
															if v627 {
																'b146: {
																	v629 = i7b6d011d130e8012(cx, fp.wrapping_add(39424), v626, a0, a1, a2, v53, a6, v591, v531, v495, a4, a5, v593);
																	v630 = bsl_r(v626, v629, v593);
																	if a3 {
																		v640 = bsl_r(v626, cgt_r(v630, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																		v643 = v640;
																		break 'b146;
																	} else {
																		v643 = splat(if a3 { u32::MAX } else { 0 });
																		break 'b146;
																	}
																}
																v644 = v643;
																v645 = and_r(v626, v644);
																v646 = bsl_r(v645, v630, v594);
																v647 = orr_r(v592, v645);
																(v633, v634, v635) = (v647, v630, v646);
																break 'b140;
															} else {
																(v633, v634, v635) = (v592, v593, v594);
																break 'b140;
															}
														}
														v636 = bic_r(v606, v633);
														v637 = any(&v636);
														if v637 {
															v649 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(39424), v636, v568);
															(v590, v591, v592, v593, v594) = (v636, v649, v633, v634, v635);
															continue 'l87;
														} else {
															(v597, v598, v599) = (v633, v634, v635);
															break 'b107;
														}
													} else {
														(v597, v598, v599) = (v592, v593, v594);
														break 'b107;
													}
												} else {
													(v597, v598, v599) = (v592, v593, v594);
													break 'b107;
												}
											}
											v600 = bic_r(v558, v597);
											v601 = bsl_r(v600, v598, v599);
											v602 = orr_r(v597, v600);
											(v562, v563, v564) = (v602, v598, v601);
											break 'b68;
										}
									} else {
										(v562, v563, v564) = (v557, v387, v556);
										break 'b68;
									}
								} else {
									(v562, v563, v564) = (v483, v387, v482);
									break 'b68;
								}
							}
							v565 = bic_r(v484, v562);
							v566 = any(&v565);
							if v566 {
								'b90: {
									v652 = i7078b09201ec8cd3(cx, fp.wrapping_add(39424), v565, a0);
									v653 = v530;
									v654 = and_r(v565, v653);
									v655 = bic_r(v565, v653);
									v656 = any(&v654);
									if v656 {
										v659 = bic_r(v654, v534);
										v660 = any(&v659);
										if v660 {
											'b108: {
												v666 = fla((fp as u64).wrapping_add(45312), 80);
												v667 = (l64(a0)[first(&v659) & 7] as u64);
												v669 = eq64(a0, splat64(v667 as u64));
												v670 = bic_r(v659, v669);
												v671 = any(&v670);
												if v671 {
													v674 = (fp as u64).wrapping_add(45312);
													v675 = (fp as u64).wrapping_add(57344);
													i84ce7911960dc407(cx, fp.wrapping_add(48640), v659, a0, v502, v674.wrapping_sub(v675));
													break 'b108;
												} else {
													v679 = (fp as u64).wrapping_add(45312);
													v680 = (fp as u64).wrapping_add(57344);
													ib98c7d81f1ec0611(cx, fp.wrapping_add(48640), v659, v667, v502, v679.wrapping_sub(v680));
													break 'b108;
												}
											}
											v685 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v686 = bsl_r(v659, v685, splat(0u32 as u32));
											v663 = v686;
											break 'b90;
										} else {
											v663 = splat(0u32 as u32);
											break 'b90;
										}
									} else {
										v663 = splat(v18 as u32);
										break 'b90;
									}
								}
								v664 = bsl_r(v655, v517, v663);
								(v688, v689, v690, v691, v692) = (v565, v517, v562, v563, v564);
								'l99: loop {
									'b119: {
										v693 = any(&v688);
										if v693 {
											v702 = clt_r(v689, v664);
											v703 = and_r(v688, v702);
											v704 = any(&v703);
											if v704 {
												'b134: {
													v708 = ne64(v652, splat64(0u64 as u64));
													v709 = and_r(v703, v708);
													v710 = any(&v709);
													if v710 {
														{ let mut b = bits(&v709); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b134;
													} else {
														break 'b134;
													}
												}
												'b149: {
													v717 = ia69503b155712b21(cx, fp.wrapping_add(39424), v703, a0, v502, v689);
													v718 = ceq_r(v717, R([vdupq_n_u32(0); 1]));
													v719 = v718;
													v720 = bic_r(v703, v719);
													v721 = any(&v720);
													if v721 {
														v723 = i09d3282f274d54f1(cx, fp.wrapping_add(39424), v720, a0, a1, a2, v53, v502, v689, v67);
														v725 = bsl_r(v720, ceq_r(v723, R([vdupq_n_u32(0); 1])), v718);
														v728 = v725;
														break 'b149;
													} else {
														v728 = v718;
														break 'b149;
													}
												}
												'b159: {
													v729 = v728;
													v730 = bic_r(v703, v729);
													v731 = any(&v730);
													if v731 {
														v733 = i2774f36cadd6cde4(cx, fp.wrapping_add(39424), v730, a0, a1, a2, v53, v689, (1i64 as i32));
														v735 = bsl_r(v730, ceq_r(v733, R([vdupq_n_u32(0); 1])), v728);
														v738 = v735;
														break 'b159;
													} else {
														v738 = v728;
														break 'b159;
													}
												}
												'b171: {
													v739 = v738;
													v740 = and_r(v703, v739);
													v741 = bic_r(v703, v740);
													v742 = bic_r(v741, v690);
													v743 = any(&v742);
													if v743 {
														'b176: {
															v745 = i7b6d011d130e8012(cx, fp.wrapping_add(39424), v742, a0, a1, a2, v53, a6, v689, v529, v502, a4, a5, v691);
															v746 = bsl_r(v742, v745, v691);
															if a3 {
																v756 = bsl_r(v742, cgt_r(v746, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																v759 = v756;
																break 'b176;
															} else {
																v759 = splat(if a3 { u32::MAX } else { 0 });
																break 'b176;
															}
														}
														v760 = v759;
														v761 = and_r(v742, v760);
														v762 = bsl_r(v761, v746, v692);
														v763 = orr_r(v690, v761);
														(v749, v750, v751) = (v763, v746, v762);
														break 'b171;
													} else {
														(v749, v750, v751) = (v690, v691, v692);
														break 'b171;
													}
												}
												v752 = bic_r(v703, v749);
												v753 = any(&v752);
												if v753 {
													v765 = add_r(v689, splat(1u32 as u32));
													(v688, v689, v690, v691, v692) = (v752, v765, v749, v750, v751);
													continue 'l99;
												} else {
													(v695, v696, v697) = (v749, v750, v751);
													break 'b119;
												}
											} else {
												(v695, v696, v697) = (v690, v691, v692);
												break 'b119;
											}
										} else {
											(v695, v696, v697) = (v690, v691, v692);
											break 'b119;
										}
									}
									v698 = bic_r(v565, v695);
									v699 = any(&v698);
									if v699 {
										v770 = orr_r(v503, ceq_r(v532, R([vdupq_n_u32(0); 1])));
										v771 = and_r(v698, v770);
										v772 = bsl_r(v771, v696, v697);
										v773 = orr_r(v695, v771);
										v774 = bic_r(v698, v773);
										v775 = any(&v774);
										if v775 {
											(v780, v781) = (v774, v502);
											'l143: loop {
												'b158: {
													v782 = any(&v780);
													if v782 {
														v789 = cne_r(v781, splat(4294967295u32 as u32));
														v792 = and_r(v789, cne_r(v781, v495));
														v793 = and_r(v780, v792);
														v794 = any(&v793);
														if v794 {
															'b166: {
																v797 = fla((fp as u64).wrapping_add(14336), 80);
																v798 = (l64(a0)[first(&v793) & 7] as u64);
																v800 = eq64(a0, splat64(v798 as u64));
																v801 = bic_r(v793, v800);
																v802 = any(&v801);
																if v802 {
																	v805 = (fp as u64).wrapping_add(14336);
																	v806 = (fp as u64).wrapping_add(48128);
																	i84ce7911960dc407(cx, fp.wrapping_add(39424), v793, a0, v781, v805.wrapping_sub(v806));
																	break 'b166;
																} else {
																	v810 = (fp as u64).wrapping_add(14336);
																	v811 = (fp as u64).wrapping_add(48128);
																	ib98c7d81f1ec0611(cx, fp.wrapping_add(39424), v793, v798, v781, v810.wrapping_sub(v811));
																	break 'b166;
																}
															}
															v816 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v817 = bsl_r(v793, v816, v781);
															v818 = bic_r(v793, v773);
															(v780, v781) = (v818, v817);
															continue 'l143;
														} else {
															break 'b158;
														}
													} else {
														break 'b158;
													}
												}
												'b168: {
													v785 = ceq_r(v781, v495);
													v786 = and_r(v774, v785);
													v787 = any(&v786);
													if v787 {
														v820 = bsl_r(v786, v502, v781);
														(v829, v830, v831, v832, v833, v834) = (v786, v820, splat(v18 as u32), v773, v696, v772);
														'l167: loop {
															'b181: {
																v835 = any(&v829);
																if v835 {
																	v842 = cne_r(v830, v495);
																	v843 = and_r(v829, v842);
																	v844 = any(&v843);
																	if v844 {
																		'b187: {
																			v847 = fla((fp as u64).wrapping_add(14336), 80);
																			v848 = fla((fp as u64).wrapping_add(16896), 80);
																			v849 = (l64(a0)[first(&v843) & 7] as u64);
																			v851 = eq64(a0, splat64(v849 as u64));
																			v852 = bic_r(v843, v851);
																			v853 = any(&v852);
																			if v853 {
																				v856 = (fp as u64).wrapping_add(16896);
																				v857 = (fp as u64).wrapping_add(48128);
																				i84ce7911960dc407(cx, fp.wrapping_add(39424), v843, a0, v830, v856.wrapping_sub(v857));
																				break 'b187;
																			} else {
																				v861 = (fp as u64).wrapping_add(16896);
																				v862 = (fp as u64).wrapping_add(48128);
																				ib98c7d81f1ec0611(cx, fp.wrapping_add(39424), v843, v849, v830, v861.wrapping_sub(v862));
																				break 'b187;
																			}
																		}
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v843, 80);
																		v868 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v869 = bsl_r(v843, v868, v831);
																		v870 = i13888049e247ea3d(cx, fp.wrapping_add(39424), v843, v847);
																		(v872, v873, v874, v875, v876) = (v843, 0u32, v832, v833, v834);
																		'l191: loop {
																			'b199: {
																				v877 = any(&v872);
																				if v877 {
																					v886 = clt_r(splat(v873 as u32), v870);
																					v887 = and_r(v872, v886);
																					v888 = any(&v887);
																					if v888 {
																						'b205: {
																							v892 = ne64(v652, splat64(0u64 as u64));
																							v893 = and_r(v887, v892);
																							v894 = any(&v893);
																							if v894 {
																								{ let mut b = bits(&v893); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																								break 'b205;
																							} else {
																								break 'b205;
																							}
																						}
																						'b211: {
																							v901 = id4eff6210759c24c(cx, fp.wrapping_add(39424), v887, a0, v847, splat(v873 as u32));
																							v902 = ceq_r(v901, splat(4294967295u32 as u32));
																							v904 = orr_r(v902, cge_r(v901, v517));
																							v905 = v904;
																							v906 = bic_r(v887, v905);
																							v907 = any(&v906);
																							if v907 {
																								v909 = ia69503b155712b21(cx, fp.wrapping_add(39424), v906, a0, v869, v901);
																								v911 = bsl_r(v906, ceq_r(v909, R([vdupq_n_u32(0); 1])), v904);
																								v914 = v911;
																								break 'b211;
																							} else {
																								v914 = v904;
																								break 'b211;
																							}
																						}
																						'b217: {
																							v915 = v914;
																							v916 = bic_r(v887, v915);
																							v917 = any(&v916);
																							if v917 {
																								v919 = i09d3282f274d54f1(cx, fp.wrapping_add(39424), v916, a0, a1, a2, v53, v495, v901, v67);
																								v921 = bsl_r(v916, ceq_r(v919, R([vdupq_n_u32(0); 1])), v914);
																								v924 = v921;
																								break 'b217;
																							} else {
																								v924 = v914;
																								break 'b217;
																							}
																						}
																						'b225: {
																							v925 = v924;
																							v926 = bic_r(v887, v925);
																							v927 = any(&v926);
																							if v927 {
																								v929 = i2774f36cadd6cde4(cx, fp.wrapping_add(39424), v926, a0, a1, a2, v53, v901, (-1i64 as i32));
																								v931 = bsl_r(v926, ceq_r(v929, R([vdupq_n_u32(0); 1])), v924);
																								v934 = v931;
																								break 'b225;
																							} else {
																								v934 = v924;
																								break 'b225;
																							}
																						}
																						'b233: {
																							v935 = v934;
																							v936 = and_r(v887, v935);
																							v937 = bic_r(v887, v936);
																							v938 = bic_r(v937, v874);
																							v939 = any(&v938);
																							if v939 {
																								'b234: {
																									v941 = i7b6d011d130e8012(cx, fp.wrapping_add(39424), v938, a0, a1, a2, v53, a6, v901, v531, v495, a4, a5, v875);
																									v942 = bsl_r(v938, v941, v875);
																									if a3 {
																										v952 = bsl_r(v938, cgt_r(v942, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																										v955 = v952;
																										break 'b234;
																									} else {
																										v955 = splat(if a3 { u32::MAX } else { 0 });
																										break 'b234;
																									}
																								}
																								v956 = v955;
																								v957 = and_r(v938, v956);
																								v958 = bsl_r(v957, v942, v876);
																								v959 = orr_r(v874, v957);
																								(v945, v946, v947) = (v959, v942, v958);
																								break 'b233;
																							} else {
																								(v945, v946, v947) = (v874, v875, v876);
																								break 'b233;
																							}
																						}
																						v948 = bic_r(v887, v945);
																						v949 = any(&v948);
																						if v949 {
																							v961 = v873.wrapping_add(1u32);
																							(v872, v873, v874, v875, v876) = (v948, v961, v945, v946, v947);
																							continue 'l191;
																						} else {
																							(v879, v880, v881) = (v945, v946, v947);
																							break 'b199;
																						}
																					} else {
																						(v879, v880, v881) = (v874, v875, v876);
																						break 'b199;
																					}
																				} else {
																					(v879, v880, v881) = (v874, v875, v876);
																					break 'b199;
																				}
																			}
																			v882 = bic_r(v843, v879);
																			v883 = bsl_r(v882, v869, v830);
																			(v829, v830, v831, v832, v833, v834) = (v882, v883, v869, v879, v880, v881);
																			continue 'l167;
																		}
																	} else {
																		break 'b181;
																	}
																} else {
																	break 'b181;
																}
															}
															v837 = bic_r(v786, v832);
															v838 = bsl_r(v837, v833, v834);
															v839 = orr_r(v832, v837);
															(v823, v824, v825) = (v839, v833, v838);
															break 'b168;
														}
													} else {
														(v823, v824, v825) = (v773, v696, v772);
														break 'b168;
													}
												}
												v826 = bic_r(v774, v823);
												v827 = any(&v826);
												if v827 {
													(v966, v967, v968, v969, v970) = (v826, 0u32, v823, v824, v825);
													'l182: loop {
														'b190: {
															v971 = any(&v966);
															if v971 {
																v980 = clt_r(splat(v967 as u32), v517);
																v981 = and_r(v966, v980);
																v982 = any(&v981);
																if v982 {
																	'b196: {
																		v986 = ne64(v652, splat64(0u64 as u64));
																		v987 = and_r(v981, v986);
																		v988 = any(&v987);
																		if v988 {
																			{ let mut b = bits(&v987); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b196;
																		} else {
																			break 'b196;
																		}
																	}
																	'b204: {
																		v995 = ia69503b155712b21(cx, fp.wrapping_add(39424), v981, a0, v495, splat(v967 as u32));
																		v996 = ceq_r(v995, R([vdupq_n_u32(0); 1]));
																		v997 = v996;
																		v998 = bic_r(v981, v997);
																		v999 = any(&v998);
																		if v999 {
																			v1001 = ia69503b155712b21(cx, fp.wrapping_add(39424), v998, a0, v502, splat(v967 as u32));
																			v1002 = bsl_r(v998, v1001, v996);
																			v1005 = v1002;
																			break 'b204;
																		} else {
																			v1005 = v996;
																			break 'b204;
																		}
																	}
																	'b210: {
																		v1006 = v1005;
																		v1007 = bic_r(v981, v1006);
																		v1008 = any(&v1007);
																		if v1008 {
																			v1010 = i09d3282f274d54f1(cx, fp.wrapping_add(39424), v1007, a0, a1, a2, v53, v495, splat(v967 as u32), v67);
																			v1012 = bsl_r(v1007, ceq_r(v1010, R([vdupq_n_u32(0); 1])), v1005);
																			v1015 = v1012;
																			break 'b210;
																		} else {
																			v1015 = v1005;
																			break 'b210;
																		}
																	}
																	'b216: {
																		v1016 = v1015;
																		v1017 = bic_r(v981, v1016);
																		v1018 = any(&v1017);
																		if v1018 {
																			v1020 = i2774f36cadd6cde4(cx, fp.wrapping_add(39424), v1017, a0, a1, a2, v53, splat(v967 as u32), (-1i64 as i32));
																			v1022 = bsl_r(v1017, ceq_r(v1020, R([vdupq_n_u32(0); 1])), v1015);
																			v1025 = v1022;
																			break 'b216;
																		} else {
																			v1025 = v1015;
																			break 'b216;
																		}
																	}
																	'b224: {
																		v1026 = v1025;
																		v1027 = and_r(v981, v1026);
																		v1028 = bic_r(v981, v1027);
																		v1029 = bic_r(v1028, v968);
																		v1030 = any(&v1029);
																		if v1030 {
																			'b226: {
																				v1032 = i7b6d011d130e8012(cx, fp.wrapping_add(39424), v1029, a0, a1, a2, v53, a6, splat(v967 as u32), v531, v495, a4, a5, v969);
																				v1033 = bsl_r(v1029, v1032, v969);
																				if a3 {
																					v1043 = bsl_r(v1029, cgt_r(v1033, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																					v1046 = v1043;
																					break 'b226;
																				} else {
																					v1046 = splat(if a3 { u32::MAX } else { 0 });
																					break 'b226;
																				}
																			}
																			v1047 = v1046;
																			v1048 = and_r(v1029, v1047);
																			v1049 = bsl_r(v1048, v1033, v970);
																			v1050 = orr_r(v968, v1048);
																			(v1036, v1037, v1038) = (v1050, v1033, v1049);
																			break 'b224;
																		} else {
																			(v1036, v1037, v1038) = (v968, v969, v970);
																			break 'b224;
																		}
																	}
																	v1039 = bic_r(v981, v1036);
																	v1040 = any(&v1039);
																	if v1040 {
																		v1052 = v967.wrapping_add(1u32);
																		(v966, v967, v968, v969, v970) = (v1039, v1052, v1036, v1037, v1038);
																		continue 'l182;
																	} else {
																		(v973, v974, v975) = (v1036, v1037, v1038);
																		break 'b190;
																	}
																} else {
																	(v973, v974, v975) = (v968, v969, v970);
																	break 'b190;
																}
															} else {
																(v973, v974, v975) = (v968, v969, v970);
																break 'b190;
															}
														}
														v976 = bic_r(v826, v973);
														v977 = bsl_r(v976, v974, v975);
														v57 = v977;
														break 'b5;
													}
												} else {
													v57 = v825;
													break 'b5;
												}
											}
										} else {
											v57 = v772;
											break 'b5;
										}
									} else {
										v57 = v697;
										break 'b5;
									}
								}
							} else {
								v57 = v564;
								break 'b5;
							}
						} else {
							v57 = v482;
							break 'b5;
						}
					} else {
						v57 = v386;
						break 'b5;
					}
				} else {
					v57 = v116;
					break 'b5;
				}
			} else {
				v57 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v55 = ic3d8531e3599042a(cx, fp.wrapping_add(0), v3, v34, a1, a2, a3, v38, a5, a6);
			v57 = v55;
			break 'b5;
		}
	}
	return v57;
}

/// `wave_gate_lowest_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08d2dc3bbfee229d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i07e6bb15cd862a35(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `atoms_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0903fdc3688ad533(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = cat_w(and_r(v17, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32_o(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 1]))), v2);
			v28 = lo::<1, 2>(add64(v20, mul64(sx64(v24), splat64((8i64 as i64) as u64))));
			v33 = lda_u32_o(add64(v14, cat_w(add_r(v28, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i7f443269d13acb74(cx, fp.wrapping_add(0), v2, v8, a1);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i093c902c0a85324c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v34 = 0u32;
			break 'b3;
		} else {
			v34 = 1u32;
			break 'b3;
		}
	}
	return v34;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09417a667a5ff2c7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: u64;
	let mut v18: u64;
	let mut v45: u32;
	let mut v29: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v42: u32;
	let mut v40: u32;
	let mut v43: R<1>;
	'b8: {
		'b3: {
			v3 = k;
			v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
			v13 = (words1(v12)[first(&v3) & 7] as u32);
			v14 = (v13 > v10);
			if v14 {
				break 'b3;
			} else {
				if ((a1 > v10.wrapping_sub(v13))) {
					break 'b3;
				} else {
					v45 = v13;
					break 'b8;
				}
			}
		}
		'b9: {
			v16 = (v13 as u64);
			v18 = v16.wrapping_add(((a1 as u64)));
			if v14 {
				v29 = v16;
				break 'b9;
			} else {
				v27 = (v10 as u64);
				v29 = v27;
				break 'b9;
			}
		}
		'b12: {
			if ((v18 > v29)) {
				v32 = v18.wrapping_sub(v29);
				v35 = v32;
				break 'b12;
			} else {
				v35 = 0u64;
				break 'b12;
			}
		}
		'b15: {
			v36 = a0.wrapping_add(340u64);
			if ((v35 > 4294967295u64)) {
				v42 = 4294967295u32;
				break 'b15;
			} else {
				v40 = (v35 as u32);
				v42 = v40;
				break 'b15;
			}
		}
		{ let b = bits(&v3); if b != 0 { let x = (v42 as u32); let _ = AtomicU32::from_ptr((v36 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
		v45 = 4294967295u32;
		break 'b8;
	}
	return v45;
}

/// `consolidate_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0955eacec399914a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = v24;
			break 'b3;
		}
	}
	return v36;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096e323836348b27(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64) {
	let mut v0: R<1>;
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
	v22 = i3da52405010071fc(cx, fp.wrapping_add(18432), v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i3da52405010071fc(cx, fp.wrapping_add(18432), v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i3da52405010071fc(cx, fp.wrapping_add(18432), v0, a0, ((v54 as u32)));
	v57 = (fp as u64).wrapping_add(6400);
	v58 = (fp as u64).wrapping_add(26112);
	i2caf7406455e8e5a(cx, fp.wrapping_add(18432), v0, v22, v28, v36, v42, v48, v56, a2, v57.wrapping_sub(v58));
	v61 = (fp as u64).wrapping_add(12288);
	v62 = a4.wrapping_add(v61);
	core::ptr::copy((v57 as u64) as *const u8, (v62 as u64) as *mut u8, 184);
	return ;
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09827305596f7fd8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v41: R<1>;
	let mut v29: u32;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	let mut v82: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v41 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = v25.wrapping_sub(1u32);
			if ((((v25 & v29)) != 0u32)) {
				v41 = splat(4294967295u32 as u32);
				break 'b6;
			} else {
				'b12: {
					v34 = (((v14 as u64)) as *const u64).read_unaligned();
					v36 = ((v34 as u32)).wrapping_add(32u32);
					v37 = id5f6239bb90403cb(cx, fp.wrapping_add(3072), v1, a1, a2, a3);
					v38 = and_r(v37, splat(v29 as u32));
					if ((0u32 < v25)) {
						(v43, v44, v45, v46, v47) = (v1, v38, splat(v13 as u32), v6, 0u32);
						'l11: loop {
							'b15: {
								v49 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v44));
								v52 = ld_u32(base_on(&v43, 0u64.wrapping_add((a0 as u64))), ix_on(v43, v49), 1);
								v54 = ceq_r(v52, splat(0u32 as u32));
								v55 = and_r(v43, v54);
								v56 = bsl_r(v55, splat(4294967295u32 as u32), v45);
								v57 = orr_r(v46, v55);
								v58 = bic_r(v43, v57);
								v59 = any(&v58);
								if v59 {
									v68 = i989b229ce01fa065(cx, fp.wrapping_add(3072), v58, a0, v52, a1, a2, a3);
									v69 = v68;
									v70 = and_r(v58, v69);
									v71 = bsl_r(v70, v52, v56);
									v72 = orr_r(v57, v70);
									(v75, v76) = (v72, v71);
									break 'b15;
								} else {
									(v75, v76) = (v57, v56);
									break 'b15;
								}
							}
							v77 = bic_r(v43, v75);
							v78 = any(&v77);
							if v78 {
								v80 = v47.wrapping_add(1u32);
								v82 = and_r(add_r(v44, splat(1u32 as u32)), splat(v29 as u32));
								if v78 {
									if ((v80 < v25)) {
										(v43, v44, v45, v46, v47) = (v77, v82, v76, v75, v80);
										continue 'l11;
									} else {
										(v61, v62) = (v75, v76);
										break 'b12;
									}
								} else {
									(v61, v62) = (v75, v76);
									break 'b12;
								}
							} else {
								(v61, v62) = (v75, v76);
								break 'b12;
							}
						}
					} else {
						(v61, v62) = (v6, splat(v13 as u32));
						break 'b12;
					}
				}
				v63 = bic_r(v1, v61);
				v64 = bsl_r(v63, splat(4294967295u32 as u32), v62);
				v41 = v64;
				break 'b6;
			}
		}
	}
	return v41;
}

/// `ch_pv_kind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09b55b3f9662b277(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v9: i64;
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
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v9 = 0i64;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ceq_r(a3, splat(4294967294u32 as u32));
				v28 = v27;
				v29 = bic_r(v1, v28);
				v30 = any(&v29);
				if v30 {
					v36 = ib92b1ea119b711bd(cx, fp.wrapping_add(9728), v29, a0, a1, a3);
					v37 = bsl_r(v29, v36, v27);
					v40 = v37;
					break 'b6;
				} else {
					v40 = v27;
					break 'b6;
				}
			}
			'b9: {
				v41 = v40;
				v42 = and_r(v1, v41);
				v43 = any(&v42);
				if v43 {
					v46 = lda_u32_o(add64(a1, splat64(416u64 as u64)), v42);
					v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					(v50, v51) = (v42, v47);
					break 'b9;
				} else {
					(v50, v51) = (v6, splat64(v9 as u64));
					break 'b9;
				}
			}
			v52 = bic_r(v1, v50);
			v53 = any(&v52);
			if v53 {
				v56 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v52);
				v57 = i2a8758219f01828e(cx, fp.wrapping_add(9728), v52, a0, v56, a3, splat(4u32 as u32));
				v58 = bsl_w(v52, v57, v51);
				v34 = v58;
				break 'b5;
			} else {
				v34 = v51;
				break 'b5;
			}
		} else {
			v32 = ica79bff74976c4d5(cx, fp.wrapping_add(0), v1, v11, v15, v20, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09c4797b04e8dccb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v88: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v89: u64;
	let mut v55: R<2>;
	let mut v90: u64;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i1fbf4fccf61dfe87(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = id7b56c5e5dc85408(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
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
						v39 = fla((fp as u64).wrapping_add(7168), 4);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v88 = v41.wrapping_shl(5u64 as u32);
						v42 = add64(v39, splat64(v88 as u64));
						v44 = idd92afabcba509be(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let v: R<2> = v44; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v31, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v31, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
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
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 4);
			v89 = (fp as u64).wrapping_add(7168);
			v55 = fla((fp as u64).wrapping_add(8192), 4);
			v90 = (fp as u64).wrapping_add(8192);
			v56 = i60e4abae1200018a(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v89, v90);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v76 = i6c2029adf23c09f0(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8320), 4);
				v78 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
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

/// `wv_xfits_but`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09d3282f274d54f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v20: bool;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v127: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = false;
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			(v32, v33, v34, v35) = (v2, 0u32, splat(if v20 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v43 = add64(a0, splat64(176u64 as u64));
						v44 = lda_u64(v43, v32);
						v48 = lda_u32(add64(v44, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v32);
						v50 = clt_r(splat(v33 as u32), v48);
						v51 = and_r(v32, v50);
						v52 = any(&v51);
						if v52 {
							'b12: {
								v58 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v33))) as u32));
								v59 = lda_u64(v43, v51);
								v62 = lda_u32(add64(v59, cat_w(v58, R([vdupq_n_u32(0); 1]))), v51);
								v64 = ceq_r(v62, splat(3u32 as u32));
								v65 = and_r(v51, v64);
								v66 = bic_r(v51, v64);
								v67 = any(&v65);
								if v67 {
									v70 = add64(a0, splat64(184u64 as u64));
									v71 = lda_u64(v70, v65);
									v72 = ie899a2b9ed4755a0(cx, fp.wrapping_add(12288), v65, a0, v71, a3, a4, a5, splat(v33 as u32));
									v73 = lda_u64(v70, v65);
									v74 = lda_u64(v43, v65);
									v78 = lda_u32(add64(v74, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v65);
									v81 = ie899a2b9ed4755a0(cx, fp.wrapping_add(12288), v65, a0, v73, a3, a4, a5, and_r(R([{ let r = 0usize; vshlq_u32(v78.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
									v83 = ne64(v72, v81);
									v84 = and_r(v65, v83);
									v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v34);
									v86 = orr_r(v35, v84);
									(v89, v90) = (v85, v86);
									break 'b12;
								} else {
									(v89, v90) = (v34, v35);
									break 'b12;
								}
							}
							'b17: {
								v91 = any(&v66);
								if v91 {
									'b18: {
										v93 = cne_r(splat(v33 as u32), a6);
										v94 = v93;
										v95 = and_r(v66, v94);
										v96 = any(&v95);
										if v96 {
											v104 = id76b2dcb410319af(cx, fp.wrapping_add(12288), v95, a0, a1, a2, splat(v33 as u32));
											v105 = bsl_r(v95, v104, v93);
											v108 = v105;
											break 'b18;
										} else {
											v108 = v93;
											break 'b18;
										}
									}
									'b23: {
										v109 = v108;
										v110 = and_r(v66, v109);
										v111 = any(&v110);
										if v111 {
											v114 = lda_u64(add64(a0, splat64(184u64 as u64)), v110);
											v115 = ie899a2b9ed4755a0(cx, fp.wrapping_add(12288), v110, a0, v114, a3, a4, a5, splat(v33 as u32));
											v116 = i3a26cfce9c0d89dd(cx, fp.wrapping_add(12288), v110, a0, a1, a2, splat(v33 as u32));
											v118 = bsl_r(v110, ne64(v115, v116), v108);
											v121 = v118;
											break 'b23;
										} else {
											v121 = v108;
											break 'b23;
										}
									}
									v122 = v121;
									v123 = and_r(v66, v122);
									v124 = bsl_r(v123, splat(if false { u32::MAX } else { 0 }), v89);
									v125 = orr_r(v90, v123);
									(v99, v100) = (v125, v124);
									break 'b17;
								} else {
									(v99, v100) = (v90, v89);
									break 'b17;
								}
							}
							v101 = bic_r(v51, v99);
							v102 = any(&v101);
							if v102 {
								v127 = v33.wrapping_add(1u32);
								(v32, v33, v34, v35) = (v101, v127, v100, v99);
								continue 'l3;
							} else {
								(v38, v39) = (v99, v100);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v2, v38);
				v41 = bsl_r(v40, splat(if true { u32::MAX } else { 0 }), v39);
				v30 = v41;
				break 'b4;
			}
		} else {
			v28 = if56e2710479f15f6(cx, fp.wrapping_add(0), v2, v21, a1, a2, a3, a4, a5, a6);
			v30 = v28;
			break 'b4;
		}
	}
	return v30;
}

