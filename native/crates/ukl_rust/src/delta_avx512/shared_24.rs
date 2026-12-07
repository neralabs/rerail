//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i466d92f786c8895d(cx: Cx) {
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
	i0477c7dc339ca996(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i467d30f9014f38d9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u32) -> bool {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: i32;
	let mut v12: i32;
	let mut v17: i32;
	let mut v14: bool;
	let mut v15: i32;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = ice167520b1c1bc0e(cx, fp.wrapping_add(6144), v0, a0, a1, a3);
			v12 = (((v10 < (0i64 as i32))) as i32);
			v17 = v12;
			break 'b3;
		} else {
			v14 = ieac51729e795f9c6(cx, fp.wrapping_add(6144), v0, a0, a2, a3);
			v15 = (v14 as i32);
			v17 = v15;
			break 'b3;
		}
	}
	return ((v17 != 0));
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46855362e4159c32(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> bool {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v16: bool;
	let mut v22: bool;
	let mut v27: i64;
	let mut v25: i64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v38: u32;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	'b3: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v15 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v16 = ice05e868449b0571(cx, fp.wrapping_add(15360), v3, a3, a4);
		if ((!v16)) {
			v22 = false;
			break 'b3;
		} else {
			'b6: {
				if ((v15 == 4294967295u32)) {
					v27 = (0i64 as i64);
					break 'b6;
				} else {
					v25 = ib9834cd95bba65e3(cx, fp.wrapping_add(18944), v3, a3, a4, v15);
					v27 = v25;
					break 'b6;
				}
			}
			'b10: {
				if ((a1 != a2)) {
					(v30, v31, v32) = (a1, v9, v13);
					'l9: loop {
						'b13: {
							v33 = (fp as u64).wrapping_add(9472);
							v34 = (fp as u64).wrapping_add(24064);
							ib53f3e6dc353d263(cx, fp.wrapping_add(15360), v3, a0, v30, v33.wrapping_sub(v34));
							v38 = (((v33.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
							v39 = i467d30f9014f38d9(cx, fp.wrapping_add(15360), v3, v33, a3, v27, a4);
							if v39 {
								v48 = orr_r(v31, v3);
								(v51, v52, v53) = (v48, v30, false);
								break 'b13;
							} else {
								(v51, v52, v53) = (v31, v38, v32);
								break 'b13;
							}
						}
						v54 = bic_r(v3, v51);
						v55 = any(&v54);
						if v55 {
							if ((v52 != a2)) {
								(v30, v31, v32) = (v52, v51, v53);
								continue 'l9;
							} else {
								(v41, v42) = (v51, v53);
								break 'b10;
							}
						} else {
							(v41, v42) = (v51, v53);
							break 'b10;
						}
					}
				} else {
					(v41, v42) = (v9, v13);
					break 'b10;
				}
			}
			v43 = bic_r(v3, v41);
			v44 = if any(&v43) { true } else { v42 };
			v22 = v44;
			break 'b3;
		}
	}
	return v22;
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46b1a7f7435bad81(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v63: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v72: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(47616);
		i4d5034dab9246b1a(cx, fp.wrapping_add(27648), v2, a0, a1, a2, false, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(21248);
		v28 = (fp as u64).wrapping_add(30720);
		i46e847efe76c9464(cx, fp.wrapping_add(27648), v2, v26, v23, v27.wrapping_sub(v28));
		v31 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v2, a0, v31);
		v33 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = (fp as u64).wrapping_add(25600);
				v46 = (fp as u64).wrapping_add(37376);
				i0987c3be7400940d(cx, fp.wrapping_add(27648), v2, v16, v45.wrapping_sub(v46));
				v49 = (((v45 as u64)) as *const u32).read_unaligned();
				v50 = (fp as u64).wrapping_add(26368);
				i0987c3be7400940d(cx, fp.wrapping_add(27648), v2, v16, v50.wrapping_sub(v46));
				v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v55 = v49.wrapping_add(v54);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v57 = (((v33 as u64)) as *const u64).read_unaligned();
				v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v60 = v55.wrapping_mul(v59);
				if ((v44 > v60)) {
					v67 = v44;
					break 'b6;
				} else {
					v67 = v60;
					break 'b6;
				}
			}
			'b10: {
				v68 = i224c20f21a38bc26(cx, fp.wrapping_add(27648), v2, v21);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v70 = (((v33 as u64)) as *const u64).read_unaligned();
				v72 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v75 = v72.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v75)) {
					v78 = 1u32;
					'l9: loop {
						v79 = v78.wrapping_mul(2u32);
						v80 = any(&v2);
						if v80 {
							if ((v79 < v75)) {
								v78 = v79;
								continue 'l9;
							} else {
								v82 = v79;
								break 'b10;
							}
						} else {
							v82 = v79;
							break 'b10;
						}
					}
				} else {
					v82 = 1u32;
					break 'b10;
				}
			}
			v83 = v68.wrapping_mul(v82);
			if ((v67 > v83)) {
				v63 = v67;
				break 'b3;
			} else {
				v63 = v83;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `wv_present`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46cd236ddf042b5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v112: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v166: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = i6d49ef0292e2b7a3(cx, fp.wrapping_add(14848), v3, a0, a1, a3, a5, a6, v48);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, 0u32);
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(splat(v83 as u32), v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((fp as u64).wrapping_add(9728), 128);
							v104 = ((v83 as u64)).wrapping_mul(8u64);
							v105 = add64(v102, splat64(v104 as u64));
							v106 = i16bfc7f45735f18f(cx, fp.wrapping_add(14848), v98, a0, a1, a3, a5, a6, v83);
							stj_u64(v98, v106, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v104 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v112 = v83.wrapping_add(1u32);
								(v82, v83) = (v108, v112);
								continue 'l16;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v86 = fla((fp as u64).wrapping_add(9728), 128);
				v87 = i1c06eaddd3c851e9(cx, fp.wrapping_add(14848), v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v86, v48);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v117 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v118 = and_r(v93, v117);
					v120 = bsl_r(v118, ceq_r(v80, R([vdupq_n_u32(0); 1])), v91);
					v121 = orr_r(v92, v118);
					v122 = bic_r(v93, v121);
					v123 = any(&v122);
					if v123 {
						'b30: {
							v127 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v128 = a7;
							v129 = and_r(v122, v128);
							v130 = any(&v129);
							if v130 {
								v134 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v137 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v129, v134), 1);
								v139 = bsl_r(v129, cge_r(v127, v137), a7);
								v142 = v139;
								break 'b30;
							} else {
								v142 = a7;
								break 'b30;
							}
						}
						'b33: {
							v143 = v142;
							v144 = and_r(v122, v143);
							v145 = any(&v144);
							if v145 {
								v149 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v152 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v144, v149), 1);
								v154 = bsl_r(v144, clt_r(v127, v152), v142);
								v157 = v154;
								break 'b33;
							} else {
								v157 = v142;
								break 'b33;
							}
						}
						'b38: {
							v158 = v157;
							v159 = and_r(v122, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v162 = (v29 == 2u32);
									if v162 {
										v169 = bsl_r(v159, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
										v172 = v169;
										break 'b39;
									} else {
										v172 = splat(if v162 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v174 = and_r(v172, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v175 = v174;
									v176 = bic_r(v159, v175);
									v177 = any(&v176);
									if v177 {
										v179 = add_r(splat(v40 as u32), a4);
										v183 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v38 as u64))) as *const u32, v179.0[r], v176.0[r]) }]);
										v184 = i67af165203c5a94a(cx, fp.wrapping_add(23040), v176, a0, v183);
										v186 = lda_u64_o(add64(v184, splat64(600u64 as u64)), v176);
										v192 = lda_u32_o(add64(v184, add64(v186, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 1])))), v176);
										v194 = bsl_r(v176, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v174);
										v197 = v194;
										break 'b42;
									} else {
										v197 = v174;
										break 'b42;
									}
								}
								v198 = bsl_r(v159, v197, v157);
								v165 = v198;
								break 'b38;
							} else {
								v165 = v157;
								break 'b38;
							}
						}
						v166 = bsl_r(v122, v165, v120);
						v69 = v166;
						break 'b11;
					} else {
						v69 = v120;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46dc1d54174799ea(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(splat(a3 as u32), a4);
	v8 = a3.wrapping_add(1u32);
	v10 = clt_r(v7, splat(v8 as u32));
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, splat(v8 as u32));
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, splat(v8 as u32));
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, splat(v8 as u32));
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46df5d0c033a3cbd(cx: Cx) {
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
	ia689931bec9e6a65(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46e847efe76c9464(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v24: u32;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	v1 = k;
	v24 = (!63u32);
	v27 = a0.wrapping_add(((((623u32 & v24)) as u64)));
	v30 = a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v31 = 4u32.wrapping_mul(a1);
	v34 = (64u32.wrapping_add(v31).wrapping_add(63u32) & v24);
	v37 = (v34.wrapping_add(v31).wrapping_add(63u32) & v24);
	v40 = (v37.wrapping_add(v31).wrapping_add(63u32) & v24);
	v42 = 4u32.wrapping_mul(v30.wrapping_add(1u32));
	v45 = (v40.wrapping_add(v42).wrapping_add(63u32) & v24);
	v48 = (v45.wrapping_add(v42).wrapping_add(63u32) & v24);
	v51 = (v48.wrapping_add(v31).wrapping_add(63u32) & v24);
	v54 = (v51.wrapping_add(v31).wrapping_add(63u32) & v24);
	v57 = (v54.wrapping_add(v31).wrapping_add(63u32) & v24);
	v59 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v62 = (v57.wrapping_add(v59).wrapping_add(63u32) & v24);
	v65 = (v62.wrapping_add(v31).wrapping_add(63u32) & v24);
	v68 = (v65.wrapping_add(v59).wrapping_add(63u32) & v24);
	v69 = (fp as u64).wrapping_add(3072);
	v70 = a2.wrapping_add(v69);
	(((v70.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v27);
	(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v70.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v30);
	(((v70.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(64u32);
	(((v70.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v34);
	(((v70.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v37);
	(((v70.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v40);
	(((v70.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v45);
	(((v70.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v48);
	(((v70.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v51);
	(((v70.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v54);
	(((v70.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v57);
	(((v70.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v62);
	(((v70.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v70.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v68);
	return ;
}

/// `i128_sub`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i470905e4ec0d3ddc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v26: u64;
	let mut v27: u64;
	'b3: {
		v0 = k;
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v14 = v8.wrapping_sub(v9);
		v15 = (v11 as u64);
		v17 = v15.wrapping_sub(((v13 as u64)));
		if ((v8 < v9)) {
			v22 = 1u32;
			break 'b3;
		} else {
			v22 = 0u32;
			break 'b3;
		}
	}
	v25 = (v17.wrapping_sub(((v22 as u64))) as i64);
	v26 = (fp as u64).wrapping_add(1536);
	v27 = a2.wrapping_add(v26);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v27.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v25);
	return ;
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i470bc82bf665c3bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	v1 = k;
	v8 = icb54d0dec0cf0364(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
	v10 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = ibce73014d3c74c9a(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, ((v8 as u32)), 2u32, 3u32, a3);
	return v12;
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i476f27173f0471bc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i476f61c3e29224d2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v23: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i67af165203c5a94a(cx, fp.wrapping_add(7168), v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = ib3620f85b849fb06(cx, fp.wrapping_add(7168), v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47817df741f95c1f(cx: Cx) {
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
	icc0ed80346d33719(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ukl_tg_reduce64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47f73971ddf85958(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<2>, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v41: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v66: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v85: u32;
	let mut v87: u64;
	let mut v89: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v111: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v116: u64;
	let mut v123: u64;
	let mut v118: i64;
	let mut v120: bool;
	let mut v131: u32;
	v3 = k;
	v14 = and_r(a2, splat(15));
	v15 = R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-4)) }]);
	v16 = a3.checked_div(16u32).unwrap_or(0);
	(v18, v19) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v20 = lo::<1, 2>(v18);
			v21 = (v19 & 15u32);
			v22 = { let (_d, _v, _k) = ((v21) as u32, v20, v3); match _d { 1 => and_r(R([{ let r = 0usize; vshuf_xor1_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor1_u32(_v.0[r]) }])), 2 => and_r(R([{ let r = 0usize; vshuf_xor2_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor2_u32(_v.0[r]) }])), 4 => and_r(R([{ let r = 0usize; vshuf_xor4_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor4_u32(_v.0[r]) }])), 8 => and_r(R([{ let r = 0usize; vshuf_xor8_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor8_u32(_v.0[r]) }])), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v25 = { let (_d, _v, _k) = ((v21) as u32, (lo::<1, 2>(shr64(v18, (32u64 as u32) % 64))), v3); match _d { 1 => and_r(R([{ let r = 0usize; vshuf_xor1_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor1_u32(_v.0[r]) }])), 2 => and_r(R([{ let r = 0usize; vshuf_xor2_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor2_u32(_v.0[r]) }])), 4 => and_r(R([{ let r = 0usize; vshuf_xor4_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor4_u32(_v.0[r]) }])), 8 => and_r(R([{ let r = 0usize; vshuf_xor8_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor8_u32(_v.0[r]) }])), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v27 = shl64(cat_w(v25, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v29 = orr_r(v27, cat_w(v22, R([vdupq_n_u32(0); 1])));
			v30 = (a0 == 0u32);
			if v30 {
				v34 = add64(v18, v29);
				v41 = v34;
				break 'b4;
			} else {
				v36 = v18;
				v38 = lt64s(v36, v29);
				if ((a0 == 1u32)) {
					v44 = v38;
					v45 = bic_r(v3, v44);
					v46 = bsl_w(v45, v29, v18);
					v41 = v46;
					break 'b4;
				} else {
					v48 = v38;
					v49 = bic_r(v3, v48);
					v50 = bsl_w(v49, v18, v29);
					v41 = v50;
					break 'b4;
				}
			}
		}
		'b11: {
			v42 = any(&v3);
			if v42 {
				v52 = v19.wrapping_shl(1u32 as u32);
				if v42 {
					if ((v52 < 16u32)) {
						(v18, v19) = (v41, v52);
						continue 'l1;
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
		'b16: {
			if ((v16 <= 1u32)) {
				v66 = v41;
				break 'b16;
			} else {
				'b19: {
					v62 = ceq_r(v14, splat(0u32 as u32));
					v63 = and_r(v3, v62);
					v64 = any(&v63);
					if v64 {
						v68 = mul_r(splat(2u32 as u32), v15);
						v71 = add64(splat64(a4 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = ((lo::<1, 2>(v41)), v68, v63); for r in 0..1 { scatter_u32((0u64.wrapping_add((a4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						v74 = add_r(v68, splat(1u32 as u32));
						v77 = add64(splat64(a4 as u64), mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = ((lo::<1, 2>(shr64(v41, (32u64 as u32) % 64))), v74, v63); for r in 0..1 { scatter_u32((0u64.wrapping_add((a4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v85 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v87 = ((v85 as u64)).wrapping_shl(32u64 as u32);
					v89 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v91 = (v87 | ((v89 as u64)));
					if ((1u32 < v16)) {
						(v94, v95) = (v91, 1u32);
						'l22: loop {
							'b26: {
								v96 = 2u32.wrapping_mul(v95);
								v101 = (((a4.wrapping_add((((v96.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v103 = ((v101 as u64)).wrapping_shl(32u64 as u32);
								v107 = (((a4.wrapping_add((((v96 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v109 = (v103 | ((v107 as u64)));
								if v30 {
									v116 = v94.wrapping_add(v109);
									v123 = v116;
									break 'b26;
								} else {
									v118 = (v94 as i64);
									v120 = (v118 < ((v109 as i64)));
									if ((a0 == 1u32)) {
										if v120 {
											v123 = v94;
											break 'b26;
										} else {
											v123 = v109;
											break 'b26;
										}
									} else {
										if v120 {
											v123 = v109;
											break 'b26;
										} else {
											v123 = v94;
											break 'b26;
										}
									}
								}
							}
							if v42 {
								v131 = v95.wrapping_add(1u32);
								if v42 {
									if ((v131 < v16)) {
										(v94, v95) = (v123, v131);
										continue 'l22;
									} else {
										v111 = v123;
										break 'b23;
									}
								} else {
									v111 = v123;
									break 'b23;
								}
							} else {
								v111 = v123;
								break 'b23;
							}
						}
					} else {
						v111 = v91;
						break 'b23;
					}
				}
				v66 = splat64(v111 as u64);
				break 'b16;
			}
		}
		return v66;
	}
}

/// `text_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47fbb3695130869a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v108: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v175: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v153: bool;
	let mut v157: bool;
	let mut v165: bool;
	let mut v161: bool;
	let mut v169: bool;
	let mut v173: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	'b5: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v22 = lda_u32(a1, v5);
		v23 = add64(a0, splat64(12u64 as u64));
		v24 = lda_u32(v23, v5);
		v26 = cge_r(v22, v24);
		v27 = and_r(v5, v26);
		v28 = bic_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u64(a0, v28);
				v32 = lda_u32(a1, v28);
				sta_u32(a1, v28, add_r(v32, splat(1u32 as u32)));
				v37 = lda_u8_o(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 1]))), v28);
				v38 = v37;
				v40 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v28), R([vdupq_n_u32(0); 1]));
				v41 = ceq_r(v40, R([vdupq_n_u32(0); 1]));
				v44 = orr_r(v41, cne_r(v38, splat(92u32 as u32)));
				v45 = and_r(v28, v44);
				v46 = any(&v45);
				if v46 {
					v52 = clt_r(v38, splat(128u32 as u32));
					v53 = bic_r(v45, v52);
					v55 = clt_r(v38, splat(224u32 as u32));
					v56 = bic_r(v53, v55);
					v58 = clt_r(v38, splat(240u32 as u32));
					v59 = bic_r(v56, v58);
					v62 = bsl_r(v53, bsl_r(v56, bsl_r(v59, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
					sta_u32(a2, v45, v38);
					(v71, v72) = (v45, 1u32);
					'l6: loop {
						'b14: {
							v73 = any(&v71);
							if v73 {
								v79 = clt_r(splat(v72 as u32), v62);
								v80 = v79;
								v81 = and_r(v71, v80);
								v82 = lda_u32(a1, v81);
								v83 = lda_u32(v23, v81);
								v86 = and_r(v79, clt_r(v82, v83));
								v87 = and_r(v71, v86);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(a0, v87);
									v92 = lda_u32(a1, v87);
									sta_u32(a1, v87, add_r(v92, splat(1u32 as u32)));
									v97 = lda_u8(add64(v91, cat_w(v92, R([vdupq_n_u32(0); 1]))), v87);
									v98 = v97;
									v99 = 8u32.wrapping_mul(v72);
									v100 = R([{ let r = 0usize; vshlq_u32(v98.0[r], vdupq_n_s32((((v99 as u32) % 32) as i32))) }]);
									v101 = lda_u32(a2, v87);
									sta_u32(a2, v87, orr_r(v101, v100));
									v104 = bic_r(v87, v27);
									v105 = any(&v104);
									if v105 {
										v108 = v72.wrapping_add(1u32);
										(v71, v72) = (v104, v108);
										continue 'l6;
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
						v75 = bic_r(v45, v27);
						v76 = bsl_r(v75, v62, splat(0u32 as u32));
						v77 = orr_r(v27, v75);
						(v66, v67) = (v77, v76);
						break 'b7;
					}
				} else {
					(v66, v67) = (v27, splat(0u32 as u32));
					break 'b7;
				}
			}
			v68 = bic_r(v28, v66);
			v69 = any(&v68);
			if v69 {
				'b19: {
					v111 = lda_u32(a1, v68);
					v112 = lda_u32(v23, v68);
					v114 = cge_r(v111, v112);
					v115 = and_r(v68, v114);
					v116 = any(&v115);
					if v116 {
						v119 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v115, splat(92u32 as u32), a2);
						v120 = bsl_r(v115, v119, v67);
						v121 = orr_r(v66, v115);
						(v124, v125) = (v121, v120);
						break 'b19;
					} else {
						(v124, v125) = (v66, v67);
						break 'b19;
					}
				}
				v126 = bic_r(v68, v124);
				v127 = any(&v126);
				if v127 {
					v129 = lda_u64(a0, v126);
					v130 = lda_u32(a1, v126);
					sta_u32(a1, v126, add_r(v130, splat(1u32 as u32)));
					v135 = lda_u8_o(add64(v129, cat_w(v130, R([vdupq_n_u32(0); 1]))), v126);
					v136 = v135;
					(v139, v140, v141) = (v126, v126, v125);
					'l22: loop {
						v142 = any(&v139);
						if v142 {
							'b39: {
								'b38: {
									'b36: {
										'b37: {
											'b35: {
												'b34: {
													v144 = (words1(v136)[first(&v139) & 15] as u32);
													v146 = ceq_r(v136, splat(v144 as u32));
													v147 = and_r(v139, v146);
													v148 = bic_r(v139, v147);
													match v144 {
														34u32 => {
															v175 = any(&v147);
															if v175 {
																v183 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v147, splat(34u32 as u32), a2);
																v184 = bsl_r(v147, v183, v141);
																(v151, v152) = (v10, v184);
																break 'b34;
															} else {
																(v139, v140, v141) = (v148, v147, v141);
																continue 'l22;
															}
														}
														92u32 => {
															(v151, v152) = (v147, v141);
															break 'b34;
														}
														110u32 => {
															(v155, v156) = (v147, v141);
															break 'b35;
														}
														114u32 => {
															(v163, v164) = (v147, v141);
															break 'b36;
														}
														116u32 => {
															(v159, v160) = (v147, v141);
															break 'b37;
														}
														117u32 => {
															(v167, v168) = (v147, v141);
															break 'b38;
														}
														_ => {
															(v171, v172) = (v147, v141);
															break 'b39;
														}
													}
												}
												v153 = any(&v151);
												if v153 {
													v187 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v151, splat(92u32 as u32), a2);
													v188 = bsl_r(v151, v187, v152);
													(v155, v156) = (v10, v188);
													break 'b35;
												} else {
													(v139, v140, v141) = (v148, v151, v152);
													continue 'l22;
												}
											}
											v157 = any(&v155);
											if v157 {
												v191 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v155, splat(10u32 as u32), a2);
												v192 = bsl_r(v155, v191, v156);
												(v159, v160) = (v10, v192);
												break 'b37;
											} else {
												(v139, v140, v141) = (v148, v155, v156);
												continue 'l22;
											}
										}
										v161 = any(&v159);
										if v161 {
											v195 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v159, splat(9u32 as u32), a2);
											v196 = bsl_r(v159, v195, v160);
											(v163, v164) = (v10, v196);
											break 'b36;
										} else {
											(v139, v140, v141) = (v148, v159, v160);
											continue 'l22;
										}
									}
									v165 = any(&v163);
									if v165 {
										v199 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v163, splat(13u32 as u32), a2);
										v200 = bsl_r(v163, v199, v164);
										(v167, v168) = (v10, v200);
										break 'b38;
									} else {
										(v139, v140, v141) = (v148, v163, v164);
										continue 'l22;
									}
								}
								v169 = any(&v167);
								if v169 {
									'b54: {
										v203 = i7aff5c5cc83deff5(cx, fp.wrapping_add(2560), v167, a0, a1);
										v205 = ceq_r(v203, splat(4294967295u32 as u32));
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											v210 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v206, v203, a2);
											v211 = bsl_r(v206, v210, splat(4294967295u32 as u32));
											v214 = v211;
											break 'b54;
										} else {
											v214 = splat(4294967295u32 as u32);
											break 'b54;
										}
									}
									v215 = bsl_r(v167, v214, v168);
									(v171, v172) = (v10, v215);
									break 'b39;
								} else {
									(v139, v140, v141) = (v148, v167, v168);
									continue 'l22;
								}
							}
							v173 = any(&v171);
							if v173 {
								v217 = lda_u32(a1, v171);
								sta_u32(a1, v171, sub_r(v217, splat(1u32 as u32)));
								v220 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v171, splat(92u32 as u32), a2);
								v221 = bsl_r(v171, v220, v172);
								(v139, v140, v141) = (v148, v10, v221);
								continue 'l22;
							} else {
								(v139, v140, v141) = (v148, v171, v172);
								continue 'l22;
							}
						} else {
							v49 = v141;
							break 'b5;
						}
					}
				} else {
					v49 = v125;
					break 'b5;
				}
			} else {
				v49 = v67;
				break 'b5;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47feedca14768e8b(cx: Cx) {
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
	i2b1f7ec68431a266(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i486a90b61bace766(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v8: R<1>;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v61: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: u32;
	let mut v58: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v82: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: bool;
	let mut v83: u32;
	let mut v87: u32;
	'b3: {
		v8 = k;
		v23 = a3.wrapping_shr(3u32 as u32);
		v24 = i4983ff823be52e26(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = v23.wrapping_mul(8u32);
		v26 = a3.wrapping_sub(v25);
		if ((v26 == 0u32)) {
			v29 = (v24 as u32);
			v34 = v29;
			break 'b3;
		} else {
			'b8: {
				v31 = ie18e8bd154b0b15b(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 1u32);
				if ((v31 == 1u32)) {
					v37 = id1f6c4404291d42d(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 2u32, v25.wrapping_shr(10u32 as u32));
					v39 = i6f4b73abca4242f9(cx, fp.wrapping_add(5632), v8, a0, v37, ((v25 & 1023u32)), 8u32);
					v40 = (!0u64);
					v44 = v40.wrapping_shr(((7u32.wrapping_sub(v26).wrapping_mul(8u32) as u64)) as u32);
					v46 = (v44 & ((!255u64)));
					v47 = (v39 & v46);
					v48 = (!v47);
					if ((((((((!(((((v48 & 9187201950435737471u64)).wrapping_add(9187201950435737471u64)) | v48)))) & 9259542123273814144u64)) & v46)) == 0u64)) {
						v61 = (v47 & 71777214294589695u64);
						v64 = v61.wrapping_add(((v47.wrapping_shr(8u64 as u32) & 71777214294589695u64)));
						v65 = (v64 & 281470681808895u64);
						v68 = v65.wrapping_add(((v64.wrapping_shr(16u64 as u32) & 281470681808895u64)));
						v69 = (v68 & 4294967295u64);
						v73 = (v24.wrapping_add(v69.wrapping_add(v68.wrapping_shr(32u64 as u32))) as u32);
						v34 = v73;
						break 'b3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b12: {
				v58 = v25.wrapping_add(1u32);
				if ((v58 <= a3)) {
					(v76, v77) = (v58, v24);
					'l11: loop {
						v78 = i53cf981e1c0d4ab3(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 1u32, v76);
						v79 = v77.wrapping_add(v78);
						v80 = any(&v8);
						if v80 {
							v87 = v76.wrapping_add(1u32);
							if v80 {
								if ((v87 <= a3)) {
									(v76, v77) = (v87, v79);
									continue 'l11;
								} else {
									v82 = v79;
									break 'b12;
								}
							} else {
								v82 = v79;
								break 'b12;
							}
						} else {
							v82 = v79;
							break 'b12;
						}
					}
				} else {
					v82 = v24;
					break 'b12;
				}
			}
			v83 = (v82 as u32);
			v34 = v83;
			break 'b3;
		}
	}
	return v34;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4875847e21f1f165(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(46592);
	i4d5034dab9246b1a(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
	v17 = (((v12.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = a1.wrapping_add(4u64);
	v21 = (((v20 as u64)) as *const u32).read_unaligned();
	v22 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v21);
	v23 = (fp as u64).wrapping_add(21248);
	v24 = (fp as u64).wrapping_add(29696);
	i46e847efe76c9464(cx, fp.wrapping_add(26624), v3, v22, v19, v23.wrapping_sub(v24));
	v27 = (((v20 as u64)) as *const u32).read_unaligned();
	v28 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v27);
	v29 = i7f77bdf4831f0f9b(cx, fp.wrapping_add(26624), v3, v12, v23, a5);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v31);
	v34 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = i4b71e1bf758964bb(cx, fp.wrapping_add(26624), v3, v17, v32, v34, v28.wrapping_add(432u64));
	return v29;
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i487cbc364845a103(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48b7ce0c44a5aa7c(cx: Cx) {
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
	i0ebdb8318235a7f3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48df6d360b9d4efc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = icf4e1a1928d3c175(cx, fp.wrapping_add(14848), v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i495b9d830f5acc4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: u64;
	let mut v70: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v72: R<1>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4983ff823be52e26(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = ie18e8bd154b0b15b(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = id1f6c4404291d42d(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v3, a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return ((v20 & v30));
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49c8a6a7470739b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> i64 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u64;
	let mut v10: i64;
	v0 = k;
	v5 = id1ff562ecac8fd0c(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	v7 = (fp as u64).wrapping_add(18432);
	ib53f3e6dc353d263(cx, fp.wrapping_add(9728), v0, a0, v5, v6.wrapping_sub(v7));
	v10 = ib9834cd95bba65e3(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v10;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49ff88932101b317(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v57: u32;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: u64;
	let mut v79: u64;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	v1 = k;
	v17 = fla((fp as u64).wrapping_add(13568), 24);
	v18 = (fp as u64).wrapping_add(13568);
	v19 = (fp as u64).wrapping_add(19968);
	ib5bcf073c00d1839(cx, fp.wrapping_add(16896), v1, a1, a4, v18.wrapping_sub(v19));
	v23 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v25 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v27 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v29 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v31 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v33 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v34 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v36 = i17f3993e03232da8(cx, fp.wrapping_add(16896), v1, a0, a1, v23);
	{ let v: R<2> = v36; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v38 = fla((fp as u64).wrapping_add(14592), 4);
	v39 = ib4889cf1d074f6af(cx, fp.wrapping_add(16896), v1, a1, a2, v25);
	v40 = ib4889cf1d074f6af(cx, fp.wrapping_add(16896), v1, a1, a2, v23);
	{ let v: R<2> = sub64(v39, v40); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v44 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<2> = cat_w(v29, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v47 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<2> = cat_w(v31, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v50 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<2> = cat_w(v27, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v53 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<2> = cat_w(v33, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v57 = 0u32;
	'l1: loop {
		v59 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v60 = lo::<1, 2>(v59);
		v62 = ((v57 as u64)).wrapping_mul(8u64);
		v79 = v62.wrapping_shl(5u64 as u32);
		v64 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v79 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v79 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v65 = add_r(v60, splat(40u32 as u32));
		v67 = i9818a53e1a4a081a(cx, fp.wrapping_add(18944), v1, a3, v65, a4, v57, v64);
		v68 = any(&v1);
		if v68 {
			v70 = v57.wrapping_add(1u32);
			if v68 {
				if ((v70 < 6u32)) {
					v57 = v70;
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

/// `wv_xown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a06e35ff1a96b67(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v13 = (l64(a0)[first(&v0) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = add64(a0, splat64(184u64 as u64));
				v20 = lda_u64(v19, v0);
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v0);
				v26 = lda_u32_o(add64(v22, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
				v27 = ic9a7e615e60473cf(cx, fp.wrapping_add(10240), v0, v20, v26);
				v28 = ceq_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = bic_r(v0, v29);
				v31 = any(&v30);
				if v31 {
					v37 = lda_u64(v21, v30);
					v41 = lda_u32_o(add64(v37, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v30);
					v45 = bsl_r(v30, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v41.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32)), v28);
					v48 = v45;
					break 'b6;
				} else {
					v48 = v28;
					break 'b6;
				}
			}
			v49 = v48;
			v50 = bic_r(v0, v49);
			v51 = any(&v50);
			if v51 {
				v53 = lda_u64(v19, v50);
				v55 = id8b1a8ca46ccb34e(cx, fp.wrapping_add(10240), v50, v53, add64(a0, splat64(200u64 as u64)), v27);
				v57 = bsl_r(v50, cne_r(v55, splat(4294967295u32 as u32)), v48);
				v35 = v57;
				break 'b5;
			} else {
				v35 = v48;
				break 'b5;
			}
		} else {
			v33 = i6e46c02092e5a61f(cx, fp.wrapping_add(0), v0, v13, a1, a2);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a0c317ed7bcc2bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<2>;
	v0 = k;
	v5 = ibb7a9856b295cb8b(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	ife9c4f19459aa930(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = i68e35512911ef231(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v11;
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a16f38778365346(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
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
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a286aa9b207adea(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u64;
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
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v133: R<1>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: u32;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: u32;
	let mut v210: u32;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v199: R<1>;
	let mut v211: u32;
	let mut v212: R<1>;
	let mut v244: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v236: u32;
	v14 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(39936);
	ic086693179f2f1dc(cx, fp.wrapping_add(23040), v14, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v14) & 15] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = if762121b01fc084b(cx, fp.wrapping_add(23040), v14, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = id2ad57e00e046617(cx, fp.wrapping_add(23040), v14, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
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
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v14, v111);
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v118 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v113, v63, v117);
					v120 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v121 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v113, v63, v120);
					v123 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v124 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v113, v63, v123);
					v126 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = v124.wrapping_add(324u64);
					v128 = (((v127 as u64)) as *const u32).read_unaligned();
					v129 = (((v127 as u64)) as *const u32).read_unaligned();
					v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v104), splat(0u32 as u32))));
					if ((v126 == 0u32)) {
						v138 = (((v118.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v138 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
						v141 = (((v118.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
						v143 = add_r(splat(v141 as u32), mul_r(splat(4u32 as u32), v139));
						v146 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v143), 1);
						v147 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v138 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
						(v151, v152, v153) = (v146, v147, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v126 == 1u32)) {
							v156 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
							v158 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v104));
							v161 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v158), 1);
							(v151, v152, v153) = (v161, splat(0u32 as u32), splat(0u32 as u32));
							break 'b12;
						} else {
							if ((v126 == 2u32)) {
								v165 = i55749ab97f0c8097(cx, fp.wrapping_add(23040), v113, v118, v121);
								v166 = add_r(splat(v165 as u32), v104);
								v168 = (((v118.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
								v170 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v166));
								v173 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v170), 1);
								(v151, v152, v153) = (v173, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								'b27: {
									v176 = (((v118.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
									v177 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v176 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
									v179 = (((v118.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
									v181 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v177));
									v184 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v181), 1);
									v186 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v186 != 0u32)) {
										v190 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v191 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v113, v63, v190);
										v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v176 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]))));
										v197 = ldg_u32_o((0u64.wrapping_add((v191 as u64))) as *const u8, ix_on(v113, v194), 1);
										v201 = v197;
										break 'b27;
									} else {
										v199 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v176 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
										v201 = v199;
										break 'b27;
									}
								}
								v205 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v201), splat(1u32 as u32))));
								v208 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v205), 1);
								(v151, v152, v153) = (v184, v201, v208);
								break 'b12;
							}
						}
					}
				}
				'b21: {
					if v114 {
						if ((0u32 < v128)) {
							v210 = 0u32;
							'l24: loop {
								v211 = 4u32.wrapping_mul(v210);
								v212 = add_r(v133, splat(v211 as u32));
								{ let i = words1(v212); stj_u32(v113, splat(0u32 as u32), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v114 {
									v236 = v210.wrapping_add(1u32);
									if v114 {
										if ((v236 < v128)) {
											v210 = v236;
											continue 'l24;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v217 = add_r(v133, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v217, 1, v113, v151);
				v221 = add_r(v133, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v221, 1, v113, v152);
				v225 = add_r(v133, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v225, 1, v113, splat(1u32 as u32));
				if ((v128 > 4u32)) {
					v244 = add_r(v133, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v244, 1, v113, v153);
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

/// `po_cols`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a32b83d0df66435(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v150: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v149: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v123: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	v1 = k;
	v15 = ib24fdbac5350a733(cx, fp.wrapping_add(12288), v1, a0, a1, a2);
	sta_u32(a4, v1, splat(1u32 as u32));
	v17 = fla((fp as u64).wrapping_add(10752), 4);
	v150 = (fp as u64).wrapping_add(10752);
	{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	(v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v43 = clt_r(v42, v15);
				v44 = v43;
				v45 = and_r(v20, v44);
				v46 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v49 = and_r(v43, clt_r(v46, splat(16u32 as u32)));
				v50 = and_r(v20, v49);
				v51 = any(&v50);
				if v51 {
					'b13: {
						v54 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v55 = fla((fp as u64).wrapping_add(11008), 4);
						v149 = (fp as u64).wrapping_add(11008);
						v56 = (((fp as u64).wrapping_add(10752).wrapping_add(first(&v50) as u64 * 4)) as *const u32).read_unaligned();
						v57 = i95f6e90934ce786e(cx, fp.wrapping_add(12288), v50, a0, a1, a2, v56, v149);
						v58 = ceq_r(v57, splat(4u32 as u32));
						v61 = orr_r(v58, ceq_r(v57, splat(5u32 as u32)));
						v62 = and_r(v50, v61);
						v63 = bic_r(v50, v61);
						v64 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v67 = bsl_r(v62, orr_r(v21, R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v64.0[r], vdupq_n_u32(31)))) }])), v21);
						v68 = any(&v63);
						if v68 {
							'b16: {
								v71 = ceq_r(v57, splat(1u32 as u32));
								v72 = v71;
								v73 = and_r(v63, v72);
								v74 = any(&v73);
								if v74 {
									v81 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v82 = i262e9c7b6878633a(cx, fp.wrapping_add(12288), v73, a0, a1, v81, a3);
									v83 = bsl_r(v73, v82, v71);
									v86 = v83;
									break 'b16;
								} else {
									v86 = v71;
									break 'b16;
								}
							}
							v87 = v86;
							v88 = and_r(v63, v87);
							v89 = bic_r(v63, v87);
							v90 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v93 = bsl_r(v88, orr_r(v67, R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v90.0[r], vdupq_n_u32(31)))) }])), v67);
							v94 = any(&v89);
							if v94 {
								'b24: {
									v96 = and_r(v89, v72);
									v97 = bic_r(v89, v72);
									v98 = any(&v96);
									if v98 {
										sta_u32(a4, v96, splat(0u32 as u32));
										break 'b24;
									} else {
										break 'b24;
									}
								}
								v105 = ceq_r(v57, splat(6u32 as u32));
								v106 = and_r(v97, v105);
								v107 = bic_r(v97, v105);
								v108 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v111 = bsl_r(v106, orr_r(v22, R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v108.0[r], vdupq_n_u32(31)))) }])), v22);
								v112 = ceq_r(v57, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v107, v113);
								v115 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v119 = and_r(v112, clt_r(add_r(v115, splat(1u32 as u32)), v15));
								v120 = and_r(v107, v119);
								v121 = bsl_r(v120, splat(1u32 as u32), v23);
								(v77, v78, v79) = (v93, v111, v121);
								break 'b13;
							} else {
								(v77, v78, v79) = (v93, v22, v23);
								break 'b13;
							}
						} else {
							(v77, v78, v79) = (v67, v22, v23);
							break 'b13;
						}
					}
					if v51 {
						v123 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						{ let v = add_r(v123, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v50, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						(v20, v21, v22, v23) = (v50, v77, v78, v79);
						continue 'l1;
					} else {
						(v26, v27, v28) = (v79, v77, v78);
						break 'b6;
					}
				} else {
					(v26, v27, v28) = (v23, v21, v22);
					break 'b6;
				}
			} else {
				(v26, v27, v28) = (v23, v21, v22);
				break 'b6;
			}
		}
		v29 = add64(a0, splat64(180u64 as u64));
		v30 = lda_u32(v29, v1);
		v31 = i2302b3f1bf2d2008(cx, fp.wrapping_add(22016), v1, a0, a1, a2);
		v32 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(22016), v1, a0, v30, v31, splat(4u32 as u32));
		v33 = lda_u64(a1, v1);
		v35 = lda_u32_o(add64(v33, splat64(440u64 as u64)), v1);
		v38 = eq64(v32, cat_w(v35, R([vdupq_n_u32(0); 1])));
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			'b19: {
				v128 = ceq_r(v26, splat(0u32 as u32));
				v129 = v128;
				v130 = and_r(v39, v129);
				v131 = any(&v130);
				if v131 {
					v134 = lda_u64(a1, v130);
					v135 = lda_u32(v29, v130);
					v136 = i2302b3f1bf2d2008(cx, fp.wrapping_add(22016), v130, a0, a1, a2);
					v137 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(22016), v130, a0, v135, v136, splat(5u32 as u32));
					v138 = idaf6ff6a43f8b624(cx, fp.wrapping_add(12288), v130, v134, v137, v15, v27, v28, v150);
					v140 = bsl_r(v130, cne_r(v138, splat(4294967295u32 as u32)), v128);
					v143 = v140;
					break 'b19;
				} else {
					v143 = v128;
					break 'b19;
				}
			}
			v144 = v143;
			v145 = bic_r(v39, v144);
			sta_u32(a4, v39, bsl_r(v145, splat(0u32 as u32), splat(1u32 as u32)));
			return v27;
		} else {
			return v27;
		}
	}
}

