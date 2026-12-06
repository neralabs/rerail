//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_fn_entries`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide828541da6ab6a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v19 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1));
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v25 = and_r(R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			(v31, v32) = (1u32, v25);
			'l3: loop {
				'b9: {
					v38 = lda_u32(add64(a0, cat_w(add_r(v19, splat(4u32.wrapping_mul(1u32.wrapping_add(v31)) as u32)), R([vdupq_n_u32(0); 1]))), v0);
					v39 = cne_r(v38, splat(0u32 as u32));
					v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v44 = and_r(v39, cgt_r(v41, v32));
					v45 = and_r(v0, v44);
					v46 = bsl_r(v45, v41, v32);
					v47 = any(&v0);
					if v47 {
						v51 = v31.wrapping_add(1u32);
						if v47 {
							if ((v51 < 3u32)) {
								(v31, v32) = (v51, v46);
								continue 'l3;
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
				v49 = add_r(v46, splat(1u32 as u32));
				v29 = v49;
				break 'b4;
			}
		} else {
			v27 = ie4cfb9e882df620b(cx, fp.wrapping_add(0), v0, v12, a1);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `drop_parts_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide9d243243698da4(cx: Cx) {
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
	ie342fd1eef3c5fad(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideb026fc176c0f07(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v58: u32;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v94: R<1>;
	let mut v98: R<1>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i63c349892c996ab8(cx, fp.wrapping_add(3072), v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words1(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v30, splat(a4 as u32));
				v49 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v30, splat(4294967295u32 as u32));
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v77 as u16)) as u32));
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 1])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v80, 1, v30, splat(v86 as u32));
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i117433da57ee1409(cx, fp.wrapping_add(3072), v30, a6);
			i59c653ec275f8b8a(cx, fp.wrapping_add(3072), v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i59c653ec275f8b8a(cx, fp.wrapping_add(3072), v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idebbd5fad8a1e61e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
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
			v22 = i66bf22d8191d49a1(cx, fp.wrapping_add(0), v1, v10, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idef9b2f009607094(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: u64;
	let mut v117: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v192: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v209: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v223: R<1>;
	let mut v229: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v243: u32;
	let mut v246: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v260: R<1>;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v280: u32;
	let mut v283: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<1>;
	let mut v303: u32;
	let mut v309: u32;
	let mut v310: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<1>;
	let mut v340: u32;
	let mut v346: u32;
	let mut v347: u64;
	let mut v349: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v354: u32;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v369: u32;
	let mut v371: R<1>;
	let mut v377: u32;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v391: u32;
	let mut v394: u32;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<1>;
	let mut v414: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v423: u32;
	let mut v424: u32;
	let mut v426: u32;
	let mut v428: u32;
	let mut v431: u32;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v443: u32;
	let mut v445: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v14);
	v67 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v14, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v14, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v14, v111);
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v116 = v81.wrapping_add(20u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v117.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v124 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v125 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v124);
						v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v128 = 320u32.wrapping_add(v127);
						v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
						v135 = v132;
						break 'b12;
					} else {
						v135 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v137 = clt_r(v104, splat(v135 as u32));
					v138 = and_r(v113, v137);
					v139 = any(&v138);
					if v139 {
						v141 = v78.wrapping_add(16u64);
						v142 = (((v141 as u64)) as *const u32).read_unaligned();
						v143 = i3da52405010071fc(cx, fp.wrapping_add(20480), v138, v64, v142);
						v144 = (((v141 as u64)) as *const u32).read_unaligned();
						v145 = i3da52405010071fc(cx, fp.wrapping_add(20480), v138, v64, v144);
						v147 = (((v145.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v149, 1, v138, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v155 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v155.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v161 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v162 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v161);
						v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v165 = 320u32.wrapping_add(v164);
						v167 = (((v162.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v169 = v165.wrapping_sub(v167).checked_div(4u32).unwrap_or(0);
						v172 = v169;
						break 'b18;
					} else {
						v172 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v174 = clt_r(v104, splat(v172 as u32));
					v175 = and_r(v113, v174);
					v176 = any(&v175);
					if v176 {
						v178 = v78.wrapping_add(20u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = i3da52405010071fc(cx, fp.wrapping_add(20480), v175, v64, v179);
						v181 = (((v178 as u64)) as *const u32).read_unaligned();
						v182 = i3da52405010071fc(cx, fp.wrapping_add(20480), v175, v64, v181);
						v184 = (((v182.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v186 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v180 as u64))) as *mut u8, v186, 1, v175, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v192 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v198 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v199 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v198);
						v201 = (((v199.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v202 = 320u32.wrapping_add(v201);
						v204 = (((v199.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v206 = v202.wrapping_sub(v204).checked_div(4u32).unwrap_or(0);
						v209 = v206;
						break 'b24;
					} else {
						v209 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v211 = clt_r(v104, splat(v209 as u32));
					v212 = and_r(v113, v211);
					v213 = any(&v212);
					if v213 {
						v215 = v78.wrapping_add(24u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = i3da52405010071fc(cx, fp.wrapping_add(20480), v212, v64, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = i3da52405010071fc(cx, fp.wrapping_add(20480), v212, v64, v218);
						v221 = (((v219.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(splat(v221 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v217 as u64))) as *mut u8, v223, 1, v212, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v229 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v229.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v235 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v236 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v235);
						v238 = (((v236.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v239 = 320u32.wrapping_add(v238);
						v241 = (((v236.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v243 = v239.wrapping_sub(v241).checked_div(4u32).unwrap_or(0);
						v246 = v243;
						break 'b30;
					} else {
						v246 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v248 = clt_r(v104, splat(v246 as u32));
					v249 = and_r(v113, v248);
					v250 = any(&v249);
					if v250 {
						v252 = v78.wrapping_add(28u64);
						v253 = (((v252 as u64)) as *const u32).read_unaligned();
						v254 = i3da52405010071fc(cx, fp.wrapping_add(20480), v249, v64, v253);
						v255 = (((v252 as u64)) as *const u32).read_unaligned();
						v256 = i3da52405010071fc(cx, fp.wrapping_add(20480), v249, v64, v255);
						v258 = (((v256.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v260 = add_r(splat(v258 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v254 as u64))) as *mut u8, v260, 1, v249, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v266 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v266.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v272 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v273 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v272);
						v275 = (((v273.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v276 = 320u32.wrapping_add(v275);
						v278 = (((v273.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v280 = v276.wrapping_sub(v278).checked_div(4u32).unwrap_or(0);
						v283 = v280;
						break 'b36;
					} else {
						v283 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v285 = clt_r(v104, splat(v283 as u32));
					v286 = and_r(v113, v285);
					v287 = any(&v286);
					if v287 {
						v289 = v78.wrapping_add(32u64);
						v290 = (((v289 as u64)) as *const u32).read_unaligned();
						v291 = i3da52405010071fc(cx, fp.wrapping_add(20480), v286, v64, v290);
						v292 = (((v289 as u64)) as *const u32).read_unaligned();
						v293 = i3da52405010071fc(cx, fp.wrapping_add(20480), v286, v64, v292);
						v295 = (((v293.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v297 = add_r(splat(v295 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v291 as u64))) as *mut u8, v297, 1, v286, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v303 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v303.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v309 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v310 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v309);
						v312 = (((v310.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v313 = 320u32.wrapping_add(v312);
						v315 = (((v310.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v317 = v313.wrapping_sub(v315).checked_div(4u32).unwrap_or(0);
						v320 = v317;
						break 'b42;
					} else {
						v320 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v322 = clt_r(v104, splat(v320 as u32));
					v323 = and_r(v113, v322);
					v324 = any(&v323);
					if v324 {
						v326 = v78.wrapping_add(36u64);
						v327 = (((v326 as u64)) as *const u32).read_unaligned();
						v328 = i3da52405010071fc(cx, fp.wrapping_add(20480), v323, v64, v327);
						v329 = (((v326 as u64)) as *const u32).read_unaligned();
						v330 = i3da52405010071fc(cx, fp.wrapping_add(20480), v323, v64, v329);
						v332 = (((v330.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v334 = add_r(splat(v332 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v328 as u64))) as *mut u8, v334, 1, v323, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v340 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v340.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v346 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v347 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v346);
						v349 = (((v347.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v350 = 320u32.wrapping_add(v349);
						v352 = (((v347.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v354 = v350.wrapping_sub(v352).checked_div(4u32).unwrap_or(0);
						v357 = v354;
						break 'b48;
					} else {
						v357 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v359 = clt_r(v104, splat(v357 as u32));
					v360 = and_r(v113, v359);
					v361 = any(&v360);
					if v361 {
						v363 = v78.wrapping_add(40u64);
						v364 = (((v363 as u64)) as *const u32).read_unaligned();
						v365 = i3da52405010071fc(cx, fp.wrapping_add(20480), v360, v64, v364);
						v366 = (((v363 as u64)) as *const u32).read_unaligned();
						v367 = i3da52405010071fc(cx, fp.wrapping_add(20480), v360, v64, v366);
						v369 = (((v367.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v371 = add_r(splat(v369 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v365 as u64))) as *mut u8, v371, 1, v360, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v377 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v377.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v383 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v384 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v383);
						v386 = (((v384.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v387 = 320u32.wrapping_add(v386);
						v389 = (((v384.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v391 = v387.wrapping_sub(v389).checked_div(4u32).unwrap_or(0);
						v394 = v391;
						break 'b54;
					} else {
						v394 = 0u32;
						break 'b54;
					}
				}
				'b57: {
					v396 = clt_r(v104, splat(v394 as u32));
					v397 = and_r(v113, v396);
					v398 = any(&v397);
					if v398 {
						v400 = v78.wrapping_add(44u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = i3da52405010071fc(cx, fp.wrapping_add(20480), v397, v64, v401);
						v403 = (((v400 as u64)) as *const u32).read_unaligned();
						v404 = i3da52405010071fc(cx, fp.wrapping_add(20480), v397, v64, v403);
						v406 = (((v404.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v408 = add_r(splat(v406 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v402 as u64))) as *mut u8, v408, 1, v397, splat(0u32 as u32));
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b60: {
					v414 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v414.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
						v420 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v421 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v420);
						v423 = (((v421.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v424 = 320u32.wrapping_add(v423);
						v426 = (((v421.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v428 = v424.wrapping_sub(v426).checked_div(4u32).unwrap_or(0);
						v431 = v428;
						break 'b60;
					} else {
						v431 = 0u32;
						break 'b60;
					}
				}
				v433 = clt_r(v104, splat(v431 as u32));
				v434 = and_r(v113, v433);
				v435 = any(&v434);
				if v435 {
					v437 = v78.wrapping_add(48u64);
					v438 = (((v437 as u64)) as *const u32).read_unaligned();
					v439 = i3da52405010071fc(cx, fp.wrapping_add(20480), v434, v64, v438);
					v440 = (((v437 as u64)) as *const u32).read_unaligned();
					v441 = i3da52405010071fc(cx, fp.wrapping_add(20480), v434, v64, v440);
					v443 = (((v441.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v445 = add_r(splat(v443 as u32), mul_r(splat(4u32 as u32), v104));
					stg_u32_o((0u64.wrapping_add((v439 as u64))) as *mut u8, v445, 1, v434, splat(0u32 as u32));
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

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf346ca9adf335c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i6d437af4c703c5d4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i3a6fb1bb2d136f11(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf6d3737e28f6352(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v13: i64;
	let mut v25: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: bool;
	let mut v27: u32;
	let mut v28: i64;
	let mut v30: u32;
	let mut v31: i64;
	'b3: {
		v1 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0u64)) {
			v13 = i5d4f6c3549a7980e(cx, fp.wrapping_add(13824), v1, v8, a1, a2);
			v25 = v13;
			break 'b3;
		} else {
			v15 = (fp as u64).wrapping_add(7936);
			v16 = (fp as u64).wrapping_add(7424);
			v17 = (fp as u64).wrapping_add(7680);
			v18 = (fp as u64).wrapping_add(10496);
			i66947f03a7b6ae80(cx, fp.wrapping_add(13824), v1, a0, a1, v16, v17);
			v20 = (fp as u64).wrapping_add(30208);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 80);
			core::ptr::copy((v18 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
			v23 = ((((v17 as u64)) as *const u8).read_unaligned() != 0);
			if v23 {
				v27 = (((v16 as u64)) as *const u32).read_unaligned();
				v28 = i5806d272adc688ee(cx, fp.wrapping_add(13824), v1, a0, v10, v27, a2);
				v25 = v28;
				break 'b3;
			} else {
				v30 = (((v16 as u64)) as *const u32).read_unaligned();
				v31 = ieef64436e3e6dace(cx, fp.wrapping_add(13824), v1, v15, v30, a2);
				v25 = v31;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf71062004bfb115(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfa46b7559906581(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfc3489fa82b23ed(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v301: u64;
	let mut v303: u64;
	let mut v304: u64;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v344: bool;
	let mut v400: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v412: bool;
	let mut v408: u64;
	let mut v409: u32;
	let mut v410: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v359: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v364: R<1>;
	let mut v415: R<1>;
	let mut v193: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v376: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v447: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v397: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v495: bool;
	let mut v546: u64;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v275: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v558: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v574: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v592: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v543: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v606: R<1>;
	let mut v654: bool;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v661: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v669: R<2>;
	let mut v671: R<2>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v679: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v694: bool;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v803: R<1>;
	let mut v804: u32;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v637: R<1>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v709: R<2>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v719: u32;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v808: bool;
	let mut v723: bool;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v826: R<1>;
	let mut v741: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v839: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v844: R<1>;
	let mut v846: R<1>;
	let mut v849: R<1>;
	let mut v762: R<1>;
	let mut v764: R<1>;
	let mut v767: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: bool;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v777: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v880: u32;
	let mut v798: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i66bf22d8191d49a1(cx, fp.wrapping_add(37888), v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i7e9e92dc239079c4(cx, fp.wrapping_add(37888), v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = iebdfdf19729ce018(cx, fp.wrapping_add(37888), v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = i8e1936a1e5667299(cx, fp.wrapping_add(37888), v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((fp as u64).wrapping_add(43776), 80);
										iab01d58d32b19110(cx, fp.wrapping_add(47104), v141, a0, v123);
										v158 = fla((fp as u64).wrapping_add(55808), 80);
										cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v141, 80);
										v161 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b42: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = iebdfdf19729ce018(cx, fp.wrapping_add(37888), v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b42;
								} else {
									v178 = v151;
									break 'b42;
								}
							}
							v179 = fla((fp as u64).wrapping_add(12544), 376);
							v180 = fla((fp as u64).wrapping_add(24576), 376);
							i0f968c0764d4e5dd(cx, fp.wrapping_add(37888), v130, a0, a1, v44, v78);
							v182 = fla((fp as u64).wrapping_add(73216), 376);
							cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(73216), &v130, 376);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24576), &v130, 376);
							ia4fd35f6ec01cfc8(cx, fp.wrapping_add(37888), v130, splat64(a0 as u64), v179, a1, v44, v147);
							v186 = iff322a4aee70ec69(cx, fp.wrapping_add(37888), v130, v179);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b59: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b74: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b80: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															v224 = i6d129cb02cfe35da(cx, fp.wrapping_add(37888), v213, a0, v123, v189);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 1])), v211);
															v229 = v226;
															break 'b80;
														} else {
															v229 = v211;
															break 'b80;
														}
													}
													v230 = bsl_r(v207, v229, v116);
													v217 = v230;
													break 'b74;
												} else {
													v217 = v116;
													break 'b74;
												}
											}
											'b89: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v232 = i1acef2187e76ff38(cx, fp.wrapping_add(37888), v221, a0, a1, v44, v78, v189);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
													v235 = and_r(v221, v234);
													v236 = orr_r(v219, v235);
													v237 = bic_r(v221, v236);
													v238 = bic_r(v237, v190);
													v239 = any(&v238);
													if v239 {
														'b104: {
															v248 = cne_r(v147, splat(4294967295u32 as u32));
															v249 = v248;
															v250 = and_r(v238, v249);
															v251 = any(&v250);
															if v251 {
																v254 = i413b5709a7e6197b(cx, fp.wrapping_add(37888), v250, a0, v33, v79, v44, v147, v78, v189, v178);
																v256 = bsl_r(v250, ceq_r(v254, R([vdupq_n_u32(0); 1])), v248);
																v259 = v256;
																break 'b104;
															} else {
																v259 = v248;
																break 'b104;
															}
														}
														v260 = v259;
														v261 = and_r(v238, v260);
														v262 = orr_r(v236, v261);
														v263 = bic_r(v238, v262);
														v264 = bic_r(v263, v190);
														v265 = any(&v264);
														if v265 {
															v267 = i084098df8ce81746(cx, fp.wrapping_add(37888), v264, a0, a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
															v268 = bsl_r(v264, v267, v191);
															if a2 {
																v271 = bsl_r(v264, v267, v192);
																v272 = orr_r(v190, v264);
																(v242, v243, v244) = (v272, v268, v271);
																break 'b89;
															} else {
																(v242, v243, v244) = (v190, v268, v192);
																break 'b89;
															}
														} else {
															(v242, v243, v244) = (v190, v191, v192);
															break 'b89;
														}
													} else {
														(v242, v243, v244) = (v190, v191, v192);
														break 'b89;
													}
												} else {
													(v242, v243, v244) = (v190, v191, v192);
													break 'b89;
												}
											}
											v245 = bic_r(v203, v242);
											v246 = any(&v245);
											if v246 {
												v275 = iff322a4aee70ec69(cx, fp.wrapping_add(37888), v245, v179);
												(v188, v189, v190, v191, v192) = (v245, v275, v242, v243, v244);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v242, v243, v244);
												break 'b59;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b59;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b59;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b83: {
										v279 = cne_r(v147, splat(4294967295u32 as u32));
										v280 = and_r(v198, v279);
										v281 = bic_r(v198, v279);
										v282 = any(&v280);
										if v282 {
											v285 = i6b13ad48097a1e92(cx, fp.wrapping_add(37888), v280, a0, a1, v147, a2, a3, a4, v196);
											v288 = v285;
											break 'b83;
										} else {
											v288 = splat(v14 as u32);
											break 'b83;
										}
									}
									v290 = bsl_r(v198, bsl_r(v281, v196, v288), v197);
									v291 = orr_r(v195, v198);
									(v87, v88, v89) = (v291, v290, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v293 = a0.wrapping_add(208u64);
					v294 = i88608ad1ad721209(cx, fp.wrapping_add(37888), v90, v33, v293, v44);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v90, v296);
					v298 = any(&v297);
					if v298 {
						v301 = (fp as u64).wrapping_add(37888);
						core::ptr::copy((v293 as u64) as *const u8, (v301 as u64) as *mut u8, 56);
						v303 = (fp as u64).wrapping_add(37896);
						v304 = (((v303 as u64)) as *const u64).read_unaligned();
						v306 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294));
						v309 = ldg_u32_o((0u64.wrapping_add((v304 as u64))) as *const u8, ix_on(v297, v306), 1);
						v310 = if04048f01abe6001(cx, fp.wrapping_add(37888), v297, v293, v294);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v88);
						v315 = orr_r(v87, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = (fp as u64).wrapping_add(43520);
							core::ptr::copy((v293 as u64) as *const u8, (v326 as u64) as *mut u8, 56);
							v328 = (((v326 as u64)) as *const u64).read_unaligned();
							v329 = (fp as u64).wrapping_add(43552);
							v330 = (((v329 as u64)) as *const u32).read_unaligned();
							v331 = add_r(splat(v330 as u32), v294);
							v335 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v328 as u64))) as *const u32, v331.0[r], v316.0[r])));
							v336 = i26aa269383ae28bc(cx, fp.wrapping_add(46080), v316, a0, v335);
							(v339, v340, v341, v342, v343) = (v316, v309, v315, v89, v314);
							'l26: loop {
								'b40: {
									v344 = any(&v339);
									if v344 {
										v354 = clt_r(v340, v310);
										v355 = and_r(v339, v354);
										v356 = any(&v355);
										if v356 {
											'b48: {
												v359 = i103b8b3bce299b15(cx, fp.wrapping_add(37888), v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = i5e80ac54a7ac311b(cx, fp.wrapping_add(37888), v355, splat64(a0 as u64), a1, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 1]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 1])))), v372);
													v383 = i084098df8ce81746(cx, fp.wrapping_add(37888), v372, a0, a1, v340, v382, a3, a4, v342);
													v384 = bsl_r(v372, v383, v342);
													if a2 {
														v393 = bsl_r(v372, v383, v343);
														v394 = orr_r(v341, v372);
														(v387, v388, v389) = (v394, v384, v393);
														break 'b62;
													} else {
														(v387, v388, v389) = (v341, v384, v343);
														break 'b62;
													}
												} else {
													(v387, v388, v389) = (v341, v342, v343);
													break 'b62;
												}
											}
											v390 = bic_r(v355, v387);
											v391 = any(&v390);
											if v391 {
												v397 = add_r(v340, splat(1u32 as u32));
												(v339, v340, v341, v342, v343) = (v390, v397, v387, v388, v389);
												continue 'l26;
											} else {
												(v346, v347, v348) = (v387, v388, v389);
												break 'b40;
											}
										} else {
											(v346, v347, v348) = (v341, v342, v343);
											break 'b40;
										}
									} else {
										(v346, v347, v348) = (v341, v342, v343);
										break 'b40;
									}
								}
								v349 = bic_r(v316, v346);
								v350 = bsl_r(v349, v347, v348);
								v351 = orr_r(v346, v349);
								(v320, v321, v322) = (v351, v350, v347);
								break 'b23;
							}
						} else {
							(v320, v321, v322) = (v315, v314, v89);
							break 'b23;
						}
					} else {
						(v320, v321, v322) = (v87, v88, v89);
						break 'b23;
					}
				}
				v323 = bic_r(v90, v320);
				v324 = any(&v323);
				if v324 {
					'b41: {
						v400 = (fp as u64).wrapping_add(37888);
						core::ptr::copy((v293 as u64) as *const u8, (v400 as u64) as *mut u8, 56);
						v402 = (fp as u64).wrapping_add(37928);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = (v403 <= 1u32);
						if v404 {
							v412 = v404;
							break 'b41;
						} else {
							v408 = (fp as u64).wrapping_add(37932);
							v409 = (((v408 as u64)) as *const u32).read_unaligned();
							v410 = (v409 == 2u32);
							v412 = v410;
							break 'b41;
						}
					}
					if ((!v412)) {
						v415 = bsl_r(v323, splat(0u32 as u32), v321);
						v63 = v415;
						break 'b5;
					} else {
						if v324 {
							'b63: {
								v418 = mul_r(splat(8u32 as u32), v44);
								v421 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v418, splat(2u32 as u32))));
								v424 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v323, v421), 1);
								v427 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v418, splat(3u32 as u32))));
								v430 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v323, v427), 1);
								v431 = ceq_r(v424, splat(4294967295u32 as u32));
								v432 = v431;
								v433 = bic_r(v323, v432);
								v434 = any(&v433);
								if v434 {
									v437 = fla((fp as u64).wrapping_add(43776), 80);
									iab01d58d32b19110(cx, fp.wrapping_add(47104), v433, a0, v424);
									v439 = fla((fp as u64).wrapping_add(55808), 80);
									cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v433, 80);
									v442 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v443 = bsl_r(v433, v442, splat(0u32 as u32));
									v446 = v443;
									break 'b63;
								} else {
									v446 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v447 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v323, v51), 1);
								v451 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v447.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v452 = bic_r(v323, v451);
								v454 = bsl_r(v452, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v455 = i45123dba338caf48(cx, fp.wrapping_add(37888), v323, a0);
								v456 = v454;
								v457 = i0d2dd79888db04de(cx, fp.wrapping_add(37888), v323, v293, v456, v455);
								v458 = sub_r(R([vdupq_n_u32(0); 1]), v456);
								v459 = i0d2dd79888db04de(cx, fp.wrapping_add(37888), v323, v293, v458, v455);
								v461 = ceq_r(v430, splat(4294967295u32 as u32));
								v462 = and_r(v323, v461);
								v463 = any(&v462);
								if v463 {
									v467 = orr_r(v431, ceq_r(v459, R([vdupq_n_u32(0); 1])));
									v468 = and_r(v462, v467);
									v469 = bsl_r(v468, splat(0u32 as u32), v321);
									v470 = orr_r(v320, v468);
									v471 = bic_r(v462, v470);
									v472 = any(&v471);
									if v472 {
										v481 = fla((fp as u64).wrapping_add(12800), 376);
										v482 = fla((fp as u64).wrapping_add(24832), 376);
										i94f50d20b0a459f9(cx, fp.wrapping_add(37888), v471, a0, v424);
										v484 = fla((fp as u64).wrapping_add(55808), 376);
										cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(55808), &v471, 376);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24832), &v471, 376);
										v487 = iff322a4aee70ec69(cx, fp.wrapping_add(37888), v471, v481);
										(v490, v491, v492, v493, v494) = (v471, v487, v470, v322, v469);
										'l84: loop {
											'b100: {
												v495 = any(&v490);
												if v495 {
													v505 = cne_r(v491, splat(4294967295u32 as u32));
													v506 = and_r(v490, v505);
													v507 = any(&v506);
													if v507 {
														'b110: {
															v510 = i1acef2187e76ff38(cx, fp.wrapping_add(37888), v506, a0, a1, v44, v424, v491);
															v511 = ceq_r(v510, R([vdupq_n_u32(0); 1]));
															v512 = v511;
															v513 = bic_r(v506, v512);
															v514 = any(&v513);
															if v514 {
																v517 = i55a67899c33fb8c8(cx, fp.wrapping_add(37888), v513, a0, a1, v44, v491, (-1i64 as i32));
																v519 = bsl_r(v513, ceq_r(v517, R([vdupq_n_u32(0); 1])), v511);
																v522 = v519;
																break 'b110;
															} else {
																v522 = v511;
																break 'b110;
															}
														}
														'b122: {
															v523 = v522;
															v524 = and_r(v506, v523);
															v525 = bic_r(v506, v524);
															v526 = bic_r(v525, v492);
															v527 = any(&v526);
															if v527 {
																v529 = i084098df8ce81746(cx, fp.wrapping_add(37888), v526, a0, a1, v491, v458, a3, a4, v493);
																v530 = bsl_r(v526, v529, v493);
																if a2 {
																	v539 = bsl_r(v526, v529, v494);
																	v540 = orr_r(v492, v526);
																	(v533, v534, v535) = (v540, v530, v539);
																	break 'b122;
																} else {
																	(v533, v534, v535) = (v492, v530, v494);
																	break 'b122;
																}
															} else {
																(v533, v534, v535) = (v492, v493, v494);
																break 'b122;
															}
														}
														v536 = bic_r(v506, v533);
														v537 = any(&v536);
														if v537 {
															v543 = iff322a4aee70ec69(cx, fp.wrapping_add(37888), v536, v481);
															(v490, v491, v492, v493, v494) = (v536, v543, v533, v534, v535);
															continue 'l84;
														} else {
															(v497, v498, v499) = (v533, v534, v535);
															break 'b100;
														}
													} else {
														(v497, v498, v499) = (v492, v493, v494);
														break 'b100;
													}
												} else {
													(v497, v498, v499) = (v492, v493, v494);
													break 'b100;
												}
											}
											v500 = bic_r(v471, v497);
											v501 = bsl_r(v500, v498, v499);
											v502 = orr_r(v497, v500);
											(v475, v476, v477) = (v502, v498, v501);
											break 'b79;
										}
									} else {
										(v475, v476, v477) = (v470, v322, v469);
										break 'b79;
									}
								} else {
									(v475, v476, v477) = (v320, v322, v321);
									break 'b79;
								}
							}
							v478 = bic_r(v323, v475);
							v479 = any(&v478);
							if v479 {
								'b103: {
									v546 = i103b8b3bce299b15(cx, fp.wrapping_add(37888), v478, a0);
									v547 = v457;
									v548 = and_r(v478, v547);
									v549 = bic_r(v478, v547);
									v550 = any(&v548);
									if v550 {
										v553 = bic_r(v548, v461);
										v554 = any(&v553);
										if v554 {
											v560 = fla((fp as u64).wrapping_add(43776), 80);
											iab01d58d32b19110(cx, fp.wrapping_add(47104), v553, a0, v430);
											v562 = fla((fp as u64).wrapping_add(55808), 80);
											cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v553, 80);
											v565 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v566 = bsl_r(v553, v565, splat(0u32 as u32));
											v557 = v566;
											break 'b103;
										} else {
											v557 = splat(0u32 as u32);
											break 'b103;
										}
									} else {
										v557 = splat(v14 as u32);
										break 'b103;
									}
								}
								v558 = bsl_r(v549, v446, v557);
								(v569, v570, v571, v572, v573) = (v478, v446, v475, v476, v477);
								'l107: loop {
									'b119: {
										v574 = any(&v569);
										if v574 {
											v583 = clt_r(v570, v558);
											v584 = and_r(v569, v583);
											v585 = any(&v584);
											if v585 {
												'b129: {
													if ((v546 != 0u64)) {
														{ let b = bits(&v584); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v595 = i6d129cb02cfe35da(cx, fp.wrapping_add(37888), v584, a0, v430, v570);
													v596 = ceq_r(v595, R([vdupq_n_u32(0); 1]));
													v597 = v596;
													v598 = bic_r(v584, v597);
													v599 = any(&v598);
													if v599 {
														v601 = i1acef2187e76ff38(cx, fp.wrapping_add(37888), v598, a0, a1, v44, v430, v570);
														v603 = bsl_r(v598, ceq_r(v601, R([vdupq_n_u32(0); 1])), v596);
														v606 = v603;
														break 'b135;
													} else {
														v606 = v596;
														break 'b135;
													}
												}
												'b143: {
													v607 = v606;
													v608 = bic_r(v584, v607);
													v609 = any(&v608);
													if v609 {
														v611 = i55a67899c33fb8c8(cx, fp.wrapping_add(37888), v608, a0, a1, v44, v570, (1i64 as i32));
														v613 = bsl_r(v608, ceq_r(v611, R([vdupq_n_u32(0); 1])), v606);
														v616 = v613;
														break 'b143;
													} else {
														v616 = v606;
														break 'b143;
													}
												}
												'b152: {
													v617 = v616;
													v618 = and_r(v584, v617);
													v619 = bic_r(v584, v618);
													v620 = bic_r(v619, v571);
													v621 = any(&v620);
													if v621 {
														v623 = i084098df8ce81746(cx, fp.wrapping_add(37888), v620, a0, a1, v570, v456, a3, a4, v572);
														v624 = bsl_r(v620, v623, v572);
														if a2 {
															v633 = bsl_r(v620, v623, v573);
															v634 = orr_r(v571, v620);
															(v627, v628, v629) = (v634, v624, v633);
															break 'b152;
														} else {
															(v627, v628, v629) = (v571, v624, v573);
															break 'b152;
														}
													} else {
														(v627, v628, v629) = (v571, v572, v573);
														break 'b152;
													}
												}
												v630 = bic_r(v584, v627);
												v631 = any(&v630);
												if v631 {
													v637 = add_r(v570, splat(1u32 as u32));
													(v569, v570, v571, v572, v573) = (v630, v637, v627, v628, v629);
													continue 'l107;
												} else {
													(v576, v577, v578) = (v627, v628, v629);
													break 'b119;
												}
											} else {
												(v576, v577, v578) = (v571, v572, v573);
												break 'b119;
											}
										} else {
											(v576, v577, v578) = (v571, v572, v573);
											break 'b119;
										}
									}
									v579 = bic_r(v478, v576);
									v580 = any(&v579);
									if v580 {
										v642 = orr_r(v431, ceq_r(v459, R([vdupq_n_u32(0); 1])));
										v643 = and_r(v579, v642);
										v644 = bsl_r(v643, v577, v578);
										v645 = orr_r(v576, v643);
										v646 = bic_r(v579, v645);
										v647 = any(&v646);
										if v647 {
											(v652, v653) = (v646, v430);
											'l134: loop {
												'b142: {
													v654 = any(&v652);
													if v654 {
														v661 = cne_r(v653, splat(4294967295u32 as u32));
														v664 = and_r(v661, cne_r(v653, v424));
														v665 = and_r(v652, v664);
														v666 = any(&v665);
														if v666 {
															v669 = fla((fp as u64).wrapping_add(13312), 80);
															iab01d58d32b19110(cx, fp.wrapping_add(37888), v665, a0, v653);
															v671 = fla((fp as u64).wrapping_add(46592), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46592), &v665, 80);
															v674 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v675 = bsl_r(v665, v674, v653);
															v676 = bic_r(v665, v645);
															(v652, v653) = (v676, v675);
															continue 'l134;
														} else {
															break 'b142;
														}
													} else {
														break 'b142;
													}
												}
												'b149: {
													v657 = ceq_r(v653, v424);
													v658 = and_r(v646, v657);
													v659 = any(&v658);
													if v659 {
														v679 = bsl_r(v658, v430, v653);
														(v688, v689, v690, v691, v692, v693) = (v658, v679, splat(v14 as u32), v645, v577, v644);
														'l148: loop {
															'b161: {
																v694 = any(&v688);
																if v694 {
																	v701 = cne_r(v689, v424);
																	v702 = and_r(v688, v701);
																	v703 = any(&v702);
																	if v703 {
																		v706 = fla((fp as u64).wrapping_add(13312), 80);
																		v707 = fla((fp as u64).wrapping_add(15872), 80);
																		iab01d58d32b19110(cx, fp.wrapping_add(37888), v702, a0, v689);
																		v709 = fla((fp as u64).wrapping_add(46592), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46592), &v702, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v702, 80);
																		v713 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v714 = bsl_r(v702, v713, v690);
																		v715 = i139457cbe751d7ee(cx, fp.wrapping_add(37888), v702, v706);
																		(v718, v719, v720, v721, v722) = (v702, 0u32, v691, v692, v693);
																		'l163: loop {
																			'b173: {
																				v723 = any(&v718);
																				if v723 {
																					v732 = clt_r(splat(v719 as u32), v715);
																					v733 = and_r(v718, v732);
																					v734 = any(&v733);
																					if v734 {
																						'b179: {
																							if ((v546 != 0u64)) {
																								{ let b = bits(&v733); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v744 = ia3bce41a6a846d98(cx, fp.wrapping_add(37888), v733, splat64(a0 as u64), v706, splat(v719 as u32));
																							v745 = ceq_r(v744, splat(4294967295u32 as u32));
																							v747 = orr_r(v745, cge_r(v744, v446));
																							v748 = v747;
																							v749 = bic_r(v733, v748);
																							v750 = any(&v749);
																							if v750 {
																								v752 = i6d129cb02cfe35da(cx, fp.wrapping_add(37888), v749, a0, v714, v744);
																								v754 = bsl_r(v749, ceq_r(v752, R([vdupq_n_u32(0); 1])), v747);
																								v757 = v754;
																								break 'b185;
																							} else {
																								v757 = v747;
																								break 'b185;
																							}
																						}
																						'b191: {
																							v758 = v757;
																							v759 = bic_r(v733, v758);
																							v760 = any(&v759);
																							if v760 {
																								v762 = i1acef2187e76ff38(cx, fp.wrapping_add(37888), v759, a0, a1, v44, v424, v744);
																								v764 = bsl_r(v759, ceq_r(v762, R([vdupq_n_u32(0); 1])), v757);
																								v767 = v764;
																								break 'b191;
																							} else {
																								v767 = v757;
																								break 'b191;
																							}
																						}
																						'b197: {
																							v768 = v767;
																							v769 = bic_r(v733, v768);
																							v770 = any(&v769);
																							if v770 {
																								v772 = i55a67899c33fb8c8(cx, fp.wrapping_add(37888), v769, a0, a1, v44, v744, (-1i64 as i32));
																								v774 = bsl_r(v769, ceq_r(v772, R([vdupq_n_u32(0); 1])), v767);
																								v777 = v774;
																								break 'b197;
																							} else {
																								v777 = v767;
																								break 'b197;
																							}
																						}
																						'b207: {
																							v778 = v777;
																							v779 = and_r(v733, v778);
																							v780 = bic_r(v733, v779);
																							v781 = bic_r(v780, v720);
																							v782 = any(&v781);
																							if v782 {
																								v784 = i084098df8ce81746(cx, fp.wrapping_add(37888), v781, a0, a1, v744, v458, a3, a4, v721);
																								v785 = bsl_r(v781, v784, v721);
																								if a2 {
																									v794 = bsl_r(v781, v784, v722);
																									v795 = orr_r(v720, v781);
																									(v788, v789, v790) = (v795, v785, v794);
																									break 'b207;
																								} else {
																									(v788, v789, v790) = (v720, v785, v722);
																									break 'b207;
																								}
																							} else {
																								(v788, v789, v790) = (v720, v721, v722);
																								break 'b207;
																							}
																						}
																						v791 = bic_r(v733, v788);
																						v792 = any(&v791);
																						if v792 {
																							v798 = v719.wrapping_add(1u32);
																							(v718, v719, v720, v721, v722) = (v791, v798, v788, v789, v790);
																							continue 'l163;
																						} else {
																							(v725, v726, v727) = (v788, v789, v790);
																							break 'b173;
																						}
																					} else {
																						(v725, v726, v727) = (v720, v721, v722);
																						break 'b173;
																					}
																				} else {
																					(v725, v726, v727) = (v720, v721, v722);
																					break 'b173;
																				}
																			}
																			v728 = bic_r(v702, v725);
																			v729 = bsl_r(v728, v714, v689);
																			(v688, v689, v690, v691, v692, v693) = (v728, v729, v714, v725, v726, v727);
																			continue 'l148;
																		}
																	} else {
																		break 'b161;
																	}
																} else {
																	break 'b161;
																}
															}
															v696 = bic_r(v658, v691);
															v697 = bsl_r(v696, v692, v693);
															v698 = orr_r(v691, v696);
															(v682, v683, v684) = (v698, v692, v697);
															break 'b149;
														}
													} else {
														(v682, v683, v684) = (v645, v577, v644);
														break 'b149;
													}
												}
												v685 = bic_r(v646, v682);
												v686 = any(&v685);
												if v686 {
													(v803, v804, v805, v806, v807) = (v685, 0u32, v682, v683, v684);
													'l162: loop {
														'b170: {
															v808 = any(&v803);
															if v808 {
																v817 = clt_r(splat(v804 as u32), v446);
																v818 = and_r(v803, v817);
																v819 = any(&v818);
																if v819 {
																	'b178: {
																		if ((v546 != 0u64)) {
																			{ let b = bits(&v818); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v829 = i6920252bb6f2025b(cx, fp.wrapping_add(37888), v818, a0, v424, v804);
																		v830 = ceq_r(v829, R([vdupq_n_u32(0); 1]));
																		v831 = v830;
																		v832 = bic_r(v818, v831);
																		v833 = any(&v832);
																		if v833 {
																			v835 = i6920252bb6f2025b(cx, fp.wrapping_add(37888), v832, a0, v430, v804);
																			v836 = bsl_r(v832, v835, v830);
																			v839 = v836;
																			break 'b184;
																		} else {
																			v839 = v830;
																			break 'b184;
																		}
																	}
																	'b190: {
																		v840 = v839;
																		v841 = bic_r(v818, v840);
																		v842 = any(&v841);
																		if v842 {
																			v844 = ibb57a644423416ba(cx, fp.wrapping_add(37888), v841, a0, a1, v44, v424, v804);
																			v846 = bsl_r(v841, ceq_r(v844, R([vdupq_n_u32(0); 1])), v839);
																			v849 = v846;
																			break 'b190;
																		} else {
																			v849 = v839;
																			break 'b190;
																		}
																	}
																	'b196: {
																		v850 = v849;
																		v851 = bic_r(v818, v850);
																		v852 = any(&v851);
																		if v852 {
																			v854 = ib65b89df7cb58e22(cx, fp.wrapping_add(37888), v851, a0, a1, v44, v804, (-1i64 as i32));
																			v856 = bsl_r(v851, ceq_r(v854, R([vdupq_n_u32(0); 1])), v849);
																			v859 = v856;
																			break 'b196;
																		} else {
																			v859 = v849;
																			break 'b196;
																		}
																	}
																	'b204: {
																		v860 = v859;
																		v861 = and_r(v818, v860);
																		v862 = bic_r(v818, v861);
																		v863 = bic_r(v862, v805);
																		v864 = any(&v863);
																		if v864 {
																			v866 = i084098df8ce81746(cx, fp.wrapping_add(37888), v863, a0, a1, splat(v804 as u32), v458, a3, a4, v806);
																			v867 = bsl_r(v863, v866, v806);
																			if a2 {
																				v876 = bsl_r(v863, v866, v807);
																				v877 = orr_r(v805, v863);
																				(v870, v871, v872) = (v877, v867, v876);
																				break 'b204;
																			} else {
																				(v870, v871, v872) = (v805, v867, v807);
																				break 'b204;
																			}
																		} else {
																			(v870, v871, v872) = (v805, v806, v807);
																			break 'b204;
																		}
																	}
																	v873 = bic_r(v818, v870);
																	v874 = any(&v873);
																	if v874 {
																		v880 = v804.wrapping_add(1u32);
																		(v803, v804, v805, v806, v807) = (v873, v880, v870, v871, v872);
																		continue 'l162;
																	} else {
																		(v810, v811, v812) = (v870, v871, v872);
																		break 'b170;
																	}
																} else {
																	(v810, v811, v812) = (v805, v806, v807);
																	break 'b170;
																}
															} else {
																(v810, v811, v812) = (v805, v806, v807);
																break 'b170;
															}
														}
														v813 = bic_r(v685, v810);
														v814 = bsl_r(v813, v811, v812);
														v63 = v814;
														break 'b5;
													}
												} else {
													v63 = v684;
													break 'b5;
												}
											}
										} else {
											v63 = v644;
											break 'b5;
										}
									} else {
										v63 = v578;
										break 'b5;
									}
								}
							} else {
								v63 = v477;
								break 'b5;
							}
						} else {
							v63 = v321;
							break 'b5;
						}
					}
				} else {
					v63 = v321;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `atom_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfdf4b2cedc58305(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v53: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v82: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = false;
		v17 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
		v18 = add_r(v17, splat(88u32 as u32));
		v21 = and_r(v18, splat(((!0u32)) as u32));
		v22 = lda_u64(a0, v2);
		v25 = lda_u32_o(add64(v22, cat_w(v18, R([vdupq_n_u32(0); 1]))), v2);
		v28 = add_r(v21, mul_r(v25, splat((1i64 as i32) as u32)));
		v30 = ceq_r(a1, splat(0u32 as u32));
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			v35 = i3b64381752ec3ccf(cx, fp.wrapping_add(4096), v31, a0, sub_r(a1, splat(1u32 as u32)));
			v36 = bsl_r(v31, v35, splat(0u32 as u32));
			v39 = v36;
			break 'b3;
		} else {
			v39 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v40 = i3b64381752ec3ccf(cx, fp.wrapping_add(4096), v2, a0, a1);
	v41 = fla((fp as u64).wrapping_add(2304), 4);
	v43 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v2);
	{ let v: R<1> = v43; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(2304)) as *mut u32).add(8 * r), v.0[r], v2.0[r]); } }
	(v46, v47, v48, v49, v50) = (v2, splat(v11 as u32), v39, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla((fp as u64).wrapping_add(2560), 4);
				v61 = i4a03044b5632736c(cx, fp.wrapping_add(4096), v46, a2, v41, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, 0u32, v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(splat(v74 as u32), v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v40);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = lda_u64(a0, v92);
									v97 = lda_u8(add64(v93, cat_w(add_r(v28, v75), R([vdupq_n_u32(0); 1]))), v92);
									v98 = v97;
									v99 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2560)) as *const u32).add(8 * r))));
									v100 = 8u32.wrapping_mul(v74);
									v105 = orr_r(v90, cne_r(v98, and_r(R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-(((v100 as u32) % 32) as i32))))), splat(255u32 as u32))));
									v106 = and_r(v86, v105);
									v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v76);
									v108 = orr_r(v77, v106);
									v109 = bic_r(v86, v108);
									v110 = any(&v109);
									if v110 {
										v113 = v74.wrapping_add(1u32);
										v115 = bsl_r(v109, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v109, v113, v115, v107, v108);
										continue 'l10;
									} else {
										(v80, v81) = (v108, v107);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v40)), v49);
	}
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idffa80656e078b1e(cx: Cx) {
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
	idef9b2f009607094(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_pv_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie01549d7e7647f67(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u64, a5: u64) {
	let mut v0: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v8: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	'b3: {
		v0 = k;
		v46 = fla((fp as u64).wrapping_add(0), 4);
		v47 = (fp as u64).wrapping_add(0);
		v48 = a4.wrapping_sub(v47);
		v49 = add64(v46, splat64(v48 as u64));
		v50 = fla((fp as u64).wrapping_add(0), 4);
		v51 = (fp as u64).wrapping_add(0);
		v52 = a5.wrapping_sub(v51);
		v53 = add64(v50, splat64(v52 as u64));
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = ceq_r(a3, splat(4294967294u32 as u32));
		v17 = and_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32_o(add64(a2, splat64(32u64 as u64)), v17);
			v25 = lda_u32_o(add64(a1, cat_w(add_r(v21, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v17);
			{ let v: R<2> = sx64(v25); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v17, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v17, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v: R<2> = splat64((((-2i64 as i32) as i64)) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v17, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v17, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v33 = v17;
			break 'b3;
		} else {
			v33 = v8;
			break 'b3;
		}
	}
	v34 = bic_r(v0, v33);
	v35 = any(&v34);
	if v35 {
		v37 = add64(a0, splat64(180u64 as u64));
		v38 = lda_u32(v37, v34);
		v39 = i59dd7146e4432b86(cx, fp.wrapping_add(17920), v34, a0, v38, a3, splat(2u32 as u32));
		{ let v: R<2> = v39; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v34, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v34, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v41 = lda_u32(v37, v34);
		v42 = i59dd7146e4432b86(cx, fp.wrapping_add(17920), v34, a0, v41, a3, splat(3u32 as u32));
		{ let v: R<2> = v42; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v34, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v34, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		return ;
	} else {
		return ;
	}
}

/// `po_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie04f38588938b289(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v17: bool;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: i64;
	let mut v47: R<1>;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v59: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v123: u64;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v99: u32;
	let mut v134: R<1>;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v146: bool;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v177: u32;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: u32;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v20 = (l64(a0)[first(&v4) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = (l64(a1)[first(&v4) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v4, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v32 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
				v34 = cne_r(v32, splat(0u32 as u32));
				v35 = and_r(v4, v34);
				v36 = any(&v35);
				if v36 {
					v42 = add64(a1, splat64(24u64 as u64));
					v43 = lda_u64(v42, v35);
					v44 = add64(a1, splat64(32u64 as u64));
					v45 = lda_u64(v44, v35);
					v46 = ((-1i64 as i32) as i64);
					v47 = ibb29efc24b38a07f(cx, fp.wrapping_add(13312), v35, a0, v43, v45, splat64(v46 as u64), splat64(v46 as u64));
					(v55, v56, v57, v58) = (v35, 0u32, splat(if v17 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v59 = any(&v55);
						if v59 {
							v62 = clt_r(splat(v56 as u32), v47);
							v63 = and_r(v55, v62);
							v64 = any(&v63);
							if v64 {
								'b19: {
									v67 = lda_u64(v42, v63);
									v68 = lda_u64(v44, v63);
									v70 = i15eac6862e6a638f(cx, fp.wrapping_add(13312), v63, a0, v67, v68, splat64(v46 as u64), splat64(v46 as u64), splat64(((v56 as i64)) as u64));
									v71 = cne_r(v70, splat(4294967295u32 as u32));
									v72 = v71;
									v73 = and_r(v63, v72);
									v74 = any(&v73);
									if v74 {
										v77 = lda_u64(v42, v73);
										v78 = cat_w(v70, R([vdupq_n_u32(0); 1]));
										v79 = fla((fp as u64).wrapping_add(12288), 8);
										v80 = i2807b4c3b8e3c5df(cx, fp.wrapping_add(13312), v73, a0, v77, v78, v79);
										v82 = bsl_r(v73, ceq_r(v80, splat(1u32 as u32)), v71);
										v85 = v82;
										break 'b19;
									} else {
										v85 = v71;
										break 'b19;
									}
								}
								v86 = v85;
								v87 = and_r(v63, v86);
								v88 = fla((fp as u64).wrapping_add(12288), 8);
								v89 = ld64n((fp as u64).wrapping_add(12288) as u64);
								v92 = and_r(v85, eq64(v89, a2));
								v93 = and_r(v63, v92);
								v94 = bsl_r(v93, splat(if true { u32::MAX } else { 0 }), v57);
								v95 = orr_r(v58, v93);
								v96 = bic_r(v63, v95);
								v97 = any(&v96);
								if v97 {
									v99 = v56.wrapping_add(1u32);
									(v55, v56, v57, v58) = (v96, v99, v94, v95);
									continue 'l6;
								} else {
									(v50, v51) = (v95, v94);
									break 'b7;
								}
							} else {
								(v50, v51) = (v58, v57);
								break 'b7;
							}
						} else {
							(v50, v51) = (v58, v57);
							break 'b7;
						}
					}
				} else {
					(v50, v51) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v52 = bic_r(v4, v50);
			v53 = any(&v52);
			if v53 {
				(v104, v105, v106, v107) = (v52, 0u32, v50, v51);
				'l14: loop {
					'b22: {
						v108 = any(&v104);
						if v108 {
							v116 = lda_u32(add64(a1, splat64(52u64 as u64)), v104);
							v118 = clt_r(splat(v105 as u32), v116);
							v119 = and_r(v104, v118);
							v120 = any(&v119);
							if v120 {
								'b28: {
									v123 = (v105 as u64);
									v127 = eq64(and_r(shr64(a3, (v123 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v128 = and_r(v119, v127);
									v129 = bic_r(v119, v128);
									v130 = bic_r(v129, v106);
									v131 = any(&v130);
									if v131 {
										v134 = i38678610cf2e20f6(cx, fp.wrapping_add(13312), v130, a0, a1, splat(v105 as u32));
										(v142, v143, v144, v145) = (v130, 0u32, v107, v106);
										'l27: loop {
											v146 = any(&v142);
											if v146 {
												v149 = clt_r(splat(v143 as u32), v134);
												v150 = and_r(v142, v149);
												v151 = any(&v150);
												if v151 {
													v154 = fla((fp as u64).wrapping_add(12288), 8);
													v155 = lda_u64(a1, v150);
													v156 = add64(a1, splat64(72u64 as u64));
													v157 = lda_u64(a1, v150);
													v158 = i6d009875a6acd83a(cx, fp.wrapping_add(25600), v150, a0, v157, v156, splat(v105 as u32));
													v159 = i75d22dd9d4b06260(cx, fp.wrapping_add(25600), v150, a0, v155, v156, v158, splat(v143 as u32), v154);
													v160 = ceq_r(v159, splat(1u32 as u32));
													v161 = v160;
													v162 = and_r(v150, v161);
													v163 = ld64n((fp as u64).wrapping_add(12288) as u64);
													v166 = and_r(v160, eq64(v163, a2));
													v167 = and_r(v150, v166);
													v168 = bsl_r(v167, splat(if true { u32::MAX } else { 0 }), v144);
													v169 = orr_r(v145, v167);
													v170 = bic_r(v150, v169);
													v171 = any(&v170);
													if v171 {
														v174 = v143.wrapping_add(1u32);
														(v142, v143, v144, v145) = (v170, v174, v168, v169);
														continue 'l27;
													} else {
														(v137, v138) = (v169, v168);
														break 'b28;
													}
												} else {
													(v137, v138) = (v145, v144);
													break 'b28;
												}
											} else {
												(v137, v138) = (v145, v144);
												break 'b28;
											}
										}
									} else {
										(v137, v138) = (v106, v107);
										break 'b28;
									}
								}
								v139 = bic_r(v119, v137);
								v140 = any(&v139);
								if v140 {
									v177 = v105.wrapping_add(1u32);
									(v104, v105, v106, v107) = (v139, v177, v137, v138);
									continue 'l14;
								} else {
									(v110, v111) = (v137, v138);
									break 'b22;
								}
							} else {
								(v110, v111) = (v106, v107);
								break 'b22;
							}
						} else {
							(v110, v111) = (v106, v107);
							break 'b22;
						}
					}
					v112 = bic_r(v52, v110);
					v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v111);
					v40 = v113;
					break 'b5;
				}
			} else {
				v40 = v51;
				break 'b5;
			}
		} else {
			v38 = i42b20a9a2e30cedf(cx, fp.wrapping_add(0), v4, v20, v24, a2, a3);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

