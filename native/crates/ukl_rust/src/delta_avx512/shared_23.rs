//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_index_for`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fd51acd4af05c4b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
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

/// `cache_index_room`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i502cb522647f96a2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50344ae7137066ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: bool;
	let mut v23: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = ibd4644a7e876166f(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				'b7: {
					v25 = (v19 < a3);
					if v25 {
						v29 = bsl_r(v18, cne_r(v20, splat(4294967295u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						v32 = v29;
						break 'b7;
					} else {
						v32 = splat(if v25 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v33 = v32;
				v34 = and_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v37 = i13f4098c0e7fe519(cx, fp.wrapping_add(16384), v34, a0, splat(v15 as u32), v20, splat(2u32 as u32));
					v38 = i13f4098c0e7fe519(cx, fp.wrapping_add(16384), v34, a0, splat(v15 as u32), v20, splat(3u32 as u32));
					v39 = i969e0dd396ee72ab(cx, fp.wrapping_add(8704), v34, a0, a1, a2, false, v37, v38);
					v40 = bsl_r(v34, v39, v20);
					if v35 {
						v43 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v34, v43, v40);
						continue 'l1;
					} else {
						v23 = v40;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5075f3c7928d2853(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: u64) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v248: u64;
	let mut v110: R<2>;
	let mut v249: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v250: u64;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v192: R<1>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v251: u64;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v229: R<1>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	'b3: {
		v2 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v25 = fla((fp as u64).wrapping_add(9472), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 48)) as *mut u8);
		v27 = fla((fp as u64).wrapping_add(9480), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
		v29 = fla((fp as u64).wrapping_add(9488), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
		v31 = fla((fp as u64).wrapping_add(9496), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9496)).wrapping_add(j as u64 * 48)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(9504), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9504)).wrapping_add(j as u64 * 48)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(9512), 48);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
		v37 = fla((fp as u64).wrapping_add(9516), 48);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
		v39 = iba7adbe492291922(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v40 = fla((fp as u64).wrapping_add(11264), 4);
		v41 = ic8110a6faa0a88f0(cx, fp.wrapping_add(15872), v2, a0, a1, a2, a3, v40);
		v42 = add64(a1, splat64(16u64 as u64));
		v43 = lda_u64(v42, v2);
		v44 = add64(a1, splat64(56u64 as u64));
		v45 = lda_u32(v44, v2);
		v46 = add_r(v45, splat(1448u32 as u32));
		v51 = lda_u32_o(add64(v43, cat_w(add_r(v46, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v2);
		v52 = ceq_r(v51, v41);
		v53 = lda_u64(v42, v2);
		v54 = lda_u32(v44, v2);
		v55 = add_r(v54, splat(936u32 as u32));
		v60 = lda_u64_o(add64(v53, cat_w(add_r(v55, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v2);
		v61 = i1fb6bcd0c30dc61d(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v62 = ceq_r(v61, R([vdupq_n_u32(0); 1]));
		v63 = v62;
		v64 = and_r(v2, v63);
		v65 = any(&v64);
		if v65 {
			v67 = lda_u64(a1, v64);
			v69 = lda_u32(add64(a0, splat64(180u64 as u64)), v64);
			v71 = lda_u64(add64(a1, splat64(24u64 as u64)), v64);
			v73 = lda_u64(add64(a1, splat64(32u64 as u64)), v64);
			v74 = i1e16f8aef2f9167b(cx, fp.wrapping_add(25600), v64, a0, v71, v73, a2);
			v75 = i3ac9682f227bf7b3(cx, fp.wrapping_add(25600), v64, a0, v69, v74, splat(4u32 as u32));
			v76 = i4a8d23049f5ffe3f(cx, fp.wrapping_add(15872), v64, v67, v75);
			v77 = bsl_r(v64, v76, v62);
			v80 = v77;
			break 'b3;
		} else {
			v80 = v62;
			break 'b3;
		}
	}
	'b6: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			stj_u32(v82, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
			v86 = v52;
			v87 = and_r(v82, v86);
			v88 = bic_r(v82, v86);
			v90 = lt64(v60, splat64(65536u64 as u64));
			v91 = bic_r(v87, v90);
			stj_u64(v82, bsl_w(v88, splat64(65536u64 as u64), bsl_w(v91, splat64(65536u64 as u64), v60)), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
			stj_u32(v82, orr_r(bsl_r(v88, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
			v98 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			stj_u64(v82, v98, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
			v100 = fla((fp as u64).wrapping_add(14336), 48);
			cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v82, 48);
			v105 = v82;
			break 'b6;
		} else {
			v105 = v15;
			break 'b6;
		}
	}
	v106 = bic_r(v2, v105);
	v107 = any(&v106);
	if v107 {
		'b11: {
			v109 = fla((fp as u64).wrapping_add(12544), 4);
			v248 = (fp as u64).wrapping_add(12544);
			v110 = fla((fp as u64).wrapping_add(12800), 4);
			v249 = (fp as u64).wrapping_add(12800);
			v111 = i2a62bb063b203967(cx, fp.wrapping_add(15872), v106, a0, a1, a2, v248, v249);
			v112 = ceq_r(v111, splat(4294967295u32 as u32));
			v113 = v112;
			v114 = and_r(v106, v113);
			v115 = any(&v114);
			if v115 {
				v118 = lda_u64(a1, v114);
				v120 = lda_u32(add64(a0, splat64(180u64 as u64)), v114);
				v122 = lda_u64(add64(a1, splat64(24u64 as u64)), v114);
				v124 = lda_u64(add64(a1, splat64(32u64 as u64)), v114);
				v125 = i1e16f8aef2f9167b(cx, fp.wrapping_add(25600), v114, a0, v122, v124, a2);
				v126 = i3ac9682f227bf7b3(cx, fp.wrapping_add(25600), v114, a0, v120, v125, splat(5u32 as u32));
				v127 = iba7adbe492291922(cx, fp.wrapping_add(15872), v114, a0, a1, a2);
				v128 = ifeb2060a6f9b1ea1(cx, fp.wrapping_add(15872), v114, v118, v126, v127);
				v130 = bsl_r(v114, cne_r(v128, splat(4294967295u32 as u32)), v112);
				v133 = v130;
				break 'b11;
			} else {
				v133 = v112;
				break 'b11;
			}
		}
		v134 = v133;
		v135 = and_r(v106, v134);
		v136 = fla((fp as u64).wrapping_add(14336), 48);
		v137 = add64(splat64(a4 as u64), v136);
		cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v135, 48);
		v139 = orr_r(v105, v135);
		v140 = bic_r(v106, v139);
		v141 = any(&v140);
		if v141 {
			'b18: {
				v143 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r))));
				v145 = cne_r(v143, splat(4294967295u32 as u32));
				v146 = and_r(v140, v145);
				v147 = bic_r(v140, v145);
				v148 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r))));
				v149 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r))));
				v150 = bsl_r(v147, v149, v148);
				v151 = fla((fp as u64).wrapping_add(11520), 4);
				v250 = (fp as u64).wrapping_add(11520);
				v152 = i34f3c3372270dac3(cx, fp.wrapping_add(15872), v140, v39, v41, v250);
				stj_u32(v140, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
				v154 = if83121a8d3779453(cx, fp.wrapping_add(15872), v140, a0, v150, splat64(0u64 as u64), splat(0u32 as u32));
				stj_u64(v140, v154, |j| (((fp as u64).wrapping_add(9496)).wrapping_add(j as u64 * 48)) as *mut u8);
				v156 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r))));
				v158 = i00bcc6d058832af3(cx, fp.wrapping_add(15872), v140, a0, v150, v152, v156, add64(v25, splat64(32u64 as u64)));
				stj_u64(v140, v158, |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 48)) as *mut u8);
				v160 = i1fb6bcd0c30dc61d(cx, fp.wrapping_add(15872), v140, a0, a1, a2);
				v162 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
				v163 = and_r(v140, v162);
				v164 = any(&v163);
				if v164 {
					'b19: {
						stj_u64(v163, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
						stj_u32(v163, splat(5u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
						v169 = v52;
						v170 = and_r(v163, v169);
						v171 = any(&v170);
						if v171 {
							v179 = lt64(v60, splat64(65536u64 as u64));
							v180 = bic_r(v170, v179);
							stj_u64(v170, bsl_w(v180, splat64(65536u64 as u64), v60), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
							stj_u32(v170, splat(7u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v186 = ld_u32(((fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					stj_u32(v163, orr_r(v186, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
					v189 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					stj_u64(v163, v189, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
					cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v163, 48);
					v192 = orr_r(v139, v163);
					v174 = v192;
					break 'b18;
				} else {
					v174 = v139;
					break 'b18;
				}
			}
			v175 = bic_r(v140, v174);
			v176 = any(&v175);
			if v176 {
				'b26: {
					v194 = ld_u64(((fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v195 = fla((fp as u64).wrapping_add(13568), 4);
					v251 = (fp as u64).wrapping_add(13568);
					v196 = i78519f467afbbc0f(cx, fp.wrapping_add(15872), v175, a0, a1, a2, v150, v41, v194, v251);
					v197 = v52;
					v198 = bic_r(v175, v197);
					stj_u64(v175, bsl_w(v198, v196, v60), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
					v201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r))));
					stj_u32(v175, bsl_r(v198, v201, splat(7u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
					v204 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
					v206 = cne_r(v204, splat(0u32 as u32));
					v207 = and_r(v175, v206);
					v208 = any(&v207);
					if v208 {
						'b27: {
							v211 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v213 = lt64(splat64(65536u64 as u64), v211);
							v214 = and_r(v207, v213);
							v215 = any(&v214);
							if v215 {
								stj_u64(v214, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v229 = ld_u32(((fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						stj_u32(v207, orr_r(v229, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v218 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					stj_u64(v175, v218, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
					v220 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
					v222 = cne_r(v220, splat(0u32 as u32));
					v223 = bic_r(v175, v222);
					v224 = any(&v223);
					if v224 {
						v233 = i9195c5204688688b(cx, fp.wrapping_add(15872), v223, a0, a1, a2, a3, v196);
						v234 = bsl_w(v223, v233, splat64(18446744073709551615u64 as u64));
						v237 = v234;
						break 'b30;
					} else {
						v237 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v239 = ne64(v237, splat64(18446744073709551615u64 as u64));
					v240 = and_r(v175, v239);
					v241 = any(&v240);
					if v241 {
						stj_u64(v240, v237, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v175, 48);
				return ;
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

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50800e5a39d5359d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = a1.wrapping_shr(32u64 as u32);
	v10 = (a1 & 4294967295u64);
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, splat(if ((v9 != 0u64)) { u32::MAX } else { 0 }));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, splat64(v10 as u64));
	v19 = add64(v17, mul64(v8, splat64(v9 as u64)));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, splat64(v10 as u64));
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50815b430e3e2a32(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i795c62ae124db888(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `rx_group_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c0f98e30a16d92(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v63: R<1>;
	let mut v75: R<1>;
	v0 = k;
	v13 = fla((fp as u64).wrapping_add(1536), 64);
	v14 = fla((fp as u64).wrapping_add(8960), 40);
	cpy(at((fp as u64).wrapping_add(8960), iota(0), 40), l64(a1), &v0, 24);
	v17 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v0);
	v18 = fla((fp as u64).wrapping_add(10240), 40);
	v19 = add64(v18, splat64(0u64 as u64));
	v20 = add64(v14, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(10240).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8960).wrapping_add(0u64), iota(0), 40), &v0, 24);
	v22 = add64(v18, splat64(24u64 as u64));
	stj_u32(v0, v17, |j| (((fp as u64).wrapping_add(10240).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v24 = add64(v18, splat64(28u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v26 = add64(v18, splat64(32u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v28 = add64(v18, splat64(36u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v30 = fla((fp as u64).wrapping_add(3584), 4);
	cpy(at((fp as u64).wrapping_add(1536), iota(0), 64), at((fp as u64).wrapping_add(10240), iota(0), 40), &v0, 40);
	v33 = fla((fp as u64).wrapping_add(1576), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1576)).wrapping_add(j as u64 * 64)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(1580), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1580)).wrapping_add(j as u64 * 64)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(1584), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1584)).wrapping_add(j as u64 * 64)) as *mut u8);
	v39 = fla((fp as u64).wrapping_add(1588), 64);
	stj_u32(v0, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(1588)).wrapping_add(j as u64 * 64)) as *mut u8);
	v41 = fla((fp as u64).wrapping_add(1596), 64);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(1596)).wrapping_add(j as u64 * 64)) as *mut u8);
	v43 = fla((fp as u64).wrapping_add(1592), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1592)).wrapping_add(j as u64 * 64)) as *mut u8);
	v45 = fla((fp as u64).wrapping_add(4864), 40);
	cpy(at((fp as u64).wrapping_add(8960), iota(0), 40), l64(a0), &v0, 24);
	v48 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v0);
	cpy(at((fp as u64).wrapping_add(10240).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8960).wrapping_add(0u64), iota(0), 40), &v0, 24);
	stj_u32(v0, v48, |j| (((fp as u64).wrapping_add(10240).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v54 = fla((fp as u64).wrapping_add(6144), 4);
	cpyb((fp as u64).wrapping_add(4864), (fp as u64).wrapping_add(10240), &v0, 40);
	v57 = ic170b06ec48be281(cx, fp.wrapping_add(8192), v0, v45);
	(v59, v60) = (v0, v57);
	'l1: loop {
		'b6: {
			v61 = any(&v59);
			if v61 {
				v66 = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v60.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v67 = and_r(v59, v66);
				v68 = any(&v67);
				if v68 {
					i27b334e53074b8a6(cx, fp.wrapping_add(8192), v67, v13, v60, a1);
					if v68 {
						v75 = ic170b06ec48be281(cx, fp.wrapping_add(8192), v67, v45);
						(v59, v60) = (v67, v75);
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
		v63 = ld_u32(((fp as u64).wrapping_add(1588)) as *const u8, iota(0), 64);
		return v63;
	}
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c7118f74e97f24(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v42: i64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v65: i64;
	let mut v66: i64;
	let mut v67: i64;
	let mut v68: bool;
	let mut v75: i64;
	let mut v76: i64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: i64;
	let mut v80: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v81: bool;
	let mut v87: u32;
	let mut v187: i64;
	let mut v185: i64;
	let mut v90: i64;
	let mut v94: i64;
	let mut v95: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v105: i64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: i64;
	let mut v122: u32;
	let mut v135: i64;
	let mut v194: i64;
	let mut v191: i64;
	let mut v192: i64;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: i64;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v252: u64;
	let mut v140: i64;
	let mut v256: u32;
	let mut v145: i64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v166: u64;
	let mut v172: bool;
	let mut v170: bool;
	let mut v173: bool;
	let mut v175: u32;
	'b4: {
		v4 = k;
		v35 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v42 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v43 = (fp as u64).wrapping_add(13056);
		v44 = v43.wrapping_add(40u64);
		v45 = (!0u64);
		v46 = (fp as u64).wrapping_add(22016);
		v47 = v46.wrapping_add(0u64);
		(((v47 as u64)) as *mut u64).write_unaligned(v45);
		v49 = v46.wrapping_add(8u64);
		(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v51 = (fp as u64).wrapping_add(15872);
		core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
		v54 = v43.wrapping_add(56u64);
		(((v47 as u64)) as *mut u64).write_unaligned(0u64);
		(((v49 as u64)) as *mut i64).write_unaligned(v42);
		v57 = (fp as u64).wrapping_add(16384);
		core::ptr::copy((v46 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		if ((0u32 < v37)) {
			(v62, v63, v64, v65, v66, v67, v68) = (0u32, 0u64, 0u32, (9223372036854775807i64 as i64), v42, v42, false);
			'l3: loop {
				'b9: {
					v70 = v39.wrapping_add(v62.wrapping_mul(v41));
					v72 = v37.wrapping_sub(v62.wrapping_mul(128u32));
					if ((128u32 < v72)) {
						v87 = 128u32;
						break 'b9;
					} else {
						v87 = v72;
						break 'b9;
					}
				}
				'b15: {
					v90 = (((v35.wrapping_add(((v70 as u64))) as u64)) as *const i64).read_unaligned();
					v94 = (((v35.wrapping_add(((v70.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v95 = (fp as u64).wrapping_add(18432);
					v99 = (((v35.wrapping_add(((v70.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v95 as u64)) as *mut u64).write_unaligned(v99);
					v101 = (fp as u64).wrapping_add(18440);
					v105 = (((v35.wrapping_add(((v70.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v101 as u64)) as *mut i64).write_unaligned(v105);
					v107 = (fp as u64).wrapping_add(18944);
					v111 = (((v35.wrapping_add(((v70.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v107 as u64)) as *mut u64).write_unaligned(v111);
					v113 = (fp as u64).wrapping_add(18952);
					v117 = (((v35.wrapping_add(((v70.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v113 as u64)) as *mut i64).write_unaligned(v117);
					v122 = (((v35.wrapping_add(((v70.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					(((v35.wrapping_add(((v70.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v63);
					(((v35.wrapping_add(((v70.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v64);
					if ((v90 < v65)) {
						v135 = v90;
						break 'b15;
					} else {
						v135 = v65;
						break 'b15;
					}
				}
				'b21: {
					if ((v94 > v66)) {
						v140 = v94;
						break 'b21;
					} else {
						v140 = v66;
						break 'b21;
					}
				}
				'b25: {
					if ((v90 > v67)) {
						v145 = v90;
						break 'b25;
					} else {
						v145 = v67;
						break 'b25;
					}
				}
				'b28: {
					v146 = (fp as u64).wrapping_add(19712);
					v147 = (fp as u64).wrapping_add(23040);
					id43c355a767b735d(cx, fp.wrapping_add(21504), v4, v44, v95, v146.wrapping_sub(v147));
					core::ptr::copy((v146 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
					v151 = (fp as u64).wrapping_add(20224);
					i4c705928b170cc4d(cx, fp.wrapping_add(21504), v4, v54, v107, v151.wrapping_sub(v147));
					core::ptr::copy((v151 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
					v156 = v64.wrapping_add(((v122 & 65535u32)));
					v157 = (v87 as u64);
					v158 = (v94 as u64);
					v161 = (v158.wrapping_sub(((v90 as u64))).leading_zeros() as u64);
					v166 = v63.wrapping_add(v157.wrapping_mul(((64u32.wrapping_sub(((v161 as u32))) as u64))));
					if v68 {
						v172 = v68;
						break 'b28;
					} else {
						v170 = (v122.wrapping_shr(16u32 as u32) != 0u32);
						v172 = v170;
						break 'b28;
					}
				}
				v173 = any(&v4);
				if v173 {
					v175 = v62.wrapping_add(1u32);
					if v173 {
						if ((v175.wrapping_mul(128u32) < v37)) {
							(v62, v63, v64, v65, v66, v67, v68) = (v175, v166, v156, v135, v140, v145, v172);
							continue 'l3;
						} else {
							(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
							break 'b4;
						}
					} else {
						(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
						break 'b4;
					}
				} else {
					(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
					break 'b4;
				}
			}
		} else {
			(v75, v76, v77, v78, v79, v80) = ((9223372036854775807i64 as i64), v42, 0u64, 0u32, v42, false);
			break 'b4;
		}
	}
	'b10: {
		v81 = (v37 == 0u32);
		if v81 {
			v187 = (0i64 as i64);
			break 'b10;
		} else {
			v185 = icfac5e1bfc18a82d(cx, fp.wrapping_add(21504), v4, a0, a1, 0u32);
			v187 = v185;
			break 'b10;
		}
	}
	'b16: {
		if v81 {
			v194 = (0i64 as i64);
			break 'b16;
		} else {
			v191 = icfac5e1bfc18a82d(cx, fp.wrapping_add(21504), v4, a0, a1, v37.wrapping_sub(1u32));
			v192 = if36885b9bda0a134(cx, fp.wrapping_add(21504), v4, v187, v191, v37);
			v194 = v192;
			break 'b16;
		}
	}
	'b22: {
		(((v35.wrapping_add(((a2 as u64))) as u64)) as *mut i64).write_unaligned(v75);
		(((v35.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned(v76);
		v204 = v35.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v205 = (fp as u64).wrapping_add(13096);
		v206 = (((v205 as u64)) as *const u64).read_unaligned();
		(((v204 as u64)) as *mut u64).write_unaligned(v206);
		v210 = v35.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v211 = (fp as u64).wrapping_add(13104);
		v212 = (((v211 as u64)) as *const i64).read_unaligned();
		(((v210 as u64)) as *mut i64).write_unaligned(v212);
		v216 = v35.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v217 = (fp as u64).wrapping_add(13112);
		v218 = (((v217 as u64)) as *const u64).read_unaligned();
		(((v216 as u64)) as *mut u64).write_unaligned(v218);
		v222 = v35.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v223 = (fp as u64).wrapping_add(13120);
		v224 = (((v223 as u64)) as *const i64).read_unaligned();
		(((v222 as u64)) as *mut i64).write_unaligned(v224);
		(((v35.wrapping_add(((a2.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v77);
		(((v35.wrapping_add(((a2.wrapping_add(56u32) as u64))) as u64)) as *mut u32).write_unaligned(v78);
		(((v35.wrapping_add(((a2.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((v35.wrapping_add(((a2.wrapping_add(64u32) as u64))) as u64)) as *mut i64).write_unaligned(v79);
		(((v35.wrapping_add(((a2.wrapping_add(72u32) as u64))) as u64)) as *mut i64).write_unaligned(v187);
		(((v35.wrapping_add(((a2.wrapping_add(80u32) as u64))) as u64)) as *mut i64).write_unaligned(v194);
		v252 = v35.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v80 {
			v256 = 1u32;
			break 'b22;
		} else {
			v256 = 0u32;
			break 'b22;
		}
	}
	(((v252 as u64)) as *mut u32).write_unaligned(v256);
	return ;
}

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i512d5453c03d7acf(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v102: R<1>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: u32;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v116: R<1>;
	let mut v133: R<2>;
	let mut v206: u64;
	let mut v135: u64;
	let mut v205: u64;
	let mut v138: bool;
	let mut v144: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v178: u32;
	let mut v175: R<1>;
	let mut v180: u64;
	let mut v208: u64;
	let mut v182: R<1>;
	let mut v183: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v196: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(41984);
	ic086693179f2f1dc(cx, fp.wrapping_add(25088), v8, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v8) & 15] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = if762121b01fc084b(cx, fp.wrapping_add(25088), v8, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(25088), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v76 = a29.wrapping_sub(v63);
			v78 = ceq_r(a30, splat(0u32 as u32));
			v79 = and_r(v8, v78);
			v80 = any(&v79);
			if v80 {
				'b8: {
					v82 = a27.wrapping_add(0u64);
					v87 = (((v74.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v88 = (v76 >= v87);
					if v88 {
						v102 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v99 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								v115 = splat(if v100 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v111 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v113 = bsl_r(v79, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
								v115 = v113;
								break 'b13;
							}
						}
						v116 = bsl_r(v79, v115, splat(if v88 { u32::MAX } else { 0 }));
						v102 = v116;
						break 'b8;
					}
				}
				v103 = v102;
				v104 = bic_r(v79, v103);
				v106 = (words1(bsl_r(v104, splat(0u32 as u32), splat(1u32 as u32)))[first(&v79) & 15] as u32);
				(((v82 as u64)) as *mut u32).write_unaligned(v106);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v93 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v94 = (v93 != 0u32);
		if v94 {
			return ;
		} else {
			v120 = (((v67.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v8, v52, v120);
			v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v8, v52, v123);
			v126 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v127 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v8, v52, v126);
			v129 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v130 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v8, v52, v129);
			v132 = 0u32;
			'l14: loop {
				'b19: {
					v133 = fla((fp as u64).wrapping_add(22016), 4);
					v206 = (fp as u64).wrapping_add(22016);
					v135 = ((v132 as u64)).wrapping_mul(4u64);
					v205 = v135.wrapping_shl(5u64 as u32);
					{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v205 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v8, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v205 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v138 = any(&v8);
					if v138 {
						v144 = v132.wrapping_add(1u32);
						if v138 {
							if ((v144 < 9u32)) {
								v132 = v144;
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
				v141 = (((v124.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v142 = (v141 as u32);
				(v152, v153) = (v8, a30);
				'l22: loop {
					'b27: {
						v154 = any(&v152);
						if v154 {
							v161 = clt_r(v153, splat(v142 as u32));
							v162 = and_r(v152, v161);
							v163 = any(&v162);
							if v163 {
								v167 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v153));
								v170 = ld_u64((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v162, v167), 1);
								i82192b0afa0e2dcd(cx, fp.wrapping_add(25088), v162, v121, (lo::<1, 2>(v170)), v206);
								if v163 {
									v175 = add_r(v153, splat(a31 as u32));
									(v152, v153) = (v162, v175);
									continue 'l22;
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
					v157 = (((v127.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v158 = (v157 as u32);
					v178 = 0u32;
					'l30: loop {
						'b33: {
							v180 = ((v178 as u64)).wrapping_mul(4u64);
							v208 = v180.wrapping_shl(5u64 as u32);
							v182 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v208 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
							v183 = ie3ed8bdeee11b1c9(cx, fp.wrapping_add(25088), v8, v182, a30, a31, a27);
							if v80 {
								v189 = v130.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v178)) as u64)));
								v190 = (v183 as u64);
								(((v189 as u64)) as *mut u64).write_unaligned(v190.wrapping_add(((v158 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v138 {
							v196 = v178.wrapping_add(1u32);
							if v138 {
								if ((v196 < 9u32)) {
									v178 = v196;
									continue 'l30;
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
			}
		}
	}
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i514727a4baa28145(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `sk_label_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51776a39de0fbc8a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v101: R<1>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i630a0a660f8aa85a(cx, fp.wrapping_add(2048), v26, a0, a1);
					v42 = ldg_u64_o((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					i0cfe1e9aac4ba86c(cx, fp.wrapping_add(2048), v50, a0);
					v54 = i630a0a660f8aa85a(cx, fp.wrapping_add(2048), v50, a0, a1);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words1(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words1(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words1(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i519b432526e7605c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51b15157c4283fcb(cx: Cx) {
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
	i4e407bd48e4afcbd(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51b5a1afea78099e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u32;
	let mut v73: bool;
	let mut v80: bool;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: u64;
	let mut v103: u64;
	let mut v106: u64;
	let mut v108: u32;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<1>;
	let mut v137: R<2>;
	v8 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7936);
	v48 = (fp as u64).wrapping_add(39936);
	ic086693179f2f1dc(cx, fp.wrapping_add(23040), v8, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7936), 176);
	v52 = (l64(v51)[first(&v8) & 15] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = if762121b01fc084b(cx, fp.wrapping_add(23040), v8, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id2ad57e00e046617(cx, fp.wrapping_add(23040), v8, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v72 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v73 = (v72 != 0u32);
			if v73 {
				v80 = v73;
				break 'b5;
			} else {
				v77 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 0u32);
				v80 = v78;
				break 'b5;
			}
		}
		if v80 {
			return ;
		} else {
			v85 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v90 = (((v69.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v85, splat(v90 as u32));
			v93 = and_r(v8, v92);
			v94 = bic_r(v8, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v99 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v94, v47, v98);
				v101 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v102 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v94, v47, v101);
				v103 = (fp as u64).wrapping_add(20224);
				core::ptr::write_bytes((v103 as u64) as *mut u8, 0, 16);
				(((v103 as u64)) as *mut u64).write_unaligned(v102);
				v106 = (fp as u64).wrapping_add(20232);
				v108 = (((v102.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v106 as u64)) as *mut u32).write_unaligned(v108);
				v111 = (((v99.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v112 = add_r(splat(v111 as u32), v85);
				v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v115 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v94, v47, v114);
				v116 = fla((fp as u64).wrapping_add(21504), 24);
				v117 = i5929b2b2311ea16d(cx, fp.wrapping_add(23040), v94, v99, v115, v112, v116);
				v119 = ceq_r(v117, R([vdupq_n_u32(0); 1]));
				v120 = and_r(v94, v119);
				v121 = orr_r(v93, v120);
				v122 = bic_r(v94, v121);
				v123 = any(&v122);
				if v123 {
					v126 = i69da916cb245d4b7(cx, fp.wrapping_add(23040), v122, v116);
					v127 = i97abcf8ec94b0721(cx, fp.wrapping_add(23040), v122, splat64(v103 as u64), v116, v126);
					v129 = cne_r(v127, splat(4294967295u32 as u32));
					v130 = and_r(v122, v129);
					v131 = any(&v130);
					if v131 {
						v135 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v112));
						v137 = add64(splat64(v99 as u64), cat_w(v135, R([vdupq_n_u32(0); 1])));
						stg_u64_o((0u64.wrapping_add((v99 as u64))) as *mut u8, v135, 1, v130, cat_w(v127, R([vdupq_n_u32(0); 1])));
						return ;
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
}

/// `wv_held_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51bad386cf9c4114(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla((fp as u64).wrapping_add(6656), 368);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla((fp as u64).wrapping_add(18432), 368);
			v29 = (fp as u64).wrapping_add(18432);
			v30 = (fp as u64).wrapping_add(61440);
			ie62ef346adf52e00(cx, fp.wrapping_add(30720), v15, a0, a4, a1, v27, a3, v29.wrapping_sub(v30));
			cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18432), &v15, 368);
			v34 = i6762f5695dc5b91b(cx, fp.wrapping_add(30720), v15, v18);
			v35 = bsl_r(v15, v34, splat(4294967295u32 as u32));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v38;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51da04c1034f8ae8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i0e10faa50cfc05b2(cx, fp.wrapping_add(3072), v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `enc_forms`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f2d092324c7b7e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = add64(a0, splat64(68u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = clt_r(a2, v15);
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a0, splat64(72u64 as u64)), v18);
			v24 = cne_r(v22, splat(1u32 as u32));
			v25 = bic_r(v18, v24);
			v26 = any(&v25);
			if v26 {
				v34 = lda_u32(v14, v25);
				v35 = icc1ab8bdb2334205(cx, fp.wrapping_add(4608), v25, a1, v34, a2);
				v37 = cne_r(v35, splat(0u32 as u32));
				v38 = bic_r(v25, v37);
				v40 = bsl_r(v25, bsl_r(v38, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
				(v29, v30) = (v18, v40);
				break 'b5;
			} else {
				(v29, v30) = (v18, splat(1u32 as u32));
				break 'b5;
			}
		} else {
			(v29, v30) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v31 = bic_r(v0, v29);
		v32 = any(&v31);
		if v32 {
			v43 = lda_u32(v14, v31);
			v44 = add64(a0, splat64(80u64 as u64));
			v45 = lda_u32(v44, v31);
			v47 = cge_r(a2, add_r(v43, v45));
			v48 = v47;
			v49 = and_r(v31, v48);
			v50 = lda_u32(v14, v49);
			v51 = sub_r(a2, v50);
			v52 = lda_u32(v44, v49);
			v53 = sub_r(v51, v52);
			v55 = lda_u32(add64(a0, splat64(76u64 as u64)), v49);
			v58 = and_r(v47, cge_r(v53, v55));
			v59 = and_r(v31, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = bsl_r(v62, splat(1u32 as u32), v60);
			v66 = v63;
			break 'b8;
		} else {
			v66 = v30;
			break 'b8;
		}
	}
	return v66;
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f811023e5d1ace(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v73: u64;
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
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v121: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v137: u32;
	let mut v145: u32;
	let mut v140: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v158: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u64;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v190: u32;
	let mut v172: u32;
	let mut v198: u32;
	let mut v193: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v211: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v220: u64;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v239: u32;
	let mut v243: u32;
	let mut v225: u32;
	let mut v251: u32;
	let mut v246: u32;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v258: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v273: u64;
	let mut v286: u64;
	let mut v287: u32;
	let mut v288: u64;
	let mut v290: u32;
	let mut v292: u32;
	let mut v296: u32;
	let mut v278: u32;
	let mut v304: u32;
	let mut v299: u32;
	let mut v306: u32;
	let mut v307: u64;
	let mut v308: u32;
	let mut v311: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v317: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v326: u64;
	let mut v339: u64;
	let mut v340: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v345: u32;
	let mut v349: u32;
	let mut v331: u32;
	let mut v357: u32;
	let mut v352: u32;
	let mut v359: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v370: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v379: u64;
	let mut v392: u64;
	let mut v393: u32;
	let mut v394: u64;
	let mut v396: u32;
	let mut v398: u32;
	let mut v402: u32;
	let mut v384: u32;
	let mut v410: u32;
	let mut v405: u32;
	let mut v412: u32;
	let mut v413: u64;
	let mut v414: u32;
	let mut v417: u64;
	let mut v418: u32;
	let mut v419: u64;
	let mut v423: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v432: u64;
	let mut v445: u64;
	let mut v446: u32;
	let mut v447: u64;
	let mut v449: u32;
	let mut v451: u32;
	let mut v455: u32;
	let mut v437: u32;
	let mut v463: u32;
	let mut v458: u32;
	let mut v465: u32;
	let mut v466: u64;
	let mut v467: u32;
	let mut v470: u64;
	let mut v471: u32;
	let mut v472: u64;
	let mut v476: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v485: u64;
	let mut v498: u64;
	let mut v499: u32;
	let mut v500: u64;
	let mut v502: u32;
	let mut v504: u32;
	let mut v508: u32;
	let mut v490: u32;
	let mut v511: u32;
	let mut v513: u32;
	let mut v514: u64;
	let mut v515: u32;
	let mut v518: u64;
	let mut v519: u32;
	let mut v520: u64;
	let mut v524: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v533: u64;
	let mut v538: u32;
	v10 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(37888);
	ic086693179f2f1dc(cx, fp.wrapping_add(20992), v10, v65.wrapping_sub(v66));
	v69 = fla((fp as u64).wrapping_add(7936), 176);
	v70 = (l64(v69)[first(&v10) & 15] as u64);
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v73 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v74 = if762121b01fc084b(cx, fp.wrapping_add(20992), v10, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v78 = id2ad57e00e046617(cx, fp.wrapping_add(20992), v10, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v63) as u64)));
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
			v108 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v113 = (((v92.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v115 = cge_r(v108, splat(v113 as u32));
			v116 = and_r(v10, v115);
			v117 = bic_r(v10, v116);
			v118 = any(&v117);
			if v118 {
				'b14: {
					v120 = v85.wrapping_add(16u64);
					v121 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v121.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v127 = v82.wrapping_add(0u64);
							v128 = (((v127 as u64)) as *const u32).read_unaligned();
							v129 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v128);
							v131 = (((v129.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v133 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v131.wrapping_add(128u32.wrapping_mul(v133.wrapping_mul(8u32).wrapping_add(0u32)));
							if v118 {
								v145 = 0u32;
								'l15: loop {
									v147 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v147);
									v149 = 4u32.wrapping_mul(v145);
									v152 = v148.wrapping_add(((344u32.wrapping_add(v149) as u64)));
									v153 = (((v127 as u64)) as *const u32).read_unaligned();
									v154 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v153);
									v158 = (((v154.wrapping_add(((v137.wrapping_add(v149) as u64))) as u64)) as *const u32).read_unaligned();
									(((v152 as u64)) as *mut u32).write_unaligned(v158);
									if v118 {
										v172 = v145.wrapping_add(1u32);
										if v118 {
											if ((v172 < 32u32)) {
												v145 = v172;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v161 = v82.wrapping_add(8u64);
						v162 = (((v161 as u64)) as *const u32).read_unaligned();
						v163 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v162);
						v164 = (((v161 as u64)) as *const u32).read_unaligned();
						v165 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v117, v73, v164);
						v167 = (((v165.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v117, v163, v167);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v140 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v140.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v180 = v82.wrapping_add(0u64);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							v182 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v181);
							v184 = (((v182.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v186 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v190 = v184.wrapping_add(128u32.wrapping_mul(v186.wrapping_mul(8u32).wrapping_add(1u32)));
							if v118 {
								v198 = 0u32;
								'l26: loop {
									v200 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v201 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v200);
									v202 = 4u32.wrapping_mul(v198);
									v205 = v201.wrapping_add(((344u32.wrapping_add(v202) as u64)));
									v206 = (((v180 as u64)) as *const u32).read_unaligned();
									v207 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v206);
									v211 = (((v207.wrapping_add(((v190.wrapping_add(v202) as u64))) as u64)) as *const u32).read_unaligned();
									(((v205 as u64)) as *mut u32).write_unaligned(v211);
									if v118 {
										v225 = v198.wrapping_add(1u32);
										if v118 {
											if ((v225 < 32u32)) {
												v198 = v225;
												continue 'l26;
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
						}
						v214 = v82.wrapping_add(12u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v215);
						v217 = (((v214 as u64)) as *const u32).read_unaligned();
						v218 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v117, v73, v217);
						v220 = (((v218.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v117, v216, v220);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v193 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v193.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v233 = v82.wrapping_add(0u64);
							v234 = (((v233 as u64)) as *const u32).read_unaligned();
							v235 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v234);
							v237 = (((v235.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v239 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v243 = v237.wrapping_add(128u32.wrapping_mul(v239.wrapping_mul(8u32).wrapping_add(2u32)));
							if v118 {
								v251 = 0u32;
								'l39: loop {
									v253 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v254 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v253);
									v255 = 4u32.wrapping_mul(v251);
									v258 = v254.wrapping_add(((344u32.wrapping_add(v255) as u64)));
									v259 = (((v233 as u64)) as *const u32).read_unaligned();
									v260 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v259);
									v264 = (((v260.wrapping_add(((v243.wrapping_add(v255) as u64))) as u64)) as *const u32).read_unaligned();
									(((v258 as u64)) as *mut u32).write_unaligned(v264);
									if v118 {
										v278 = v251.wrapping_add(1u32);
										if v118 {
											if ((v278 < 32u32)) {
												v251 = v278;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v267 = v82.wrapping_add(16u64);
						v268 = (((v267 as u64)) as *const u32).read_unaligned();
						v269 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v268);
						v270 = (((v267 as u64)) as *const u32).read_unaligned();
						v271 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v117, v73, v270);
						v273 = (((v271.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v117, v269, v273);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v246 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v246.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v286 = v82.wrapping_add(0u64);
							v287 = (((v286 as u64)) as *const u32).read_unaligned();
							v288 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v287);
							v290 = (((v288.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v292 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v296 = v290.wrapping_add(128u32.wrapping_mul(v292.wrapping_mul(8u32).wrapping_add(3u32)));
							if v118 {
								v304 = 0u32;
								'l52: loop {
									v306 = (((v82.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v307 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v306);
									v308 = 4u32.wrapping_mul(v304);
									v311 = v307.wrapping_add(((344u32.wrapping_add(v308) as u64)));
									v312 = (((v286 as u64)) as *const u32).read_unaligned();
									v313 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v312);
									v317 = (((v313.wrapping_add(((v296.wrapping_add(v308) as u64))) as u64)) as *const u32).read_unaligned();
									(((v311 as u64)) as *mut u32).write_unaligned(v317);
									if v118 {
										v331 = v304.wrapping_add(1u32);
										if v118 {
											if ((v331 < 32u32)) {
												v304 = v331;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v320 = v82.wrapping_add(20u64);
						v321 = (((v320 as u64)) as *const u32).read_unaligned();
						v322 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v321);
						v323 = (((v320 as u64)) as *const u32).read_unaligned();
						v324 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v117, v73, v323);
						v326 = (((v324.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v117, v322, v326);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v299 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v299.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v339 = v82.wrapping_add(0u64);
							v340 = (((v339 as u64)) as *const u32).read_unaligned();
							v341 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v340);
							v343 = (((v341.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v345 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v349 = v343.wrapping_add(128u32.wrapping_mul(v345.wrapping_mul(8u32).wrapping_add(4u32)));
							if v118 {
								v357 = 0u32;
								'l65: loop {
									v359 = (((v82.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v360 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v359);
									v361 = 4u32.wrapping_mul(v357);
									v364 = v360.wrapping_add(((344u32.wrapping_add(v361) as u64)));
									v365 = (((v339 as u64)) as *const u32).read_unaligned();
									v366 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v365);
									v370 = (((v366.wrapping_add(((v349.wrapping_add(v361) as u64))) as u64)) as *const u32).read_unaligned();
									(((v364 as u64)) as *mut u32).write_unaligned(v370);
									if v118 {
										v384 = v357.wrapping_add(1u32);
										if v118 {
											if ((v384 < 32u32)) {
												v357 = v384;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v373 = v82.wrapping_add(24u64);
						v374 = (((v373 as u64)) as *const u32).read_unaligned();
						v375 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v374);
						v376 = (((v373 as u64)) as *const u32).read_unaligned();
						v377 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v117, v73, v376);
						v379 = (((v377.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v117, v375, v379);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v352 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v352.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v392 = v82.wrapping_add(0u64);
							v393 = (((v392 as u64)) as *const u32).read_unaligned();
							v394 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v393);
							v396 = (((v394.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v398 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v402 = v396.wrapping_add(128u32.wrapping_mul(v398.wrapping_mul(8u32).wrapping_add(5u32)));
							if v118 {
								v410 = 0u32;
								'l78: loop {
									v412 = (((v82.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v413 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v412);
									v414 = 4u32.wrapping_mul(v410);
									v417 = v413.wrapping_add(((344u32.wrapping_add(v414) as u64)));
									v418 = (((v392 as u64)) as *const u32).read_unaligned();
									v419 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v418);
									v423 = (((v419.wrapping_add(((v402.wrapping_add(v414) as u64))) as u64)) as *const u32).read_unaligned();
									(((v417 as u64)) as *mut u32).write_unaligned(v423);
									if v118 {
										v437 = v410.wrapping_add(1u32);
										if v118 {
											if ((v437 < 32u32)) {
												v410 = v437;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v426 = v82.wrapping_add(28u64);
						v427 = (((v426 as u64)) as *const u32).read_unaligned();
						v428 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v427);
						v429 = (((v426 as u64)) as *const u32).read_unaligned();
						v430 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v117, v73, v429);
						v432 = (((v430.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v117, v428, v432);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v405 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v405.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v445 = v82.wrapping_add(0u64);
							v446 = (((v445 as u64)) as *const u32).read_unaligned();
							v447 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v446);
							v449 = (((v447.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v451 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v455 = v449.wrapping_add(128u32.wrapping_mul(v451.wrapping_mul(8u32).wrapping_add(6u32)));
							if v118 {
								v463 = 0u32;
								'l91: loop {
									v465 = (((v82.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v466 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v465);
									v467 = 4u32.wrapping_mul(v463);
									v470 = v466.wrapping_add(((344u32.wrapping_add(v467) as u64)));
									v471 = (((v445 as u64)) as *const u32).read_unaligned();
									v472 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v471);
									v476 = (((v472.wrapping_add(((v455.wrapping_add(v467) as u64))) as u64)) as *const u32).read_unaligned();
									(((v470 as u64)) as *mut u32).write_unaligned(v476);
									if v118 {
										v490 = v463.wrapping_add(1u32);
										if v118 {
											if ((v490 < 32u32)) {
												v463 = v490;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v479 = v82.wrapping_add(32u64);
						v480 = (((v479 as u64)) as *const u32).read_unaligned();
						v481 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v480);
						v482 = (((v479 as u64)) as *const u32).read_unaligned();
						v483 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v117, v73, v482);
						v485 = (((v483.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v117, v481, v485);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v458 = (((v120 as u64)) as *const u32).read_unaligned();
				if ((((v458.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v498 = v82.wrapping_add(0u64);
						v499 = (((v498 as u64)) as *const u32).read_unaligned();
						v500 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v499);
						v502 = (((v500.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v504 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v508 = v502.wrapping_add(128u32.wrapping_mul(v504.wrapping_mul(8u32).wrapping_add(7u32)));
						if v118 {
							v511 = 0u32;
							'l103: loop {
								v513 = (((v82.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v514 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v513);
								v515 = 4u32.wrapping_mul(v511);
								v518 = v514.wrapping_add(((344u32.wrapping_add(v515) as u64)));
								v519 = (((v498 as u64)) as *const u32).read_unaligned();
								v520 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v519);
								v524 = (((v520.wrapping_add(((v508.wrapping_add(v515) as u64))) as u64)) as *const u32).read_unaligned();
								(((v518 as u64)) as *mut u32).write_unaligned(v524);
								if v118 {
									v538 = v511.wrapping_add(1u32);
									if v118 {
										if ((v538 < 32u32)) {
											v511 = v538;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v527 = v82.wrapping_add(36u64);
					v528 = (((v527 as u64)) as *const u32).read_unaligned();
					v529 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v117, v65, v528);
					v530 = (((v527 as u64)) as *const u32).read_unaligned();
					v531 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v117, v73, v530);
					v533 = (((v531.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v117, v529, v533);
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

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52283268c8b252f0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	'b3: {
		v0 = k;
		v7 = i09cda9cee86f9e27(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i09cda9cee86f9e27(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i525b02cfe9e0c817(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: u64;
	let mut v30: u32;
	let mut v33: u32;
	let mut v36: u64;
	let mut v41: u32;
	let mut v44: u64;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v16 = 336u32.wrapping_add(4u32.wrapping_mul(v12));
		v18 = v16.wrapping_add(4u32.wrapping_mul(v14));
		v19 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 24);
		(((v19 as u64)) as *mut u64).write_unaligned(a0);
		v22 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v30 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = v30;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	(((v22 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v33));
	v36 = (fp as u64).wrapping_add(1548);
	v41 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v36 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v41));
	v44 = (fp as u64).wrapping_add(1552);
	(((v44 as u64)) as *mut u8).write_unaligned((false as u8));
	v46 = fla((fp as u64).wrapping_add(2560), 24);
	cpy(at((fp as u64).wrapping_add(2560).wrapping_add((a2 as u64)), iota(0), 24), [(v19 as u64); 16], &v3, 24);
	return ;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i526b76b4b61d9a18(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b3: {
		v2 = k;
		v10 = add64(a0, splat64(224u64 as u64));
		v11 = lda_u64(v10, v2);
		v12 = eq64(v11, splat64((0i64 as i64) as u64));
		v13 = v12;
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i5639a323a141b7da(cx, fp.wrapping_add(2560), v14, a0, a1);
			v20 = bsl_r(v14, cne_r(and_r(v17, splat(65535u32 as u32)), splat(18u32 as u32)), v12);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v12;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b9: {
				v29 = iaaf13424f91ee388(cx, fp.wrapping_add(1536), v26, a0, a1, 2u32);
				v30 = cne_r(v29, splat(4294967295u32 as u32));
				v31 = v30;
				v32 = and_r(v26, v31);
				v33 = any(&v32);
				if v33 {
					v38 = ie40f73ccac6ab2b2(cx, fp.wrapping_add(1536), v32, a0, v29);
					v39 = lda_u64(v10, v32);
					v41 = bsl_r(v32, eq64(v38, v39), v30);
					v44 = v41;
					break 'b9;
				} else {
					v44 = v30;
					break 'b9;
				}
			}
			v45 = bsl_r(v26, v44, splat(if false { u32::MAX } else { 0 }));
			v36 = v45;
			break 'b8;
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v36;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5276a6ec48bf910f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v16: R<1>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: u32;
	let mut v68: bool;
	let mut v71: bool;
	let mut v124: u64;
	let mut v125: bool;
	let mut v128: bool;
	let mut v74: u32;
	let mut v77: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v87: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	v16 = k;
	v38 = icf4e1a1928d3c175(cx, fp.wrapping_add(11264), v16, a0, a1);
	v39 = i5cbde5dde234a015(cx, fp.wrapping_add(11264), v16, a0);
	v41 = (((v38.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v41 == 810440018u32)) {
		'b7: {
			v45 = (((v38.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v46 = (v45 == 809911634u32);
			if v46 {
				v67 = (((v38.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v68 = (v67 > 0u32);
				v71 = v68;
				break 'b7;
			} else {
				v71 = v46;
				break 'b7;
			}
		}
		'b13: {
			if v71 {
				v74 = (((v38.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v77 = v74;
				break 'b13;
			} else {
				v77 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v78 = i16abea909a749ef3(cx, fp.wrapping_add(11264), v16, a0, v77);
			v80 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v82 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v80 < v82)) {
				v87 = v80;
				break 'b19;
			} else {
				v87 = v82;
				break 'b19;
			}
		}
		v88 = v78.wrapping_add(v87);
		v89 = v38.wrapping_add(344u64);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		v92 = (((v38.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v93 = v89.wrapping_add(48u64);
		v94 = fla((fp as u64).wrapping_add(8704), 80);
		v95 = add64(splat64(a2 as u64), v94);
		stj_u64(v16, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v93 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v78 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v88 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v77 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v90 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v92 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v16, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		'b8: {
			v49 = (((v38.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v51 = v38.wrapping_add(((v49 as u64)));
			v53 = (((v38.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v55 = v38.wrapping_add(((v53 as u64)));
			v57 = (((v38.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v59 = v38.wrapping_add(((v57 as u64)));
			v61 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = (((v38.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v64 = (v63 != 0u32);
			if v64 {
				v124 = (((v38.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v125 = (v124 != 0u64);
				v128 = v125;
				break 'b8;
			} else {
				v128 = v64;
				break 'b8;
			}
		}
		'b14: {
			if v128 {
				v131 = (((v38.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v133 = v38.wrapping_add(((v131 as u64)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v137 = iebf145cb4b7e0191(cx, fp.wrapping_add(11264), v16, v38);
			v139 = (((v51.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v139 & 64u32)) != 0u32)) {
				v144 = (((v51.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v147 = v144;
				break 'b20;
			} else {
				v147 = 4294967295u32;
				break 'b20;
			}
		}
		v148 = v38.wrapping_add(432u64);
		v149 = (((v148 as u64)) as *const u32).read_unaligned();
		v151 = (((v38.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v152 = v148.wrapping_add(48u64);
		v153 = fla((fp as u64).wrapping_add(8704), 80);
		v154 = add64(splat64(a2 as u64), v153);
		stj_u64(v16, splat64(v51 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v55 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v59 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v152 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v136 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v63 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v61 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v137 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v147 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v149 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v16, splat(v151 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v16, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v16, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	}
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i527742ef10ec4d88(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32_o(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = idb0324fd7a9c9756(cx, fp.wrapping_add(3072), v1, a0, add_r(v28, splat(a3.wrapping_mul(776u32) as u32)), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = i2845dc8b6b15a4ae(cx, fp.wrapping_add(0), v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

