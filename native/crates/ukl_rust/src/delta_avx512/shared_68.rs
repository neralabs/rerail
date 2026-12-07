//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1f96f166beedace(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v34: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<2>;
	let mut v99: u32;
	v3 = k;
	v19 = 0u64;
	v20 = 0u32;
	v21 = false;
	(v23, v24, v25, v26, v27, v28, v29, v30, v31) = (v3, a1, 0u32, splat64(v19 as u64), splat(v20 as u32), splat(v20 as u32), splat(v20 as u32), splat(if v21 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v32 = any(&v23);
			if v32 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v39 = and_r(v36, splat(if ((v25 < 65u32)) { u32::MAX } else { 0 }));
				v40 = and_r(v23, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						v44 = fla((fp as u64).wrapping_add(7168), 80);
						v45 = fla((fp as u64).wrapping_add(9728), 80);
						i4a01fd341d1b4231(cx, fp.wrapping_add(13312), v40, a0, v24);
						v47 = fla((fp as u64).wrapping_add(22016), 80);
						cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(22016), &v40, 80);
						cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v40, 80);
						v51 = ld_u64(((fp as u64).wrapping_add(9728).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v53 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v57 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v59 = cne_r(ld_u8(((fp as u64).wrapping_add(9728).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v60 = bsl_w(v40, v51, v26);
						v61 = bsl_r(v40, v53, v27);
						v62 = bsl_r(v40, v55, v28);
						v63 = bsl_r(v40, v57, v29);
						v64 = bsl_r(v40, v59, v30);
						v66 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
						v67 = v64;
						v68 = and_r(v40, v67);
						v69 = bic_r(v40, v67);
						v70 = cgt_r(a3, splat(0u32 as u32));
						v71 = v70;
						v72 = and_r(v68, v71);
						v77 = lda_u64(add64(v60, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v66)), R([vdupq_n_u32(0); 1]))), v72);
						v80 = and_r(and_r(v70, ne64(v77, splat64(0u64 as u64))), splat(1));
						v81 = any(&v69);
						if v81 {
							v84 = iee5ef26c938a1541(cx, fp.wrapping_add(13312), v69, v44, a2, a3);
							v86 = bsl_r(v69, and_r(v84, splat(1)), v80);
							v89 = v86;
							break 'b9;
						} else {
							v89 = v80;
							break 'b9;
						}
					}
					v91 = cne_r(v89, R([vdupq_n_u32(0); 1]));
					v92 = bic_r(v40, v91);
					v97 = bsl_w(v40, add64(v31, bsl_w(v92, cat_w(sub_r(v62, v61), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v31);
					if v41 {
						v99 = v25.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28, v29, v30, v31) = (v40, v63, v99, v60, v61, v62, v63, v64, v97);
						continue 'l1;
					} else {
						v34 = v97;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		return v34;
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie240806d4d228fe9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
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
		v45 = i6f4b73abca4242f9(cx, fp.wrapping_add(10240), v6, a0, v42, v44, 4u32);
		v46 = (v45 as u32);
		v48 = i6f4b73abca4242f9(cx, fp.wrapping_add(10240), v6, a0, v42, v44.wrapping_add(4u32), 4u32);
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
							v129 = i207757caffb87281(cx, fp.wrapping_add(10240), v63, a0, splat(v36 as u32), splat((((if any(&v126) { v113 } else { v123 }) as u32)) as u32), 2u32);
							v130 = lo::<1, 2>(v129);
							v132 = v130;
							break 'b26;
						}
					}
					v135 = v112.wrapping_add(2u64.wrapping_mul(((v115 as u64))));
					v137 = splat(if ((v135 < v113)) { u32::MAX } else { 0 });
					v138 = bic_r(v63, v137);
					v141 = i207757caffb87281(cx, fp.wrapping_add(10240), v63, a0, splat(v36 as u32), splat((((if any(&v138) { v113 } else { v135 }) as u32)) as u32), 2u32);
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
									v205 = i207757caffb87281(cx, fp.wrapping_add(10240), v194, a0, splat(v36 as u32), (lo::<1, 2>(bsl_w(v202, splat64(v113 as u64), v199))), 8u32);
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
							v176 = i207757caffb87281(cx, fp.wrapping_add(10240), v156, a0, splat(v36 as u32), splat((((if any(&v173) { v113 } else { v170 }) as u32)) as u32), 2u32);
							v179 = add64(splat64(v145 as u64), cat_w((lo::<1, 2>(v176)), R([vdupq_n_u32(0); 1])));
							v180 = cat_w(v157, R([vdupq_n_u32(0); 1]));
							v183 = add64(v179, mul64(v180, splat64(((v166 as u64)) as u64)));
							v185 = lt64(v183, splat64(v113 as u64));
							v186 = bic_r(v156, v185);
							v189 = i207757caffb87281(cx, fp.wrapping_add(10240), v156, a0, splat(v36 as u32), (lo::<1, 2>(bsl_w(v186, splat64(v113 as u64), v183))), 8u32);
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

/// `po_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie294d78a54d69334(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v23: R<1>;
	let mut v53: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v13 = ibbf11d4b8238f230(cx, fp.wrapping_add(12800), v3, a0, a1, splat(a2 as u32));
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), v13);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v32 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v28, splat64((0i64 as i64) as u64), o)); }
					v34 = lda_u64(a1, v28);
					v35 = add64(a1, splat64(72u64 as u64));
					v36 = lda_u64(a1, v28);
					v37 = i66dba723befe1af6(cx, fp.wrapping_add(25088), v28, a0, v36, v35, splat(a2 as u32));
					v38 = i8d6bb0f22ee2672e(cx, fp.wrapping_add(25088), v28, a0, v34, v35, v37, splat(v16 as u32), v32);
					v39 = ceq_r(v38, splat(1u32 as u32));
					v40 = v39;
					v41 = and_r(v28, v40);
					v42 = ld64n((fp as u64).wrapping_add(12032) as u64);
					v45 = and_r(v39, eq64(v42, a3));
					v46 = and_r(v28, v45);
					v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v17);
					v48 = orr_r(v18, v46);
					v49 = bic_r(v28, v48);
					v50 = any(&v49);
					if v50 {
						v53 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v49, v53, v47, v48);
						continue 'l1;
					} else {
						(v21, v22) = (v48, v47);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v22);
	}
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a937ca56949076(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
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
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2f659a6d610675c(cx: Cx) {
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
	i580bcd82ac49d6f0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie300ff9a27196c09(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v15 = 0u32;
		v20 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v20 > 15u32)) {
			v25 = 15u32;
			break 'b3;
		} else {
			v25 = v20;
			break 'b3;
		}
	}
	'b7: {
		v29 = i207757caffb87281(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v25)) as u32), a4), 1u32);
		v30 = lo::<1, 2>(v29);
		v32 = cne_r(v30, splat(255u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42) = (v33, v33, splat(v15 as u32));
			'l6: loop {
				v43 = any(&v40);
				if v43 {
					v45 = iota(cx.lid0 % 32);
					v46 = (words1(v45)[first(&v40) & 15] as u32);
					v48 = ceq_r(v45, splat(v46 as u32));
					v49 = and_r(v40, v48);
					v50 = (words1(a7)[first(&v49) & 15] as u32);
					v51 = if32dfa16fe6c2748(cx, fp.wrapping_add(3072), v49, a0, a1, a2, a6, v50);
					v52 = bsl_r(v49, splat(v51 as u32), v42);
					v53 = bic_r(v40, v49);
					(v40, v41, v42) = (v53, v49, v52);
					continue 'l6;
				} else {
					v55 = bsl_r(v33, v42, v30);
					v38 = v55;
					break 'b7;
				}
			}
		} else {
			v38 = v30;
			break 'b7;
		}
	}
	return v38;
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie319f9fccfae339a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie35e997a8aaf603c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = icf4e1a1928d3c175(cx, fp.wrapping_add(9216), v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = icf4e1a1928d3c175(cx, fp.wrapping_add(15872), v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = icf4e1a1928d3c175(cx, fp.wrapping_add(9216), v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie376d6404b5ebb6a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie38eb73ac310cdfe(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v7: R<1>;
	let mut v13: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v97: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v182: R<1>;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v178: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v126: bool;
	let mut v185: bool;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v187: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v121: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v190: R<2>;
	let mut v193: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v341: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v214: u32;
	let mut v221: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v173: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v223: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v373: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v388: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v275: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v262: R<1>;
	let mut v283: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v301: R<1>;
	let mut v306: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	'b4: {
		v7 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v27 = add64(a0, splat64(184u64 as u64));
		v28 = lda_u64(v27, v7);
		v29 = a1;
		v31 = sub64(v29, v28);
		v33 = lo::<1, 2>(({ let w0 = l64(v31); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
		v34 = add_r(v33, splat(40u32 as u32));
		v38 = lda_u32_o(add64(v28, cat_w(add_r(v34, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v39 = add_r(v33, splat(56u32 as u32));
		v43 = lda_u32_o(add64(v28, cat_w(add_r(v39, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v44 = add64(a0, splat64(340u64 as u64));
		v47 = cat_w(and_r(v34, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v50 = lda_u32_o(add64(v28, cat_w(v34, R([vdupq_n_u32(0); 1]))), v7);
		sta_u32(v44, v7, (lo::<1, 2>(add64(v47, mul64(sx64(v50), splat64((4i64 as i64) as u64))))));
		v57 = cne_r(v43, splat(0u32 as u32));
		v58 = and_r(v7, v57);
		v59 = any(&v58);
		if v59 {
			v63 = cat_w(and_r(v39, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v66 = lda_u32_o(add64(v28, cat_w(v39, R([vdupq_n_u32(0); 1]))), v58);
			v70 = lo::<1, 2>(add64(v63, mul64(sx64(v66), splat64((8i64 as i64) as u64))));
			(v95, v96) = (v58, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v97 = any(&v95);
					if v97 {
						'b14: {
							v99 = clt_r(v96, v43);
							v100 = v99;
							v101 = and_r(v95, v100);
							v102 = any(&v101);
							if v102 {
								v109 = lda_u64(add64(v28, cat_w(add_r(v70, mul_r(splat(8u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v101);
								v110 = i795e960e42ed77d2(cx, fp.wrapping_add(4608), v101, a0, 0u32);
								v112 = bsl_r(v101, lt64s(v109, v110), v99);
								v115 = v112;
								break 'b14;
							} else {
								v115 = v99;
								break 'b14;
							}
						}
						v116 = v115;
						v117 = and_r(v95, v116);
						v118 = any(&v117);
						if v118 {
							v121 = bsl_r(v117, add_r(v96, splat(1u32 as u32)), v96);
							(v95, v96) = (v117, v121);
							continue 'l3;
						} else {
							(v124, v125) = (v58, v96);
							break 'b11;
						}
					} else {
						(v124, v125) = (v58, v96);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v126 = any(&v124);
						if v126 {
							'b30: {
								v151 = clt_r(v125, v43);
								v152 = v151;
								v153 = and_r(v124, v152);
								v154 = any(&v153);
								if v154 {
									v161 = lda_u64(add64(v28, cat_w(add_r(v70, mul_r(splat(8u32 as u32), v125)), R([vdupq_n_u32(0); 1]))), v153);
									v162 = i795e960e42ed77d2(cx, fp.wrapping_add(4608), v153, a0, 0u32);
									v164 = bsl_r(v153, eq64(v161, v162), v151);
									v167 = v164;
									break 'b30;
								} else {
									v167 = v151;
									break 'b30;
								}
							}
							v168 = v167;
							v169 = and_r(v124, v168);
							v170 = any(&v169);
							if v170 {
								v173 = bsl_r(v169, add_r(v125, splat(1u32 as u32)), v125);
								(v124, v125) = (v169, v173);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v129 = cgt_r(v96, splat(0u32 as u32));
					v130 = bic_r(v58, v129);
					v134 = mul64(cat_w(bsl_r(v130, splat(0u32 as u32), sub_r(v96, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v136 = mul64(cat_w(v125, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v137 = cat_w(v38, R([vdupq_n_u32(0); 1]));
					v139 = lt64(v134, v137);
					v140 = bic_r(v58, v139);
					v143 = bsl_r(v58, bsl_r(v140, v38, (lo::<1, 2>(v134))), splat(0u32 as u32));
					v145 = lt64(v136, v137);
					v146 = bic_r(v58, v145);
					v149 = bsl_r(v58, bsl_r(v146, v38, (lo::<1, 2>(v136))), v38);
					(v73, v74) = (v149, v143);
					break 'b4;
				}
			}
		} else {
			(v73, v74) = (v38, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v76 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v7);
		v77 = add_r(v33, splat(72u32 as u32));
		v81 = lda_u32_o(add64(v28, cat_w(add_r(v77, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v82 = cne_r(v81, splat(0u32 as u32));
		v84 = and_r(v82, cle_r(v73, v81));
		v85 = v84;
		v86 = and_r(v7, v85);
		v87 = add64(a0, splat64(304u64 as u64));
		v88 = lda_u32(v87, v86);
		v91 = and_r(v84, cge_r(v88, v76));
		v92 = and_r(v7, v91);
		v93 = any(&v92);
		if v93 {
			(v182, v183, v184) = (v92, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v185 = any(&v182);
					if v185 {
						v202 = clt_r(splat(v183 as u32), v76);
						v203 = and_r(v182, v202);
						v204 = any(&v203);
						if v204 {
							v207 = i795e960e42ed77d2(cx, fp.wrapping_add(4608), v203, a0, v183);
							v211 = bsl_w(v203, mul64(eor_r(v184, v207), splat64(15485907386658061715u64 as u64)), v184);
							if v204 {
								v214 = v183.wrapping_add(1u32);
								(v182, v183, v184) = (v203, v214, v211);
								continue 'l12;
							} else {
								v187 = v211;
								break 'b28;
							}
						} else {
							v187 = v184;
							break 'b28;
						}
					} else {
						v187 = v184;
						break 'b28;
					}
				}
				v190 = cat_w(and_r(v77, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v193 = lda_u32_o(add64(v28, cat_w(v77, R([vdupq_n_u32(0); 1]))), v92);
				v197 = lo::<1, 2>(add64(v190, mul64(sx64(v193), splat64((1i64 as i64) as u64))));
				v199 = lo::<1, 2>(shr64(v187, (56u64 as u32) % 64));
				(v217, v218, v219, v220) = (v92, v74, v73, v13);
				'l33: loop {
					'b45: {
						v221 = any(&v217);
						if v221 {
							v226 = clt_r(v218, v73);
							v227 = and_r(v217, v226);
							v228 = any(&v227);
							if v228 {
								'b55: {
									v234 = lda_u8(add64(v28, cat_w(add_r(v197, v218), R([vdupq_n_u32(0); 1]))), v227);
									v236 = ceq_r(v234, v199);
									v237 = v236;
									v238 = and_r(v227, v237);
									v239 = any(&v238);
									if v239 {
										v242 = lda_u64(v27, v238);
										v243 = lda_u32(v44, v238);
										v248 = lda_u32(add64(v242, cat_w(add_r(v243, mul_r(splat(4u32 as u32), v218)), R([vdupq_n_u32(0); 1]))), v238);
										v249 = ica9a30513260645a(cx, fp.wrapping_add(6144), v238, a0, v27, v248, v76);
										v251 = bsl_r(v238, ceq_r(v249, splat((0i64 as i32) as u32)), v236);
										v254 = v251;
										break 'b55;
									} else {
										v254 = v236;
										break 'b55;
									}
								}
								v255 = v254;
								v256 = and_r(v227, v255);
								v257 = bsl_r(v256, v218, v219);
								v258 = orr_r(v220, v256);
								v259 = bic_r(v227, v258);
								v260 = any(&v259);
								if v260 {
									v262 = add_r(v218, splat(1u32 as u32));
									(v217, v218, v219, v220) = (v259, v262, v257, v258);
									continue 'l33;
								} else {
									v223 = v257;
									break 'b45;
								}
							} else {
								v223 = v219;
								break 'b45;
							}
						} else {
							v223 = v219;
							break 'b45;
						}
					}
					if v93 {
						'b62: {
							v266 = clt_r(v223, v73);
							v267 = and_r(v92, v266);
							v268 = any(&v267);
							if v268 {
								v271 = add_r(v223, splat(1u32 as u32));
								v272 = bsl_r(v267, v271, v223);
								(v281, v282) = (v267, v272);
								'l61: loop {
									'b69: {
										v283 = any(&v281);
										if v283 {
											v285 = clt_r(v282, v73);
											v286 = v285;
											v287 = and_r(v281, v286);
											v291 = lda_u8(add64(v28, cat_w(add_r(v197, v282), R([vdupq_n_u32(0); 1]))), v287);
											v295 = and_r(v285, ceq_r(v291, v199));
											v296 = and_r(v281, v295);
											v297 = any(&v296);
											if v297 {
												v301 = bsl_r(v296, add_r(v282, splat(1u32 as u32)), v282);
												(v281, v282) = (v296, v301);
												continue 'l61;
											} else {
												(v304, v305) = (v267, v282);
												break 'b69;
											}
										} else {
											(v304, v305) = (v267, v282);
											break 'b69;
										}
									}
									'l69: loop {
										v306 = any(&v304);
										if v306 {
											'b74: {
												v308 = cgt_r(v305, v271);
												v309 = v308;
												v310 = and_r(v304, v309);
												v311 = any(&v310);
												if v311 {
													v314 = sub_r(v305, splat(1u32 as u32));
													v315 = lda_u64(v27, v310);
													v316 = lda_u32(v44, v310);
													v321 = lda_u32(add64(v315, cat_w(add_r(v316, mul_r(splat(4u32 as u32), v314)), R([vdupq_n_u32(0); 1]))), v310);
													v322 = ica9a30513260645a(cx, fp.wrapping_add(6144), v310, a0, v27, v321, v76);
													v324 = bsl_r(v310, cne_r(v322, splat((0i64 as i32) as u32)), v308);
													v327 = v324;
													break 'b74;
												} else {
													v327 = v308;
													break 'b74;
												}
											}
											v328 = v327;
											v329 = and_r(v304, v328);
											v330 = any(&v329);
											if v330 {
												v333 = bsl_r(v329, sub_r(v305, splat(1u32 as u32)), v305);
												(v304, v305) = (v329, v333);
												continue 'l69;
											} else {
												v275 = v305;
												break 'b62;
											}
										} else {
											v275 = v305;
											break 'b62;
										}
									}
								}
							} else {
								v275 = v223;
								break 'b62;
							}
						}
						sta_u32(add64(a0, splat64(328u64 as u64)), v92, v223);
						sta_u32(add64(a0, splat64(332u64 as u64)), v92, v275);
						v178 = v92;
						break 'b13;
					} else {
						v178 = v13;
						break 'b13;
					}
				}
			}
		} else {
			v178 = v13;
			break 'b13;
		}
	}
	v179 = bic_r(v7, v178);
	v180 = any(&v179);
	if v180 {
		(v338, v339, v340) = (v179, v74, v73);
		'l29: loop {
			'b42: {
				v341 = any(&v338);
				if v341 {
					v344 = clt_r(v339, v340);
					v345 = and_r(v338, v344);
					v346 = any(&v345);
					if v346 {
						v351 = add_r(v339, R([{ let r = 0usize; vshlq_u32(sub_r(v340, v339).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
						v352 = lda_u32(v87, v345);
						v353 = lda_u64(v27, v345);
						v354 = lda_u32(v44, v345);
						v359 = lda_u32(add64(v353, cat_w(add_r(v354, mul_r(splat(4u32 as u32), v351)), R([vdupq_n_u32(0); 1]))), v345);
						v360 = ica9a30513260645a(cx, fp.wrapping_add(6144), v345, a0, v27, v359, v352);
						v362 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v360.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
						v363 = and_r(v345, v362);
						v364 = bic_r(v345, v362);
						v366 = bsl_r(v363, add_r(v351, splat(1u32 as u32)), v339);
						v367 = bsl_r(v364, v351, v340);
						v368 = bic_r(v345, v178);
						(v338, v339, v340) = (v368, v366, v367);
						continue 'l29;
					} else {
						(v371, v372) = (v179, v339);
						break 'b42;
					}
				} else {
					(v371, v372) = (v179, v339);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v373 = any(&v371);
					if v373 {
						'b58: {
							v380 = clt_r(v372, v38);
							v381 = v380;
							v382 = and_r(v371, v381);
							v383 = any(&v382);
							if v383 {
								v386 = lda_u32(v87, v382);
								v387 = lda_u64(v27, v382);
								v388 = lda_u32(v44, v382);
								v393 = lda_u32(add64(v387, cat_w(add_r(v388, mul_r(splat(4u32 as u32), v372)), R([vdupq_n_u32(0); 1]))), v382);
								v394 = ica9a30513260645a(cx, fp.wrapping_add(6144), v382, a0, v27, v393, v386);
								v396 = bsl_r(v382, ceq_r(v394, splat((0i64 as i32) as u32)), v380);
								v399 = v396;
								break 'b58;
							} else {
								v399 = v380;
								break 'b58;
							}
						}
						v400 = v399;
						v401 = and_r(v371, v400);
						v402 = any(&v401);
						if v402 {
							v405 = bsl_r(v401, add_r(v372, splat(1u32 as u32)), v372);
							v406 = bic_r(v401, v178);
							(v371, v372) = (v406, v405);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				sta_u32(add64(a0, splat64(328u64 as u64)), v179, v339);
				sta_u32(add64(a0, splat64(332u64 as u64)), v179, v372);
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie39f11e3b1e57522(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ldg_u32_o((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = i98a2571026eb9145(cx, fp.wrapping_add(10240), v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ldg_u32_o((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 1]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ldg_u32_o((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3ad54ed04eb4936(cx: Cx) {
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
	i536df19e18d591ab(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3d6360d3941fab9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v21: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v175: bool;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v107: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v208: bool;
	let mut v408: R<2>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v147: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v251: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v162: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v293: R<1>;
	let mut v264: R<2>;
	let mut v266: R<1>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v262: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v343: R<1>;
	let mut v349: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v379: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<2>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v394: R<1>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v21 = 0u32;
	(v33, v34, v35) = (v2, v4, splat(v21 as u32));
	'l1: loop {
		(v37, v38, v39, v40) = (v33, v4, v34, v35);
		'l2: loop {
			'b7: {
				v41 = any(&v37);
				if v41 {
					v47 = lda_u32(add64(a0, splat64(320u64 as u64)), v37);
					v48 = ceq_r(v47, splat(3u32 as u32));
					v49 = v48;
					v50 = and_r(v37, v49);
					v51 = add64(a0, splat64(328u64 as u64));
					v52 = lda_u32(v51, v50);
					v55 = and_r(v48, cne_r(v52, splat(0u32 as u32)));
					v56 = and_r(v37, v55);
					v57 = any(&v56);
					if v57 {
						'b12: {
							v60 = add64(a0, splat64(332u64 as u64));
							v61 = lda_u32(v60, v56);
							v63 = ceq_r(v61, splat(0u32 as u32));
							v64 = and_r(v56, v63);
							v65 = any(&v64);
							if v65 {
								sta_u32(v51, v64, splat(0u32 as u32));
								v69 = orr_r(v38, v64);
								v72 = v69;
								break 'b12;
							} else {
								v72 = v38;
								break 'b12;
							}
						}
						'b23: {
							v73 = bic_r(v56, v72);
							v74 = bic_r(v73, v39);
							v75 = any(&v74);
							if v75 {
								'b27: {
									v77 = lda_u32(v60, v74);
									sta_u32(v60, v74, sub_r(v77, splat(1u32 as u32)));
									v80 = lda_u32(v51, v74);
									v81 = sub_r(v80, splat(1u32 as u32));
									v82 = add64(a0, splat64(184u64 as u64));
									v84 = lda_u32(add64(v82, splat64(44u64 as u64)), v74);
									v85 = add_r(v84, v81);
									v86 = lda_u64(v82, v74);
									v88 = lda_u64(add64(a0, splat64(352u64 as u64)), v74);
									v94 = lda_u32(add64(v86, add64(v88, mul64(splat64(4u64 as u64), cat_w(v81, R([vdupq_n_u32(0); 1]))))), v74);
									sta_u32(v51, v74, v94);
									v97 = lda_u32(add64(a0, splat64(304u64 as u64)), v74);
									v98 = ica9a30513260645a(cx, fp.wrapping_add(1536), v74, a0, v82, v85, v97);
									v99 = cne_r(v98, splat((0i64 as i32) as u32));
									v100 = v99;
									v101 = bic_r(v74, v100);
									v102 = any(&v101);
									if v102 {
										v109 = i3478101ac59c0221(cx, fp.wrapping_add(1536), v101, a0, v82, v85);
										v110 = bsl_r(v101, v109, v99);
										v113 = v110;
										break 'b27;
									} else {
										v113 = v99;
										break 'b27;
									}
								}
								v114 = v113;
								v115 = and_r(v74, v114);
								v116 = bic_r(v74, v72);
								v117 = bic_r(v116, v115);
								v118 = bic_r(v117, v39);
								v119 = any(&v118);
								if v119 {
									'b45: {
										v122 = lda_u32(add64(a0, splat64(308u64 as u64)), v118);
										v124 = lda_u32(add64(a0, splat64(312u64 as u64)), v118);
										v125 = i75ced02b04688336(cx, fp.wrapping_add(1536), v118, a0, v122, v124, v82, v85);
										v126 = v125;
										v127 = and_r(v118, v126);
										v128 = any(&v127);
										if v128 {
											'b50: {
												v132 = lda_u64(add64(v82, splat64(72u64 as u64)), v127);
												v134 = ne64(v132, splat64(0u64 as u64));
												v135 = and_r(v127, v134);
												v136 = any(&v135);
												if v136 {
													{ let mut b = bits(&v135); if b != 0 { let a = l64(add64(v132, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b50;
												} else {
													break 'b50;
												}
											}
											v150 = bsl_r(v127, v85, v40);
											v151 = orr_r(v39, v127);
											(v139, v140) = (v151, v150);
											break 'b45;
										} else {
											(v139, v140) = (v39, v40);
											break 'b45;
										}
									}
									v141 = bic_r(v118, v72);
									v142 = bic_r(v141, v115);
									v143 = bic_r(v142, v139);
									v144 = any(&v143);
									if v144 {
										v154 = lda_u64(add64(v82, splat64(72u64 as u64)), v143);
										v156 = ne64(v154, splat64(0u64 as u64));
										v157 = and_r(v143, v156);
										v158 = any(&v157);
										if v158 {
											{ let mut b = bits(&v157); if b != 0 { let a = l64(add64(v154, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
											(v105, v106) = (v139, v140);
											break 'b23;
										} else {
											(v105, v106) = (v139, v140);
											break 'b23;
										}
									} else {
										(v105, v106) = (v139, v140);
										break 'b23;
									}
								} else {
									(v105, v106) = (v39, v40);
									break 'b23;
								}
							} else {
								(v105, v106) = (v39, v40);
								break 'b23;
							}
						}
						v107 = bic_r(v73, v105);
						(v37, v38, v39, v40) = (v107, v72, v105, v106);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b14: {
				v43 = bic_r(v33, v39);
				v44 = any(&v43);
				if v44 {
					(v172, v173, v174) = (v43, v39, v40);
					'l13: loop {
						'b26: {
							v175 = any(&v172);
							if v175 {
								v180 = add64(a0, splat64(328u64 as u64));
								v181 = lda_u32(v180, v172);
								v182 = add64(a0, splat64(332u64 as u64));
								v183 = lda_u32(v182, v172);
								v185 = clt_r(v181, v183);
								v186 = and_r(v172, v185);
								v187 = any(&v186);
								if v187 {
									'b34: {
										v190 = add64(a0, splat64(320u64 as u64));
										v191 = lda_u32(v190, v186);
										v193 = ceq_r(v191, splat(1u32 as u32));
										v194 = and_r(v186, v193);
										v195 = bic_r(v186, v193);
										v196 = any(&v194);
										if v196 {
											v200 = lda_u64(add64(a0, splat64(184u64 as u64)), v194);
											v202 = lda_u32(add64(a0, splat64(324u64 as u64)), v194);
											v203 = lda_u32(v180, v194);
											v204 = ibf807c0611de5ad9(cx, fp.wrapping_add(1536), v194, v200, 0u32, v202, v203);
											v207 = v204;
											break 'b34;
										} else {
											v207 = splat(v21 as u32);
											break 'b34;
										}
									}
									'b48: {
										v208 = any(&v195);
										if v208 {
											'b53: {
												v210 = lda_u32(v190, v195);
												v212 = ceq_r(v210, splat(4u32 as u32));
												v213 = and_r(v195, v212);
												v214 = bic_r(v195, v212);
												v215 = any(&v213);
												if v215 {
													v238 = lda_u32(v180, v213);
													v240 = lda_u64(add64(a0, splat64(184u64 as u64)), v213);
													v242 = lda_u32(add64(a0, splat64(340u64 as u64)), v213);
													v247 = lda_u32(add64(v240, cat_w(add_r(v242, mul_r(splat(4u32 as u32), v238)), R([vdupq_n_u32(0); 1]))), v213);
													v250 = v247;
													break 'b53;
												} else {
													v250 = splat(v21 as u32);
													break 'b53;
												}
											}
											'b67: {
												v251 = any(&v214);
												if v251 {
													'b69: {
														v253 = lda_u32(v190, v214);
														v255 = ceq_r(v253, splat(5u32 as u32));
														v256 = and_r(v214, v255);
														v257 = bic_r(v214, v255);
														v258 = any(&v256);
														if v258 {
															v264 = add64(a0, splat64(184u64 as u64));
															v266 = lda_u32(add64(v264, splat64(44u64 as u64)), v256);
															v268 = lda_u64(add64(v264, splat64(32u64 as u64)), v256);
															v270 = lda_u32(add64(a0, splat64(340u64 as u64)), v256);
															v272 = add64(v268, cat_w(v270, R([vdupq_n_u32(0); 1])));
															v273 = lda_u32(v180, v256);
															v274 = ia7ab38243df16783(cx, fp.wrapping_add(1536), v256, v272, v273);
															v276 = add_r(v266, (lo::<1, 2>(v274)));
															v279 = v276;
															break 'b69;
														} else {
															v279 = splat(v21 as u32);
															break 'b69;
														}
													}
													v280 = lda_u32(v180, v257);
													v282 = bsl_r(v214, bsl_r(v257, v280, v279), v250);
													v261 = v282;
													break 'b67;
												} else {
													v261 = v250;
													break 'b67;
												}
											}
											v262 = bsl_r(v195, v261, v207);
											v218 = v262;
											break 'b48;
										} else {
											v218 = v207;
											break 'b48;
										}
									}
									'b64: {
										v219 = lda_u32(v180, v186);
										sta_u32(v180, v186, add_r(v219, splat(1u32 as u32)));
										v222 = add64(a0, splat64(184u64 as u64));
										v224 = lda_u32(add64(v222, splat64(44u64 as u64)), v186);
										v225 = clt_r(v218, v224);
										v226 = v225;
										v227 = bic_r(v186, v226);
										v229 = lda_u32(add64(v222, splat64(48u64 as u64)), v227);
										v232 = orr_r(v225, cge_r(v218, v229));
										v233 = and_r(v186, v232);
										v234 = bic_r(v186, v233);
										v235 = bic_r(v234, v173);
										v236 = any(&v235);
										if v236 {
											'b68: {
												v284 = lda_u32(v190, v235);
												v285 = ceq_r(v284, splat(0u32 as u32));
												v286 = v285;
												v287 = and_r(v235, v286);
												v288 = any(&v287);
												if v288 {
													v296 = lda_u32(add64(a0, splat64(336u64 as u64)), v287);
													v297 = ica9a30513260645a(cx, fp.wrapping_add(1536), v287, a0, v222, v218, v296);
													v299 = bsl_r(v287, cne_r(v297, splat((0i64 as i32) as u32)), v285);
													v302 = v299;
													break 'b68;
												} else {
													v302 = v285;
													break 'b68;
												}
											}
											'b72: {
												v303 = v302;
												v304 = and_r(v235, v303);
												v305 = any(&v304);
												if v305 {
													v307 = lda_u32(v182, v304);
													sta_u32(v180, v304, v307);
													v309 = orr_r(v233, v304);
													v312 = v309;
													break 'b72;
												} else {
													v312 = v233;
													break 'b72;
												}
											}
											v313 = bic_r(v235, v312);
											v314 = bic_r(v313, v173);
											v315 = any(&v314);
											if v315 {
												'b77: {
													v318 = lda_u32(add64(a0, splat64(304u64 as u64)), v314);
													v319 = ica9a30513260645a(cx, fp.wrapping_add(1536), v314, a0, v222, v218, v318);
													v320 = cne_r(v319, splat((0i64 as i32) as u32));
													v321 = v320;
													v322 = bic_r(v314, v321);
													v323 = any(&v322);
													if v323 {
														v326 = i3478101ac59c0221(cx, fp.wrapping_add(1536), v322, a0, v222, v218);
														v327 = bsl_r(v322, v326, v320);
														v330 = v327;
														break 'b77;
													} else {
														v330 = v320;
														break 'b77;
													}
												}
												'b82: {
													v331 = v330;
													v332 = and_r(v314, v331);
													v333 = any(&v332);
													if v333 {
														'b83: {
															v336 = lda_u64(add64(v222, splat64(72u64 as u64)), v332);
															v338 = ne64(v336, splat64(0u64 as u64));
															v339 = and_r(v332, v338);
															v340 = any(&v339);
															if v340 {
																{ let mut b = bits(&v339); if b != 0 { let a = l64(add64(v336, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																break 'b83;
															} else {
																break 'b83;
															}
														}
														v352 = orr_r(v312, v332);
														v343 = v352;
														break 'b82;
													} else {
														v343 = v312;
														break 'b82;
													}
												}
												v344 = bic_r(v314, v343);
												v345 = bic_r(v344, v173);
												v346 = any(&v345);
												if v346 {
													'b90: {
														v355 = lda_u32(add64(a0, splat64(308u64 as u64)), v345);
														v357 = lda_u32(add64(a0, splat64(312u64 as u64)), v345);
														v358 = i75ced02b04688336(cx, fp.wrapping_add(1536), v345, a0, v355, v357, v222, v218);
														v359 = v358;
														v360 = and_r(v345, v359);
														v361 = any(&v360);
														if v361 {
															'b91: {
																v365 = lda_u64(add64(v222, splat64(72u64 as u64)), v360);
																v367 = ne64(v365, splat64(0u64 as u64));
																v368 = and_r(v360, v367);
																v369 = any(&v368);
																if v369 {
																	{ let mut b = bits(&v368); if b != 0 { let a = l64(add64(v365, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	break 'b91;
																} else {
																	break 'b91;
																}
															}
															v382 = bsl_r(v360, v218, v174);
															v383 = orr_r(v173, v360);
															(v372, v373) = (v383, v382);
															break 'b90;
														} else {
															(v372, v373) = (v173, v174);
															break 'b90;
														}
													}
													v374 = bic_r(v345, v343);
													v375 = bic_r(v374, v372);
													v376 = any(&v375);
													if v376 {
														v386 = lda_u64(add64(v222, splat64(72u64 as u64)), v375);
														v388 = ne64(v386, splat64(0u64 as u64));
														v389 = and_r(v375, v388);
														v390 = any(&v389);
														if v390 {
															{ let mut b = bits(&v389); if b != 0 { let a = l64(add64(v386, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
															(v291, v292) = (v372, v373);
															break 'b64;
														} else {
															(v291, v292) = (v372, v373);
															break 'b64;
														}
													} else {
														(v291, v292) = (v372, v373);
														break 'b64;
													}
												} else {
													(v291, v292) = (v173, v174);
													break 'b64;
												}
											} else {
												(v291, v292) = (v173, v174);
												break 'b64;
											}
										} else {
											(v291, v292) = (v173, v174);
											break 'b64;
										}
									}
									v293 = bic_r(v186, v291);
									(v172, v173, v174) = (v293, v291, v292);
									continue 'l13;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v177 = bic_r(v43, v173);
						v178 = any(&v177);
						if v178 {
							v397 = add64(a0, splat64(316u64 as u64));
							v398 = lda_u32(v397, v177);
							v400 = ceq_r(v398, splat(4294967295u32 as u32));
							v401 = and_r(v177, v400);
							v402 = bsl_r(v401, splat(4294967295u32 as u32), v174);
							v403 = orr_r(v173, v401);
							v404 = bic_r(v177, v403);
							v405 = any(&v404);
							if v405 {
								'b49: {
									v408 = add64(a0, splat64(344u64 as u64));
									v409 = lda_u32(v408, v404);
									v411 = ceq_r(v409, splat(0u32 as u32));
									v412 = and_r(v404, v411);
									v413 = any(&v412);
									if v413 {
										sta_u32(v397, v412, splat(4294967295u32 as u32));
										v417 = bsl_r(v412, splat(4294967295u32 as u32), v402);
										v418 = orr_r(v403, v412);
										(v421, v422) = (v418, v417);
										break 'b49;
									} else {
										(v421, v422) = (v403, v402);
										break 'b49;
									}
								}
								v423 = bic_r(v404, v421);
								v424 = any(&v423);
								if v424 {
									v426 = lda_u32(v408, v423);
									sta_u32(v408, v423, sub_r(v426, splat(1u32 as u32)));
									v429 = lda_u32(v397, v423);
									i968e3748564db05d(cx, fp.wrapping_add(1536), v423, a0, v429);
									(v167, v168) = (v421, v422);
									break 'b14;
								} else {
									(v167, v168) = (v421, v422);
									break 'b14;
								}
							} else {
								(v167, v168) = (v403, v402);
								break 'b14;
							}
						} else {
							(v167, v168) = (v173, v174);
							break 'b14;
						}
					}
				} else {
					(v167, v168) = (v39, v40);
					break 'b14;
				}
			}
			v169 = bic_r(v33, v167);
			v170 = any(&v169);
			if v170 {
				(v33, v34, v35) = (v169, v167, v168);
				continue 'l1;
			} else {
				return v168;
			}
		}
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3dd8e66121c7dc8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = idd24de89a12137f3(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i86abcf1cf6c21ebd(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie411dcbc65166e26(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v35: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v86: R<1>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v93: u64;
	let mut v89: R<2>;
	let mut v107: u32;
	'b5: {
		v4 = k;
		v17 = i9f7c4de7e6e2c6ef(cx, fp.wrapping_add(8192), v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(4u64.wrapping_mul(((v38 as u64)))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = i00f50b8c2e14a831(cx, fp.wrapping_add(8192), v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = ie68c4c765a5a1558(cx, fp.wrapping_add(8192), v53, a0, a1, a2, v88);
										i0367761b1be4bb80(cx, fp.wrapping_add(8192), v53, a5, a6, v88, v89);
										if v54 {
											v107 = v88.wrapping_add(1u32);
											if v54 {
												if ((v107 < a4)) {
													v88 = v107;
													continue 'l30;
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
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v93 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						sta_u32_o(add64(splat64(a5 as u64), add64(splat64(v93 as u64), mul64(splat64(4u64 as u64), cat_w(a6, R([vdupq_n_u32(0); 1]))))), v53, splat((-1i64 as i32) as u32));
						ifcc0439119570cb0(cx, fp.wrapping_add(9728), v53, a5, a6, (-1i64 as i32));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie437b9036db1dc1b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v7: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v137: u32;
	let mut v195: u32;
	let mut v185: u32;
	let mut v151: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v182: u32;
	let mut v187: u32;
	let mut v192: bool;
	let mut v183: u32;
	let mut v173: u32;
	let mut v209: u32;
	let mut v210: u64;
	let mut v176: u32;
	let mut v224: u32;
	let mut v217: u32;
	let mut v230: u32;
	v7 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(22528), v7);
	v60 = (fp as u64).wrapping_add(39424);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = if762121b01fc084b(cx, fp.wrapping_add(22528), v7, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = id2ad57e00e046617(cx, fp.wrapping_add(22528), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v7, v104);
			v106 = bic_r(v7, v105);
			v107 = any(&v106);
			if v107 {
				v110 = cne_r(v97, splat(0u32 as u32));
				v111 = and_r(v106, v110);
				v112 = orr_r(v105, v111);
				v113 = bic_r(v106, v112);
				v114 = any(&v113);
				if v114 {
					'b16: {
						v118 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(22528), v113, v57, v118);
						v121 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v122 = icf4e1a1928d3c175(cx, fp.wrapping_add(22528), v113, v57, v121);
						v123 = (((v74 as u64)) as *const u32).read_unaligned();
						if v114 {
							v144 = v119.wrapping_add(320u64);
							v145 = (((v144 as u64)) as *const u32).read_unaligned();
							if ((0u32 < v145)) {
								(v126, v127, v128) = (0u32, 0u32, 0u32);
								'l17: loop {
									'b27: {
										v129 = v119.wrapping_add(324u64);
										v130 = (((v129 as u64)) as *const u32).read_unaligned();
										v137 = (((v119.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v130.wrapping_mul(v126).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v137.wrapping_shr(28u32 as u32) == 6u32)) {
											v151 = (((v129 as u64)) as *const u32).read_unaligned();
											v158 = (((v119.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v151.wrapping_mul(v126).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v159 = i4445c39fcefbe17c(cx, fp.wrapping_add(22528), v113, v122, v158, v123);
											v163 = (((v122.wrapping_add(((v159.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v164 = v127.wrapping_add(1u32);
											if ((v163 > v128)) {
												(v168, v169) = (v164, v163);
												break 'b27;
											} else {
												(v168, v169) = (v164, v128);
												break 'b27;
											}
										} else {
											(v168, v169) = (v127, v128);
											break 'b27;
										}
									}
									if v114 {
										v173 = v126.wrapping_add(1u32);
										if v114 {
											v176 = (((v144 as u64)) as *const u32).read_unaligned();
											if ((v173 < v176)) {
												(v126, v127, v128) = (v173, v168, v169);
												continue 'l17;
											} else {
												(v141, v142) = (v168, v169);
												break 'b16;
											}
										} else {
											(v141, v142) = (v168, v169);
											break 'b16;
										}
									} else {
										(v141, v142) = (v168, v169);
										break 'b16;
									}
								}
							} else {
								(v141, v142) = (0u32, 0u32);
								break 'b16;
							}
						} else {
							(v141, v142) = (0u32, 0u32);
							break 'b16;
						}
					}
					'b24: {
						if v114 {
							v195 = 2u32.wrapping_mul(v141);
							if ((16u32 < v195)) {
								v182 = 16u32;
								'l28: loop {
									v183 = v182.wrapping_mul(2u32);
									if v114 {
										if ((v183 < v195)) {
											v182 = v183;
											continue 'l28;
										} else {
											v185 = v183;
											break 'b24;
										}
									} else {
										v185 = v183;
										break 'b24;
									}
								}
							} else {
								v185 = 16u32;
								break 'b24;
							}
						} else {
							v185 = 16u32;
							break 'b24;
						}
					}
					v187 = 384u32.wrapping_add(16u32.wrapping_mul(v185));
					v192 = i413b360c1f28e939(cx, fp.wrapping_add(22528), v113, v82, 4u32, ((v187.wrapping_add(8u32.wrapping_mul(v142).wrapping_mul(v185)) as u64)));
					if ((!v192)) {
						return ;
					} else {
						if v114 {
							v209 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v210 = icf4e1a1928d3c175(cx, fp.wrapping_add(22528), v113, v57, v209);
							(((v210.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v185);
							(((v210.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v142);
							if v114 {
								v224 = 4u32.wrapping_mul(v185);
								if ((0u32 < v224)) {
									v217 = 0u32;
									'l47: loop {
										(((v210.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v217)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v114 {
											v230 = v217.wrapping_add(1u32);
											if v114 {
												if ((v230 < v224)) {
													v217 = v230;
													continue 'l47;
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
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4410261397c69ff(cx: Cx) {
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
	i558bef88de38d95a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4880cb8df969d2f(cx: Cx) {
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
	ib2953aeafbe1c0fe(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4a404357e2c7cfd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i25b1042750c8b297(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i5b9cd58f6a59971d(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4d31a08c898935b(cx: Cx) {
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
	ic2850b19ed1fc0bb(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4dbd04d72b851c2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

