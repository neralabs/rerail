//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i627927de2b1d352f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v22: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v54: u32;
	let mut v58: u64;
	let mut v63: R<1>;
	let mut v64: u64;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v68: bool;
	let mut v77: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: R<2>;
	let mut v97: u64;
	let mut v101: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u32;
	let mut v132: R<1>;
	let mut v123: u64;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v155: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v162: u32;
	let mut v166: u32;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v236: R<1>;
	let mut v239: u64;
	let mut v246: u64;
	let mut v244: u64;
	let mut v248: R<2>;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v22 = 0u64;
		v30 = 4u32.wrapping_mul(a3);
		v36 = (((a1.wrapping_add((((44u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add((((60u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = a4.wrapping_shr(10u32 as u32);
		v44 = v43.wrapping_mul(4u32);
		v45 = i75facd77699aae80(cx, fp.wrapping_add(10240), v6, a0, v42, v44, 4u32);
		v46 = (v45 as u32);
		v48 = i75facd77699aae80(cx, fp.wrapping_add(10240), v6, a0, v42, v44.wrapping_add(4u32), 4u32);
		v49 = (v48 as u32);
		v54 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v58 = ((v36 as u64)).wrapping_add(8u64);
			if ((v58 > ((v54 as u64)))) {
				(v63, v64, v65, v66, v67) = (v13, 0u64, v6, v46, v49);
				break 'b5;
			} else {
				'b10: {
					v72 = v54.wrapping_sub(v36).wrapping_sub(8u32);
					if ((v49 < v72)) {
						v77 = v49;
						break 'b10;
					} else {
						v77 = v72;
						break 'b10;
					}
				}
				if ((v46 < v77)) {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v77);
					break 'b5;
				} else {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v77, v77);
					break 'b5;
				}
			}
		} else {
			(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v49);
			break 'b5;
		}
	}
	'b13: {
		v68 = any(&v63);
		if v68 {
			'b18: {
				v86 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v89 = (((v86 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v91 = ((v43 as u64)).wrapping_mul(4u64);
				if ((v89 > v91)) {
					'b19: {
						v97 = v89.wrapping_sub(v91);
						if ((4u64 < v97)) {
							v106 = 4u64;
							break 'b19;
						} else {
							v106 = v97;
							break 'b19;
						}
					}
					v107 = (v106 as u32);
					v101 = v107;
					break 'b18;
				} else {
					v101 = 0u32;
					break 'b18;
				}
			}
			if ((v101 == 0u32)) {
				v109 = if any(&v63) { 0u64 } else { v64 };
				v95 = splat64(v109 as u64);
				break 'b13;
			} else {
				if v68 {
					'b26: {
						v112 = (v66 as u64);
						v113 = (v67 as u64);
						v115 = (a4.wrapping_shr(8u32 as u32) & 3u32);
						if ((v115 == 0u32)) {
							v132 = splat(0u32 as u32);
							break 'b26;
						} else {
							v123 = v112.wrapping_add(2u64.wrapping_mul(((v115.wrapping_sub(1u32) as u64))));
							v125 = splat(if ((v123 < v113)) { u32::MAX } else { 0 });
							v126 = bic_r(v63, v125);
							v129 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(10240), v63, a0, splat(v36 as u32), splat((((if any(&v126) { v113 } else { v123 }) as u32)) as u32), 2u32);
							v130 = lo::<1, 2>(v129);
							v132 = v130;
							break 'b26;
						}
					}
					v135 = v112.wrapping_add(2u64.wrapping_mul(((v115 as u64))));
					v137 = splat(if ((v135 < v113)) { u32::MAX } else { 0 });
					v138 = bic_r(v63, v137);
					v141 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(10240), v63, a0, splat(v36 as u32), splat((((if any(&v138) { v113 } else { v135 }) as u32)) as u32), 2u32);
					v142 = lo::<1, 2>(v141);
					v145 = v112.wrapping_add(2u64.wrapping_mul(((v101 as u64))));
					v148 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
					(v150, v151, v152) = (v63, v132, v132);
					'l27: loop {
						'b32: {
							v153 = any(&v150);
							if v153 {
								v193 = clt_r(v151, v142);
								v194 = and_r(v150, v193);
								v195 = any(&v194);
								if v195 {
									v199 = add64(splat64(v145 as u64), cat_w(v151, R([vdupq_n_u32(0); 1])));
									v201 = lt64(v199, splat64(v113 as u64));
									v202 = bic_r(v194, v201);
									v205 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(10240), v194, a0, splat(v36 as u32), (lo::<1, 2>(bsl_w(v202, splat64(v113 as u64), v199))), 8u32);
									v206 = orr_r(v205, splat64(9259542123273814144u64 as u64));
									v209 = sub64(v206, splat64(((v148 & ((!9259542123273814144u64)))) as u64));
									v211 = and_r(mvn_r(v205), splat64(v148 as u64));
									v213 = mvn_r(eor_r(v205, splat64(v148 as u64)));
									v217 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v211, and_r(v213, mvn_r(v209))));
									v218 = sub_r(v142, v151);
									v220 = cge_r(v218, splat(8u32 as u32));
									v221 = bic_r(v194, v220);
									v227 = bsl_w(v221, and_r(v217, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v218), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v217);
									v228 = { let w0 = l64(v227); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v231 = bsl_r(v194, add_r(v152, (lo::<1, 2>(v228))), v152);
									v232 = bic_r(v194, v65);
									v233 = any(&v232);
									if v233 {
										v236 = add_r(v151, splat(8u32 as u32));
										(v150, v151, v152) = (v232, v236, v231);
										continue 'l27;
									} else {
										v155 = v231;
										break 'b32;
									}
								} else {
									v155 = v152;
									break 'b32;
								}
							} else {
								v155 = v152;
								break 'b32;
							}
						}
						'b37: {
							v156 = bic_r(v63, v65);
							v157 = bsl_r(v156, v155, v132);
							v162 = (((base_on(&v156, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v166 = (v162.wrapping_shr(((v30.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
							v170 = v112.wrapping_add(2u64.wrapping_mul(((v101.wrapping_sub(1u32) as u64))));
							v172 = splat(if ((v170 < v113)) { u32::MAX } else { 0 });
							v173 = bic_r(v156, v172);
							v176 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(10240), v156, a0, splat(v36 as u32), splat((((if any(&v173) { v113 } else { v170 }) as u32)) as u32), 2u32);
							v179 = add64(splat64(v145 as u64), cat_w((lo::<1, 2>(v176)), R([vdupq_n_u32(0); 1])));
							v180 = cat_w(v157, R([vdupq_n_u32(0); 1]));
							v183 = add64(v179, mul64(v180, splat64(((v166 as u64)) as u64)));
							v185 = lt64(v183, splat64(v113 as u64));
							v186 = bic_r(v156, v185);
							v189 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(10240), v156, a0, splat(v36 as u32), (lo::<1, 2>(bsl_w(v186, splat64(v113 as u64), v183))), 8u32);
							if ((v166 >= 8u32)) {
								v239 = (!0u64);
								v246 = v239;
								break 'b37;
							} else {
								v244 = 1u64.wrapping_shl(((v166.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
								v246 = v244;
								break 'b37;
							}
						}
						v248 = bsl_w(v156, and_r(v189, splat64(v246 as u64)), splat64(v64 as u64));
						v95 = v248;
						break 'b13;
					}
				} else {
					v95 = splat64(v64 as u64);
					break 'b13;
				}
			}
		} else {
			v95 = splat64(v64 as u64);
			break 'b13;
		}
	}
	return v95;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i630159b147aff291(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v38 = (((a0.wrapping_add(((v33.wrapping_add(a3.wrapping_mul(4u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v38;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i636257b66e2b02f8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v17: u8;
	let mut v18: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v46: u64;
	let mut v49: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v11 = 0u64;
	(v13, v14, v15, v16) = (0u32, 0u64, v5, v11);
	'l1: loop {
		'b4: {
			v17 = i35655df31f65931a(cx, fp.wrapping_add(1536), v2, a0);
			v18 = (v17 as u32);
			v20 = (((v18 & 127u32)) as u64);
			v23 = (v14 | v20.wrapping_shl(((v13 as u64)) as u32));
			if ((((v18 & 128u32)) == 0u32)) {
				v28 = orr_r(v15, v2);
				(v31, v32) = (v28, v23);
				break 'b4;
			} else {
				(v31, v32) = (v15, v16);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v2, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v13.wrapping_add(7u32);
				if v34 {
					if ((v36 < 64u32)) {
						(v13, v14, v15, v16) = (v36, v23, v31, v32);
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
		'b14: {
			if v34 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = if any(&v33) { 0u64 } else { v32 };
				v49 = v46;
				break 'b14;
			} else {
				v49 = v32;
				break 'b14;
			}
		}
		return v49;
	}
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63752553e78d4b44(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: u32;
	'b4: {
		v1 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v22 = (l64(a0)[first(&v1) & 15] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = (l64(a1)[first(&v1) & 15] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v1) & 15] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v1, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a3)[first(&v1) & 15] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a4)[first(&v1) & 15] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v1, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v1) & 15] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = orr_r(v45, v49);
		v51 = (l64(a6)[first(&v1) & 15] as u64);
		v53 = eq64(a6, splat64(v51 as u64));
		v54 = bic_r(v1, v53);
		v55 = orr_r(v50, v54);
		v56 = (l64(a7)[first(&v1) & 15] as u64);
		v58 = eq64(a7, splat64(v56 as u64));
		v59 = bic_r(v1, v58);
		v60 = orr_r(v55, v59);
		v61 = any(&v60);
		if v61 {
			v64 = lda_u32_o(add64(a7, splat64(320u64 as u64)), v1);
			v65 = sub_r(v64, splat(1u32 as u32));
			v66 = iabfd6a06fe9af885(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
			v67 = and_r(v66, v65);
			(v73, v74, v75, v76, v77) = (v1, 0u32, v67, splat(v21 as u32), v15);
			'l3: loop {
				'b9: {
					v78 = any(&v73);
					if v78 {
						v86 = cle_r(splat(v74 as u32), v65);
						v87 = and_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v97 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v75), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v87);
								v99 = ceq_r(v97, splat(0u32 as u32));
								v100 = and_r(v87, v99);
								v101 = bsl_r(v100, splat(4294967295u32 as u32), v76);
								v102 = orr_r(v77, v100);
								v103 = bic_r(v87, v102);
								v104 = any(&v103);
								if v104 {
									v108 = i5a49d3432637a501(cx, fp.wrapping_add(11776), v103, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v97, splat(1u32 as u32)), a11, a12);
									v109 = v108;
									v110 = and_r(v103, v109);
									v111 = bsl_r(v110, v75, v101);
									v112 = orr_r(v102, v110);
									v113 = bic_r(v103, v112);
									v116 = bsl_r(v113, and_r(add_r(v75, splat(1u32 as u32)), v65), v75);
									(v119, v120, v121) = (v112, v116, v111);
									break 'b12;
								} else {
									(v119, v120, v121) = (v102, v75, v101);
									break 'b12;
								}
							}
							v122 = bic_r(v87, v119);
							v123 = any(&v122);
							if v123 {
								v125 = v74.wrapping_add(1u32);
								(v73, v74, v75, v76, v77) = (v122, v125, v120, v121, v119);
								continue 'l3;
							} else {
								(v80, v81) = (v119, v121);
								break 'b9;
							}
						} else {
							(v80, v81) = (v77, v76);
							break 'b9;
						}
					} else {
						(v80, v81) = (v77, v76);
						break 'b9;
					}
				}
				v82 = bic_r(v1, v80);
				v83 = bsl_r(v82, splat(4294967295u32 as u32), v81);
				v71 = v83;
				break 'b4;
			}
		} else {
			v69 = ideb69b2c3d61b088(cx, fp.wrapping_add(0), v1, v22, v26, v31, v36, v41, v46, v51, v56, a8, a9, a10, a11, a12);
			v71 = v69;
			break 'b4;
		}
	}
	return v71;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6392264a398ef84f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i2503821094462708(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i8dbe8237f45a9528(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `wave_head_groups_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i639d17f4c69acdaa(cx: Cx) {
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
	i7cf64acfc0f6dcdb(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63a926e9acbd1b60(cx: Cx) {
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
	i73fe78878f8c83b8(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_head_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63b3e1043c18ecbd(cx: Cx) {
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
	i44531c6b34dfd703(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63f19e0f420fcf02(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v9 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = ifc0f3acdd083ee1a(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = ia5e35b39886da107(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wv_cemit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i641b1b5df66c7489(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: R<1>, a6: R<1>, a7: R<1>, a8: u64, a9: R<1>, a10: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v37: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b3: {
		v0 = k;
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		if ((!a4)) {
			v24 = ie76ec5c71715b1e7(cx, fp.wrapping_add(12800), v0, a0, a1, a2, a5, a6, a8, a9, a10);
			v37 = v24;
			break 'b3;
		} else {
			'b6: {
				v26 = add_r(a2, splat(8u32 as u32));
				v29 = ldg_u32_o((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v0, v26), 1);
				v30 = sub_r(v29, splat(1u32 as u32));
				v31 = i76beb78cfc721b5e(cx, fp.wrapping_add(12800), v0, a0, a1, a2, v30);
				v32 = ceq_r(v31, R([vdupq_n_u32(0); 1]));
				v33 = v32;
				v34 = bic_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v39 = ide8d86897436bd34(cx, fp.wrapping_add(12800), v34, a0, v21, a3, a7, a5, v30);
					v40 = iabf2bb1a8673c51e(cx, fp.wrapping_add(12800), v34, a0, a1, a2, v30);
					v42 = bsl_r(v34, eq64(v39, v40), v32);
					v45 = v42;
					break 'b6;
				} else {
					v45 = v32;
					break 'b6;
				}
			}
			'b9: {
				v46 = v45;
				v47 = and_r(v0, v46);
				v48 = any(&v47);
				if v48 {
					v50 = ie76ec5c71715b1e7(cx, fp.wrapping_add(12800), v47, a0, a1, a2, a5, a6, a8, a9, a10);
					v51 = bsl_r(v47, v50, a10);
					v54 = v51;
					break 'b9;
				} else {
					v54 = a10;
					break 'b9;
				}
			}
			'b12: {
				v55 = i3a3319076a2c15db(cx, fp.wrapping_add(12800), v0, a0, a1, a2);
				v56 = v55;
				v57 = and_r(v0, v56);
				v58 = any(&v57);
				if v58 {
					v61 = i85d0c843fbf8c259(cx, fp.wrapping_add(12800), v57, a0, a1, a3, 2u32, sub_r(R([vdupq_n_u32(0); 1]), a6));
					v62 = i1ac67f354bdddf79(cx, fp.wrapping_add(12800), v57, a0, a1, a2, a3, v61, a7, a5);
					v64 = bsl_r(v57, ceq_r(v62, R([vdupq_n_u32(0); 1])), v55);
					v67 = v64;
					break 'b12;
				} else {
					v67 = v55;
					break 'b12;
				}
			}
			v68 = v67;
			v69 = and_r(v0, v68);
			v70 = any(&v69);
			if v70 {
				v72 = orr_r(a5, splat(1073741824u32 as u32));
				v74 = ie76ec5c71715b1e7(cx, fp.wrapping_add(12800), v69, a0, a1, a2, v72, sub_r(R([vdupq_n_u32(0); 1]), a6), a8, a9, v54);
				v75 = bsl_r(v69, v74, v54);
				v37 = v75;
				break 'b3;
			} else {
				v37 = v54;
				break 'b3;
			}
		}
	}
	return v37;
}

/// `house_probe_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i643790ba04fd2254(cx: Cx) {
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
	ibd1353e2240fea47(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64546a8906f984e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = iadcfcae475e3f02f(cx, fp.wrapping_add(2048), v2, a1, ({ let w0 = words1(a3); let w1 = words1(a2); let mut _o = [0u32; 16]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), ({ let w0 = words1(a3); let w1 = words1(a2); let mut _o = [0u32; 16]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) })));
}

/// `hp_pop_near`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i646f03eb7a755d7e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v33: bool;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v51: R<1>;
	let mut v208: R<1>;
	let mut v215: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v139: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v203: R<2>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v12 = sub_r(a2, splat(1u32 as u32));
		v14 = ceq_r(v12, splat(0u32 as u32));
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b7: {
				v19 = lda_u32(a1, v16);
				v24 = lda_u64_o(add64(a0, cat_w(add_r(v19, mul_r(splat(8u32 as u32), v12)), R([vdupq_n_u32(0); 1]))), v16);
				if v17 {
					(v29, v30, v31, v32) = (v16, v6, splat(0u32 as u32), v24);
					'l6: loop {
						'b13: {
							v33 = any(&v29);
							if v33 {
								(v40, v41, v42) = (v29, 1u32, splat(4294967295u32 as u32));
								'l12: loop {
									'b20: {
										v45 = mul_r(splat(2u32 as u32), add_r(mul_r(splat(2u32 as u32), v31), splat(v41 as u32)));
										v46 = clt_r(v45, v12);
										v47 = v46;
										v48 = and_r(v40, v47);
										v49 = any(&v48);
										if v49 {
											'b22: {
												v60 = ceq_r(v42, splat(4294967295u32 as u32));
												v61 = v60;
												v62 = bic_r(v48, v61);
												v63 = any(&v62);
												if v63 {
													v74 = lda_u32(add64(a1, splat64(4u64 as u64)), v62);
													v75 = lda_u32(a1, v62);
													v80 = lda_u64(add64(a0, cat_w(add_r(v75, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 1]))), v62);
													v81 = lda_u32(a1, v62);
													v86 = lda_u64(add64(a0, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v42)), R([vdupq_n_u32(0); 1]))), v62);
													v88 = ceq_r(v74, splat(3u32 as u32));
													v89 = bic_r(v62, v88);
													v91 = and_r(lt64s(v80, v86), splat(1));
													v96 = bsl_r(v62, cne_r(bsl_r(v89, and_r(lt64s(v86, v80), splat(1)), v91), R([vdupq_n_u32(0); 1])), v60);
													v99 = v96;
													break 'b22;
												} else {
													v99 = v60;
													break 'b22;
												}
											}
											v100 = bsl_r(v48, v99, v46);
											v66 = v100;
											break 'b20;
										} else {
											v66 = v46;
											break 'b20;
										}
									}
									v67 = v66;
									v68 = and_r(v40, v67);
									v69 = bsl_r(v68, v45, v42);
									v70 = bic_r(v40, v15);
									v71 = any(&v70);
									if v71 {
										v102 = v41.wrapping_add(1u32);
										if v71 {
											if ((v102 <= 2u32)) {
												(v40, v41, v42) = (v70, v102, v69);
												continue 'l12;
											} else {
												v51 = v69;
												break 'b13;
											}
										} else {
											v51 = v69;
											break 'b13;
										}
									} else {
										v51 = v69;
										break 'b13;
									}
								}
							} else {
								v51 = splat(4294967295u32 as u32);
								break 'b13;
							}
						}
						'b21: {
							v52 = bic_r(v29, v15);
							v53 = ceq_r(v51, splat(4294967295u32 as u32));
							v54 = v53;
							v55 = bic_r(v52, v54);
							v56 = any(&v55);
							if v56 {
								v111 = lda_u32(add64(a1, splat64(4u64 as u64)), v55);
								v112 = lda_u32(a1, v55);
								v117 = lda_u64(add64(a0, cat_w(add_r(v112, mul_r(splat(8u32 as u32), v51)), R([vdupq_n_u32(0); 1]))), v55);
								v119 = ceq_r(v111, splat(3u32 as u32));
								v120 = bic_r(v55, v119);
								v122 = and_r(lt64s(v117, v32), splat(1));
								v128 = bsl_r(v55, ceq_r(cne_r(bsl_r(v120, and_r(lt64s(v32, v117), splat(1)), v122), R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1])), v53);
								v131 = v128;
								break 'b21;
							} else {
								v131 = v53;
								break 'b21;
							}
						}
						'b31: {
							v132 = v131;
							v133 = and_r(v52, v132);
							v134 = orr_r(v30, v133);
							v135 = bic_r(v52, v134);
							v136 = bic_r(v135, v15);
							v137 = any(&v136);
							if v137 {
								'b34: {
									v139 = lda_u32(a1, v136);
									v144 = add64(a0, cat_w(add_r(v139, mul_r(splat(8u32 as u32), mul_r(splat(2u32 as u32), v31))), R([vdupq_n_u32(0); 1])));
									v145 = lda_u32(a1, v136);
									v150 = lda_u64(add64(a0, cat_w(add_r(v145, mul_r(splat(8u32 as u32), v51)), R([vdupq_n_u32(0); 1]))), v136);
									sta_u64(v144, v136, v150);
									v153 = bsl_r(v136, R([{ let r = 0usize; vshlq_u32(v51.0[r], vdupq_n_s32(-1)) }]), v31);
									v154 = add_r(v51, splat(1u32 as u32));
									v155 = clt_r(v154, v12);
									v156 = v155;
									v157 = and_r(v136, v156);
									v158 = any(&v157);
									if v158 {
										v168 = lda_u32(add64(a1, splat64(4u64 as u64)), v157);
										v169 = lda_u32(a1, v157);
										v174 = lda_u64(add64(a0, cat_w(add_r(v169, mul_r(splat(8u32 as u32), v154)), R([vdupq_n_u32(0); 1]))), v157);
										v176 = ceq_r(v168, splat(3u32 as u32));
										v177 = bic_r(v157, v176);
										v179 = and_r(lt64s(v174, v32), splat(1));
										v184 = bsl_r(v157, cne_r(bsl_r(v177, and_r(lt64s(v32, v174), splat(1)), v179), R([vdupq_n_u32(0); 1])), v155);
										v187 = v184;
										break 'b34;
									} else {
										v187 = v155;
										break 'b34;
									}
								}
								v188 = v187;
								v189 = and_r(v136, v188);
								v190 = any(&v189);
								if v190 {
									v192 = lda_u32(a1, v189);
									v193 = mul_r(splat(8u32 as u32), v154);
									v197 = lda_u64(add64(a0, cat_w(add_r(v192, v193), R([vdupq_n_u32(0); 1]))), v189);
									v198 = lda_u32(a1, v189);
									sta_u64(add64(a0, cat_w(add_r(v198, v193), R([vdupq_n_u32(0); 1]))), v189, v32);
									v203 = bsl_w(v189, v197, v32);
									(v161, v162) = (v153, v203);
									break 'b31;
								} else {
									(v161, v162) = (v153, v32);
									break 'b31;
								}
							} else {
								(v161, v162) = (v31, v32);
								break 'b31;
							}
						}
						v163 = bic_r(v29, v134);
						v164 = bic_r(v163, v15);
						v165 = any(&v164);
						if v165 {
							(v29, v30, v31, v32) = (v164, v134, v161, v162);
							continue 'l6;
						} else {
							(v35, v36) = (v161, v162);
							break 'b7;
						}
					}
				} else {
					(v35, v36) = (splat(0u32 as u32), v24);
					break 'b7;
				}
			}
			if v17 {
				v208 = lda_u32(a1, v16);
				sta_u64_o(add64(a0, cat_w(add_r(v208, mul_r(splat(8u32 as u32), mul_r(splat(2u32 as u32), v35))), R([vdupq_n_u32(0); 1]))), v16, v36);
				v215 = bsl_r(v16, v12, splat(0u32 as u32));
				v27 = v215;
				break 'b5;
			} else {
				v27 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `wave_join_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64873da6e2baa709(cx: Cx) {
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
	i744165482f1b10ff(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64940b00417d4640(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = i2b821173200051c5(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = i4356ecfdc4708c04(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v14, R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(5120), v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = i83a292beaaff28fc(cx, fp.wrapping_add(3072), v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64a033405c09fde8(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i4369cd3d915328d2(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e0b93a36bad140(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: bool;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: i64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v86: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: i64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: i64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v155: u64;
	v1 = k;
	v10 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 248);
	v12 = (fp as u64).wrapping_add(88);
	v13 = ((((v12 as u64)) as *const u8).read_unaligned() != 0);
	if v13 {
		v15 = v10.wrapping_add(96u64);
		v16 = (fp as u64).wrapping_add(12800);
		v17 = a1.wrapping_add(v16);
		core::ptr::copy((v15 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v20 = (fp as u64).wrapping_add(84);
			v21 = (((v20 as u64)) as *const u32).read_unaligned();
			v22 = (((v10 as u64)) as *const i64).read_unaligned();
			v23 = (fp as u64).wrapping_add(7936);
			v24 = (fp as u64).wrapping_add(17408);
			i808ca7f89c77564f(cx, fp.wrapping_add(14848), v1, v21, v22, v23.wrapping_sub(v24));
			v27 = (fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v23 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (fp as u64).wrapping_add(7940);
					v62 = (fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (fp as u64).wrapping_add(7944);
					v66 = (fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (fp as u64).wrapping_add(7948);
					v70 = (((v20 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (fp as u64).wrapping_add(12800);
					v82 = a1.wrapping_add(v81);
					core::ptr::copy((v23 as u64) as *const u8, (v82 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v86 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v86 == v31)) {
			(((v23 as u64)) as *mut u32).write_unaligned(2u32);
			v90 = (fp as u64).wrapping_add(7940);
			v91 = (fp as u64).wrapping_add(160);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			(((v90 as u64)) as *mut u32).write_unaligned(v92);
			v94 = (fp as u64).wrapping_add(7944);
			v95 = (fp as u64).wrapping_add(164);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
			(((v94 as u64)) as *mut u32).write_unaligned(v96);
			v98 = (fp as u64).wrapping_add(7948);
			v99 = (fp as u64).wrapping_add(80);
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			(((v98 as u64)) as *mut u32).write_unaligned(v100);
			v102 = (fp as u64).wrapping_add(7984);
			v103 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v102 as u64)) as *mut u64).write_unaligned(v103);
			v105 = (fp as u64).wrapping_add(7992);
			v106 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v105 as u64)) as *mut u64).write_unaligned(v106);
			v108 = (fp as u64).wrapping_add(12800);
			v109 = a1.wrapping_add(v108);
			core::ptr::copy((v23 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v112 = (((v52 as u64)) as *const u64).read_unaligned();
				v113 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v112 == v113)) {
					v116 = (((v44 as u64)) as *const u64).read_unaligned();
					v117 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v116 < v117)) {
						(((v23 as u64)) as *mut u32).write_unaligned(3u32);
						v122 = (fp as u64).wrapping_add(7940);
						v123 = (fp as u64).wrapping_add(176);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						(((v122 as u64)) as *mut u32).write_unaligned(v124);
						v126 = (fp as u64).wrapping_add(7960);
						v127 = (fp as u64).wrapping_add(24);
						v128 = (((v127 as u64)) as *const i64).read_unaligned();
						(((v126 as u64)) as *mut i64).write_unaligned(v128);
						v130 = (fp as u64).wrapping_add(7968);
						v131 = (fp as u64).wrapping_add(32);
						v132 = (((v131 as u64)) as *const i64).read_unaligned();
						(((v130 as u64)) as *mut i64).write_unaligned(v132);
						v134 = (fp as u64).wrapping_add(7976);
						v135 = (fp as u64).wrapping_add(184);
						v136 = (((v135 as u64)) as *const i64).read_unaligned();
						(((v134 as u64)) as *mut i64).write_unaligned(v136);
						v138 = (fp as u64).wrapping_add(7984);
						v139 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v138 as u64)) as *mut u64).write_unaligned(v139);
						v141 = (fp as u64).wrapping_add(12800);
						v142 = a1.wrapping_add(v141);
						core::ptr::copy((v23 as u64) as *const u8, (v142 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v23 as u64)) as *mut u32).write_unaligned(1u32);
			v147 = (fp as u64).wrapping_add(7940);
			v148 = (fp as u64).wrapping_add(160);
			v149 = (((v148 as u64)) as *const u32).read_unaligned();
			(((v147 as u64)) as *mut u32).write_unaligned(v149);
			v151 = (fp as u64).wrapping_add(7984);
			v152 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v151 as u64)) as *mut u64).write_unaligned(v152);
			v154 = (fp as u64).wrapping_add(12800);
			v155 = a1.wrapping_add(v154);
			core::ptr::copy((v23 as u64) as *const u8, (v155 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i650ed3fe90a1570e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i5820e1c47d883adb(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ib193e6c13510cd6d(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6514df60bbd44411(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v58: u64;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = ia3d6463adae6f619(cx, fp.wrapping_add(13824), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7424), 4);
				v58 = (fp as u64).wrapping_add(7424);
				v26 = fla((fp as u64).wrapping_add(7680), 1);
				v27 = (fp as u64).wrapping_add(7936);
				v28 = (fp as u64).wrapping_add(30208);
				i1430e4b4a61d4769(cx, fp.wrapping_add(13824), v22, a0, a1, v58, v26, v27.wrapping_sub(v28));
				v31 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v32 = v31;
				v33 = and_r(v22, v32);
				v34 = bic_r(v22, v32);
				v35 = any(&v33);
				if v35 {
					v41 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
					v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v43 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(13824), v33, a0, v41, v42, a2);
					v46 = v43;
					break 'b9;
				} else {
					v46 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v47 = any(&v34);
				if v47 {
					v49 = fla((fp as u64).wrapping_add(7936), 80);
					v50 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v51 = i005962bb8fe9c4a7(cx, fp.wrapping_add(13824), v34, v49, v50, a2);
					v52 = bsl_w(v34, v51, v46);
					v55 = v52;
					break 'b12;
				} else {
					v55 = v46;
					break 'b12;
				}
			}
			v56 = bsl_w(v22, v55, v21);
			v38 = v56;
			break 'b8;
		} else {
			v38 = v21;
			break 'b8;
		}
	}
	return v38;
}

/// `wn_vfind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i651619036a092d82(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v37: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v3 = k;
		v14 = (((a0.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v16 = (!((v14 != 0u64)));
		if v16 {
			v23 = splat(if v16 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
			v21 = cgt_r(a4, splat(v20 as u32));
			v23 = v21;
			break 'b3;
		}
	}
	'b6: {
		v24 = v23;
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla((fp as u64).wrapping_add(1536), 4);
			v37 = (fp as u64).wrapping_add(1536);
			v30 = i34e631e7ff416129(cx, fp.wrapping_add(6656), v26, splat64(a0 as u64), splat64(a1 as u64), a2, a4, true, a5, v37);
			v31 = i3a6486cce1c7ef64(cx, fp.wrapping_add(6656), v26, splat64(a0 as u64), 1u32, a3, v37, v30);
			v32 = bsl_r(v26, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b6;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v35;
}

/// `consolidate_ixplaces_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65539648d2a5f844(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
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
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v61: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(54272);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(34304), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(37376);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(34304), v2, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v2, a0, v23);
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(34304);
		core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v33 = (fp as u64).wrapping_add(25600);
		v34 = (fp as u64).wrapping_add(48128);
		i20dd00b5b46c757e(cx, fp.wrapping_add(34304), v2, v27, v10, v32, v33.wrapping_sub(v34));
		core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v38 = (((v28 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v40 != 0u32)) {
			v61 = 0u32;
			break 'b3;
		} else {
			v44 = (fp as u64).wrapping_add(32256);
			v45 = (fp as u64).wrapping_add(44032);
			icdfed237f59a7203(cx, fp.wrapping_add(34304), v2, v10, v44.wrapping_sub(v45));
			v48 = (((v44 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(33024);
			icdfed237f59a7203(cx, fp.wrapping_add(34304), v2, v10, v49.wrapping_sub(v45));
			v53 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v54 = v48.wrapping_add(v53);
			core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v56 = (((v28 as u64)) as *const u64).read_unaligned();
			v58 = (((v56.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v59 = v54.wrapping_mul(v58);
			v61 = v59;
			break 'b3;
		}
	}
	return v61;
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6555fb7df712de99(cx: Cx) {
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
	ice12c24b4b1773ec(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rel_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i658378d95193b5db(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v94: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v113: R<1>;
	let mut v119: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v121: R<1>;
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
		v35 = i5e112ed95379b5c1(cx, fp.wrapping_add(4096), v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i78b053b30664297c(cx, fp.wrapping_add(4096), v4, a1, a2, v36, 8u32);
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
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
					ifdc95a01eb0d6479(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i3443460591542a2b(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = i5e112ed95379b5c1(cx, fp.wrapping_add(4096), v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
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
											{ let i = words1(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								ifdc95a01eb0d6479(cx, fp.wrapping_add(4096), v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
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

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6609a359ff854245(cx: Cx) {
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
	i537d5fa7da92126d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xknown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i664fef8daf8de6d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v12: bool;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v17 = (l64(a0)[first(&v1) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v26 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a3))));
				v27 = add64(a0, splat64(176u64 as u64));
				v28 = lda_u64(v27, v1);
				v29 = cat_w(v26, R([vdupq_n_u32(0); 1]));
				v31 = lda_u32_o(add64(v28, v29), v1);
				v33 = ceq_r(v31, splat(1u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i83e4b9cbacb7416a(cx, fp.wrapping_add(11264), v34, a0, a1, a3);
					v42 = cne_r(v41, splat(4294967295u32 as u32));
					(v45, v46) = (v34, v42);
					break 'b6;
				} else {
					(v45, v46) = (v6, splat(if v12 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v47 = bic_r(v1, v45);
			v48 = any(&v47);
			if v48 {
				v50 = ceq_r(v31, splat(2u32 as u32));
				v51 = v50;
				v52 = and_r(v47, v51);
				v53 = lda_u64(v27, v52);
				v57 = lda_u32_o(add64(v53, cat_w(add_r(v26, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v52);
				v58 = and_r(v57, splat(255u32 as u32));
				v60 = lda_u32(add64(a0, splat64(256u64 as u64)), v52);
				v63 = and_r(v50, ceq_r(v58, v60));
				v64 = and_r(v47, v63);
				v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v46);
				v66 = orr_r(v45, v64);
				v67 = bic_r(v47, v66);
				v68 = any(&v67);
				if v68 {
					v71 = lda_u64(v27, v67);
					v73 = lda_u32_o(add64(v71, v29), v67);
					v74 = ceq_r(v73, splat(2u32 as u32));
					v76 = orr_r(v74, ceq_r(v73, splat(4u32 as u32)));
					v79 = bsl_r(v67, orr_r(v76, ceq_r(v73, splat(5u32 as u32))), v65);
					v39 = v79;
					break 'b5;
				} else {
					v39 = v65;
					break 'b5;
				}
			} else {
				v39 = v46;
				break 'b5;
			}
		} else {
			v37 = i76beb78cfc721b5e(cx, fp.wrapping_add(0), v1, v17, a1, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ch_ctx_var`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i666ab23b4ad92268(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v21: R<1>;
	let mut v45: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v48: u32;
	v0 = k;
	v11 = add_r(a1, splat(16u32 as u32));
	v14 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v16, v17, v18) = (v0, 0u32, v14);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v38 = clt_r(splat(v17 as u32), a2);
				v39 = and_r(v16, v38);
				v40 = any(&v39);
				if v40 {
					v45 = bsl_r(v39, and_r(v18, sub_r(v18, splat(1u32 as u32))), v18);
					if v40 {
						v48 = v17.wrapping_add(1u32);
						(v16, v17, v18) = (v39, v48, v45);
						continue 'l1;
					} else {
						v21 = v45;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		v23 = ceq_r(v21, splat(0u32 as u32));
		v24 = bic_r(v0, v23);
		v27 = R([{ let r = 0usize; vclzq_u32(and_r(v21, sub_r(splat(0u32 as u32), v21)).0[r]) }]);
		v29 = bsl_r(v24, sub_r(splat(31u32 as u32), v27), splat(32u32 as u32));
		v30 = add_r(a1, splat(56u32 as u32));
		v32 = add_r(v30, mul_r(splat(8u32 as u32), v29));
		v35 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v32), 1);
		return v35;
	}
}

/// `ch_lkey`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i669ded550f4512cc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v10 = cne_r(a4, splat(4294967295u32 as u32));
		v13 = and_r(v10, clt_r(a5, splat(64u32 as u32)));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = add_r(a4, mul_r(splat(4u32 as u32), a5));
		v20 = ldg_u32_o(base_on(&v14, 0u64.wrapping_add((a3 as u64))), ix_on(v14, v17), 1);
		v21 = any(&v15);
		if v21 {
			v23 = ibe1a48b89646de52(cx, fp.wrapping_add(10240), v15, a0, a1, a2, a5);
			v24 = bsl_r(v15, v23, v20);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	return v27;
}

/// `intern_made_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66c0faed23b8538e(cx: Cx) {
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
	ifbc74945e88d87b9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66d9b3ba0075fbd4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	'b3: {
		v16 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v39 = i7a377461558249a5(cx, fp.wrapping_add(11264), v16, a0, a1);
		v40 = i87057725da760e23(cx, fp.wrapping_add(11264), v16, a0);
		v42 = lda_u32(add64(v39, splat64(328u64 as u64)), v16);
		v44 = ceq_r(v42, splat(810440018u32 as u32));
		v45 = and_r(v16, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(v39, splat64(64u64 as u64)), v45);
			v50 = ceq_r(v49, splat(809911634u32 as u32));
			v51 = v50;
			v52 = and_r(v45, v51);
			v54 = lda_u32(add64(v39, splat64(68u64 as u64)), v52);
			v57 = and_r(v50, cgt_r(v54, splat(0u32 as u32)));
			v58 = and_r(v45, v57);
			v59 = bic_r(v45, v57);
			v61 = lda_u32(add64(v39, splat64(72u64 as u64)), v58);
			v62 = bsl_r(v59, splat(4294967295u32 as u32), v61);
			v63 = i92ad151573b91da1(cx, fp.wrapping_add(11264), v45, a0, v62);
			v65 = lda_u32(add64(v39, splat64(336u64 as u64)), v45);
			v67 = lda_u32(add64(v39, splat64(332u64 as u64)), v45);
			v69 = clt_r(v65, v67);
			v70 = bic_r(v45, v69);
			v72 = add_r(v63, bsl_r(v70, v67, v65));
			v73 = add64(v39, splat64(344u64 as u64));
			v74 = lda_u32(v73, v45);
			v76 = lda_u32(add64(v39, splat64(348u64 as u64)), v45);
			v77 = add64(v73, splat64(48u64 as u64));
			v78 = fla((fp as u64).wrapping_add(8704), 80);
			v79 = add64(splat64(a2 as u64), v78);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v77, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v63, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v72, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v74, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v45, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v108 = v45;
			break 'b3;
		} else {
			v108 = v20;
			break 'b3;
		}
	}
	v109 = bic_r(v16, v108);
	v110 = any(&v109);
	if v110 {
		v113 = lda_u64(add64(v39, splat64(336u64 as u64)), v109);
		v115 = add64(v39, v113);
		v117 = lda_u64(add64(v39, splat64(344u64 as u64)), v109);
		v119 = add64(v39, v117);
		v121 = lda_u64(add64(v39, splat64(352u64 as u64)), v109);
		v123 = add64(v39, v121);
		v125 = lda_u32(add64(v115, splat64(8u64 as u64)), v109);
		v127 = lda_u32(add64(v39, splat64(444u64 as u64)), v109);
		v128 = cne_r(v127, splat(0u32 as u32));
		v129 = v128;
		v130 = and_r(v109, v129);
		v131 = add64(v39, splat64(392u64 as u64));
		v132 = lda_u64(v131, v130);
		v135 = and_r(v128, ne64(v132, splat64(0u64 as u64)));
		v136 = and_r(v109, v135);
		v137 = bic_r(v109, v135);
		v138 = lda_u64(v131, v136);
		v141 = bsl_w(v137, splat64(0u64 as u64), add64(v39, v138));
		v142 = i0b2193af1fc4d275(cx, fp.wrapping_add(11264), v109, v39);
		v144 = lda_u32(add64(v115, splat64(4u64 as u64)), v109);
		v147 = cne_r(and_r(v144, splat(64u32 as u32)), splat(0u32 as u32));
		v148 = and_r(v109, v147);
		v149 = bic_r(v109, v147);
		v151 = lda_u32(add64(v115, splat64(208u64 as u64)), v148);
		v152 = bsl_r(v149, splat(4294967295u32 as u32), v151);
		v153 = add64(v39, splat64(432u64 as u64));
		v154 = lda_u32(v153, v109);
		v156 = lda_u32(add64(v39, splat64(436u64 as u64)), v109);
		v157 = add64(v153, splat64(48u64 as u64));
		v158 = fla((fp as u64).wrapping_add(8704), 80);
		v159 = add64(splat64(a2 as u64), v158);
		stj_u64(v109, v115, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v119, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v157, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v141, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v127, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v142, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v156, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v109, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `house_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i675314d4cdf8da69(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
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
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 15] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v8, v60);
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
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v107 = (((v71.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v103, v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				v127 = clt_r(v94, splat(v125 as u32));
				v128 = and_r(v103, v127);
				v129 = any(&v128);
				if v129 {
					v131 = v68.wrapping_add(8u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v128, v53, v132);
					v134 = (((v131 as u64)) as *const u32).read_unaligned();
					v135 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v128, v53, v134);
					v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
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

/// `phase_gone`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i676b2aadcef72d5e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	v2 = k;
	v16 = lda_u64(a1, v2);
	v17 = lda_u64(a1, v2);
	v19 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
	v21 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
	v23 = lda_u32_o(add64(v17, splat64(28u64 as u64)), v2);
	v25 = cne_r(v23, splat(0u32 as u32));
	v26 = bic_r(v2, v25);
	v27 = bsl_r(v26, v19, v21);
	v32 = lda_u32_o(add64(v16, cat_w(add_r(v27, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
	v33 = lda_u64(a1, v2);
	v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
	v36 = mul_r(splat(4u32 as u32), v32);
	v40 = lda_u32_o(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 1]))), v2);
	v41 = fla((fp as u64).wrapping_add(10496), 24);
	v42 = (fp as u64).wrapping_add(10496);
	v43 = (fp as u64).wrapping_add(15360);
	i1284a463acb8d08b(cx, fp.wrapping_add(12288), v2, a1, v40, v42.wrapping_sub(v43));
	v47 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v49 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v51 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v52 = sub_r(a3, v47);
	v54 = cge_r(v52, v49);
	v55 = and_r(v2, v54);
	v56 = bic_r(v2, v55);
	v57 = any(&v56);
	if v57 {
		v59 = add64(a2, splat64(352u64 as u64));
		v60 = lda_u64(v59, v56);
		v61 = lo::<1, 2>(v60);
		v62 = add_r(v51, v52);
		v63 = i5b685e4f71e4a228(cx, fp.wrapping_add(12288), v56, a0, a1, v47);
		v64 = add_r(v61, splat(40u32 as u32));
		v66 = i9321bbb19091fefe(cx, fp.wrapping_add(14336), v56, a2, v64, v62, 0u32, v63);
		v67 = lda_u64(v59, v56);
		v68 = lo::<1, 2>(v67);
		v69 = lda_u64(a1, v56);
		v71 = lda_u32(add64(a1, splat64(44u64 as u64)), v56);
		v75 = lda_u32_o(add64(v69, cat_w(add_r(v71, v36), R([vdupq_n_u32(0); 1]))), v56);
		v76 = add_r(v68, splat(40u32 as u32));
		v78 = i9321bbb19091fefe(cx, fp.wrapping_add(14336), v56, a2, v76, v62, 1u32, cat_w(v75, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `wn_needs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67910e01fa989dd9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: R<2>) -> bool {
	let mut v13: R<1>;
	let mut v21: R<1>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: bool;
	let mut v50: bool;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v111: bool;
	let mut v72: bool;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: bool;
	let mut v116: u32;
	let mut v113: u32;
	let mut v118: R<2>;
	let mut v120: u32;
	let mut v80: bool;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: bool;
	let mut v114: u32;
	let mut v135: u32;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v86: bool;
	let mut v83: u32;
	let mut v133: u32;
	let mut v154: u32;
	let mut v91: u32;
	let mut v156: bool;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v92: bool;
	let mut v102: u32;
	'b5: {
		v13 = k;
		v21 = R([vdupq_n_u32(0); 1]);
		v30 = false;
		v32 = (((a0.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		if ((v32 != 0u64)) {
			'b6: {
				v36 = (((a0.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a0.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
				v39 = a0.wrapping_add(384u64);
				v40 = (((v39 as u64)) as *const u32).read_unaligned();
				v41 = (a1 > v40);
				if v41 {
					v61 = v41;
					break 'b6;
				} else {
					v54 = (((a0.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
					v56 = 2u32.wrapping_mul(v54.wrapping_add(a2));
					v58 = (((a0.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
					v59 = (v56 > v58);
					v61 = v59;
					break 'b6;
				}
			}
			'b14: {
				if v61 {
					v72 = v61;
					break 'b14;
				} else {
					v65 = (((a0.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
					v67 = 2u32.wrapping_mul(v65.wrapping_add(a3));
					v69 = (((a0.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
					v70 = (v67 > v69);
					v72 = v70;
					break 'b14;
				}
			}
			'b23: {
				if v72 {
					v80 = v72;
					break 'b23;
				} else {
					v75 = v36.wrapping_add(a4);
					v77 = (((a0.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
					v78 = (v75 > v77);
					v80 = v78;
					break 'b23;
				}
			}
			'b36: {
				if v80 {
					v86 = v80;
					break 'b36;
				} else {
					'b44: {
						v83 = v36.wrapping_sub(v38);
						if ((v38 > a4)) {
							v91 = v38;
							break 'b44;
						} else {
							v91 = a4;
							break 'b44;
						}
					}
					v92 = (v83 > v91);
					v86 = v92;
					break 'b36;
				}
			}
			if ((!v86)) {
				(v44, v45, v46, v47, v48, v49) = (v21, a1, 0u32, 0u32, 0u32, false);
				break 'b5;
			} else {
				v96 = (((a0.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
				v98 = (((a0.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
				v99 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((v99 > a1)) {
					v102 = (((v39 as u64)) as *const u32).read_unaligned();
					(v44, v45, v46, v47, v48, v49) = (v13, v102, v96, v98, v38, v30);
					break 'b5;
				} else {
					(v44, v45, v46, v47, v48, v49) = (v13, a1, v96, v98, v38, v30);
					break 'b5;
				}
			}
		} else {
			(v44, v45, v46, v47, v48, v49) = (v13, a1, 0u32, 0u32, 0u32, v30);
			break 'b5;
		}
	}
	'b13: {
		v50 = any(&v44);
		if v50 {
			'b17: {
				sta_u32(a5, v44, splat(v45 as u32));
				v106 = add64(a5, splat64(4u64 as u64));
				v108 = 4u32.wrapping_mul(v46.wrapping_add(a2));
				if v50 {
					if ((16u32 < v108)) {
						v113 = 16u32;
						'l20: loop {
							v114 = v113.wrapping_mul(2u32);
							if v50 {
								if ((v114 < v108)) {
									v113 = v114;
									continue 'l20;
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = 16u32;
						break 'b17;
					}
				} else {
					v116 = 16u32;
					break 'b17;
				}
			}
			'b28: {
				sta_u32(v106, v44, splat(v116 as u32));
				v118 = add64(a5, splat64(8u64 as u64));
				v120 = 4u32.wrapping_mul(v47.wrapping_add(a3));
				if v50 {
					if ((16u32 < v120)) {
						v132 = 16u32;
						'l33: loop {
							v133 = v132.wrapping_mul(2u32);
							if v50 {
								if ((v133 < v120)) {
									v132 = v133;
									continue 'l33;
								} else {
									v135 = v133;
									break 'b28;
								}
							} else {
								v135 = v133;
								break 'b28;
							}
						}
					} else {
						v135 = 16u32;
						break 'b28;
					}
				} else {
					v135 = 16u32;
					break 'b28;
				}
			}
			'b41: {
				sta_u32(v118, v44, splat(v135 as u32));
				v137 = add64(a5, splat64(12u64 as u64));
				v139 = 2u32.wrapping_mul(v48.wrapping_add(a4));
				if ((v139 > 1024u32)) {
					v154 = v139;
					break 'b41;
				} else {
					v154 = 1024u32;
					break 'b41;
				}
			}
			sta_u32(v137, v44, splat(v154 as u32));
			v156 = if any(&v44) { true } else { v49 };
			v111 = v156;
			break 'b13;
		} else {
			v111 = v49;
			break 'b13;
		}
	}
	return v111;
}

