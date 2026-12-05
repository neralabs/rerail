//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae6065fa8434ebce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v33: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v41: R<1>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v100: u32;
	v3 = k;
	v9 = 0u64;
	v14 = and_r(a1, splat(15));
	v15 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
	v16 = a2.checked_div(16u32).unwrap_or(0);
	(v18, v19) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v20 = id2959aa9ba3f16ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v18, v19);
			v22 = cge_r(v14, splat(v19 as u32));
			v23 = and_r(v3, v22);
			v25 = bsl_w(v23, add64(v18, v20), v18);
			v26 = any(&v3);
			if v26 {
				v33 = v19.wrapping_shl(1u32 as u32);
				if v26 {
					if ((v33 < 16u32)) {
						(v18, v19) = (v25, v33);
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
		'b11: {
			v29 = ceq_r(v14, splat(15u32 as u32));
			v30 = and_r(v3, v29);
			v31 = any(&v30);
			if v31 {
				v41 = mul_r(splat(2u32 as u32), v15);
				v44 = add64(splat64(a3 as u64), mul64(cat_w(v41, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v41); stj_u32(v30, (lo::<1, 2>(v25)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = add_r(v41, splat(1u32 as u32));
				v50 = add64(splat64(a3 as u64), mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v47); stj_u32(v30, (lo::<1, 2>(shr64(v25, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v16)) {
				(v59, v60, v61, v62) = (0u32, splat64(v9 as u64), splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v59);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v59 as u32), v15);
					v79 = and_r(v3, v78);
					v80 = bic_r(v3, v78);
					v82 = bsl_w(v80, splat64(0u64 as u64), bsl_w(v79, splat64(v76 as u64), v60));
					v83 = add64(v61, v82);
					v84 = v62.wrapping_add(v76);
					if v26 {
						v100 = v59.wrapping_add(1u32);
						if v26 {
							if ((v100 < v16)) {
								(v59, v60, v61, v62) = (v100, v82, v83, v84);
								continue 'l14;
							} else {
								(v86, v87) = (v83, v84);
								break 'b15;
							}
						} else {
							(v86, v87) = (v83, v84);
							break 'b15;
						}
					} else {
						(v86, v87) = (v83, v84);
						break 'b15;
					}
				}
			} else {
				(v86, v87) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v89 = fla((cx.fp as u64).wrapping_add(2560), 16);
		{ let i = words1(iota(0)); stj_u64(v3, sub64(add64(v86, v25), a0), |j| (((cx.fp as u64).wrapping_add(2560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v93 = fla((cx.fp as u64).wrapping_add(2568), 16);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(v87 as u64), |j| (((cx.fp as u64).wrapping_add(2568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v95 = fla((cx.fp as u64).wrapping_add(3072), 16);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2560), &v3, 16);
		return ;
	}
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae679312cf617f60(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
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
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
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
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i9a88bce65e9e1bb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `state_has`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae77ac03a44ab169(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(13568), 352);
	v7 = (cx.fp as u64).wrapping_add(24832);
	ia350186e7b963009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, a1, a2, a3);
	v9 = (cx.fp as u64).wrapping_add(66048);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 352);
	cpy(at((cx.fp as u64).wrapping_add(13568), iota(0), 352), [(v7 as u64); 16], &v0, 352);
	v12 = i70fcd1165d2c2244(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae7b2d49bd0f0006(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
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
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v140: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v227: bool;
	let mut v173: u32;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v187: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v191: u32;
	let mut v194: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v214: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v195: R<1>;
	let mut v197: u32;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	v15 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v15, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v15, v109);
		v111 = bic_r(v15, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v130);
				v133 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = v131.wrapping_add(324u64);
				v135 = (((v134 as u64)) as *const u32).read_unaligned();
				v136 = (((v134 as u64)) as *const u32).read_unaligned();
				v140 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v136 as u32), v92), splat(0u32 as u32))));
				if ((v133 == 0u32)) {
					v145 = (((v125.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v146 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v148 = (((v125.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v146));
					v153 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v150), 1);
					v154 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					(v158, v159, v160) = (v153, v154, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v133 == 1u32)) {
						v163 = (((v125.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v165 = add_r(splat(v163 as u32), mul_r(splat(4u32 as u32), v92));
						v168 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v165), 1);
						(v158, v159, v160) = (v168, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v133 == 2u32)) {
							'b28: {
								v173 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v173 == 1u32)) {
									v191 = (((v125.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
									v194 = v191;
									break 'b28;
								} else {
									v194 = 0u32;
									break 'b28;
								}
							}
							v195 = add_r(splat(v194 as u32), v92);
							v197 = (((v125.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v199 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v195));
							v202 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v199), 1);
							(v158, v159, v160) = (v202, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b29: {
								v177 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v178 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
								v180 = (((v125.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v178));
								v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v182), 1);
								v187 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v187 != 0u32)) {
									v205 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v205);
									v209 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
									v212 = ld_u32((0u64.wrapping_add((v206 as u64))) as *const u8, ix_on(v111, v209), 1);
									v216 = v212;
									break 'b29;
								} else {
									v214 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v216 = v214;
									break 'b29;
								}
							}
							v220 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v216), splat(1u32 as u32))));
							v223 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v220), 1);
							(v158, v159, v160) = (v185, v216, v223);
							break 'b13;
						}
					}
				}
			}
			(v225, v226) = (v111, splat(0u32 as u32));
			'l16: loop {
				'b27: {
					v227 = any(&v225);
					if v227 {
						v244 = clt_r(v226, splat(v135 as u32));
						v245 = and_r(v225, v244);
						v246 = any(&v245);
						if v246 {
							v250 = add_r(v140, mul_r(splat(4u32 as u32), v226));
							{ let i = words1(v250); stj_u32(v245, splat(0u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v254 = bic_r(v245, v110);
							v255 = any(&v254);
							if v255 {
								v259 = bsl_r(v254, add_r(v226, splat(1u32 as u32)), v226);
								(v225, v226) = (v254, v259);
								continue 'l16;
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
				v229 = add_r(v140, splat(0u32 as u32));
				{ let i = words1(v229); stj_u32(v111, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v233 = add_r(v140, splat(4u32 as u32));
				{ let i = words1(v233); stj_u32(v111, v159, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v237 = add_r(v140, splat(8u32 as u32));
				{ let i = words1(v237); stj_u32(v111, splat(1u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				if ((v135 > 4u32)) {
					v262 = add_r(v140, splat(16u32 as u32));
					{ let i = words1(v262); stj_u32(v111, v160, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef2f9e7b7d3d837(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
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
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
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
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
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

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf02a7dbb201c995(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf2cc20bb798bb56(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v256: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v241: u32;
	let mut v242: bool;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v316: bool;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v291: bool;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v372: bool;
	let mut v301: R<1>;
	let mut v345: u32;
	let mut v346: bool;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v415: bool;
	let mut v310: R<1>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v393: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v367: R<1>;
	let mut v403: R<1>;
	let mut v450: u32;
	let mut v451: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v473: bool;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v622: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v593: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v658: R<1>;
	let mut v659: u64;
	let mut v660: u32;
	let mut v661: R<2>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v671: u32;
	let mut v673: R<1>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v704: u32;
	let mut v705: bool;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v1102: u64;
	let mut v1104: u32;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: bool;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v573: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v733: bool;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v1112: u64;
	let mut v579: u32;
	let mut v580: u32;
	let mut v581: bool;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v589: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v1060: R<1>;
	let mut v586: R<1>;
	let mut v741: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v781: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v791: R<1>;
	let mut v793: R<2>;
	let mut v794: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v811: bool;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v813: R<1>;
	let mut v1056: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v814: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v827: R<2>;
	let mut v828: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v866: R<1>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v902: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v903: bool;
	let mut v979: bool;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v922: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1014: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: bool;
	let mut v928: u32;
	let mut v929: u32;
	let mut v930: bool;
	let mut v931: R<1>;
	let mut v934: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v1023: R<1>;
	let mut v1024: u32;
	let mut v1025: u32;
	let mut v1026: bool;
	let mut v1027: R<1>;
	let mut v1030: R<1>;
	let mut v1047: R<1>;
	let mut v1049: R<2>;
	let mut v1050: R<1>;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v940: R<1>;
	let mut v946: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1034: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v947: bool;
	let mut v1044: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v955: R<1>;
	let mut v957: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v967: R<1>;
	let mut v969: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(16u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				v161 = (cx.fp as u64).wrapping_add(19968);
				v162 = (cx.fp as u64).wrapping_add(26624);
				ie33d8259c906257b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				core::ptr::copy((v162 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
				v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
				v170 = i6c5801007a1b43cc(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v177 = v169.wrapping_add(504u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				(v181, v182, v183) = (v157, splat(0u32 as u32), splat(v58 as u32));
				'l13: loop {
					'b18: {
						v184 = any(&v181);
						if v184 {
							v187 = clt_r(v182, splat(v170 as u32));
							v188 = and_r(v181, v187);
							v189 = any(&v188);
							if v189 {
								'b25: {
									v193 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v182));
									v196 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v193), 1);
									v197 = add_r(v193, splat(4u32 as u32));
									v200 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v197), 1);
									v201 = add_r(v193, splat(12u32 as u32));
									v204 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v201), 1);
									v205 = ceq_r(v204, splat(0u32 as u32));
									v208 = and_r(v205, cgt_r(v200, splat(0u32 as u32)));
									v209 = and_r(v188, v208);
									v210 = any(&v209);
									if v210 {
										'b29: {
											v214 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v196));
											v217 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v214), 1);
											v218 = add_r(v217, splat(20u32 as u32));
											v221 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v218), 1);
											v222 = cne_r(v221, splat(0u32 as u32));
											v223 = v222;
											v224 = and_r(v209, v223);
											v225 = any(&v224);
											if v225 {
												v241 = (words1(v217)[first(&v224) & 15] as u32);
												v242 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v169, v241);
												v243 = bsl_r(v224, splat(if v242 { u32::MAX } else { 0 }), v222);
												v246 = v243;
												break 'b29;
											} else {
												v246 = v222;
												break 'b29;
											}
										}
										v247 = bsl_r(v209, v246, splat(if false { u32::MAX } else { 0 }));
										v228 = v247;
										break 'b25;
									} else {
										v228 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v229 = add_r(v193, splat(8u32 as u32));
								v231 = add64(splat64(v169 as u64), cat_w(v229, R([vdupq_n_u32(0); 1])));
								v232 = v228;
								v233 = and_r(v188, v232);
								v234 = bic_r(v188, v232);
								v236 = bsl_r(v234, splat(0u32 as u32), bsl_r(v233, splat(1u32 as u32), v183));
								{ let i = words1(v229); stj_u32(v188, v236, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v238 = bic_r(v188, v156);
								v239 = any(&v238);
								if v239 {
									v250 = bsl_r(v238, add_r(v182, splat(1u32 as u32)), v182);
									(v181, v182, v183) = (v238, v250, v236);
									continue 'l13;
								} else {
									(v253, v254, v255) = (v157, splat(0u32 as u32), splat(v58 as u32));
									break 'b18;
								}
							} else {
								(v253, v254, v255) = (v157, splat(0u32 as u32), splat(v58 as u32));
								break 'b18;
							}
						} else {
							(v253, v254, v255) = (v157, splat(0u32 as u32), splat(v58 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v256 = any(&v253);
							if v256 {
								v259 = clt_r(v254, splat(v170 as u32));
								v260 = and_r(v253, v259);
								v261 = any(&v260);
								if v261 {
									'b36: {
										v265 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v254));
										v266 = add_r(v265, splat(8u32 as u32));
										v268 = add64(splat64(v169 as u64), cat_w(v266, R([vdupq_n_u32(0); 1])));
										v269 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v260, v266), 1);
										v271 = cne_r(and_r(v269, splat(1u32 as u32)), splat(0u32 as u32));
										v272 = v271;
										v273 = and_r(v260, v272);
										v274 = any(&v273);
										if v274 {
											v279 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v273, v265), 1);
											v281 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v279));
											v284 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v273, v281), 1);
											v285 = add_r(v284, splat(8u32 as u32));
											v288 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v273, v285), 1);
											v289 = bsl_r(v273, v288, v255);
											v290 = (words1(v289)[first(&v273) & 15] as u32);
											v291 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v273, v169, v170, v176, v290, v290);
											v292 = bsl_r(v273, splat(if v291 { u32::MAX } else { 0 }), v271);
											(v295, v296) = (v292, v289);
											break 'b36;
										} else {
											(v295, v296) = (v271, v255);
											break 'b36;
										}
									}
									'b46: {
										v297 = v295;
										v298 = and_r(v260, v297);
										v299 = any(&v298);
										if v299 {
											v301 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v298, v266), 1);
											{ let i = words1(v266); stj_u32(v298, orr_r(v301, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v306 = bic_r(v260, v156);
									v307 = any(&v306);
									if v307 {
										v310 = bsl_r(v306, add_r(v254, splat(1u32 as u32)), v254);
										(v253, v254, v255) = (v306, v310, v296);
										continue 'l18;
									} else {
										(v313, v314, v315) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v313, v314, v315) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v313, v314, v315) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v316 = any(&v313);
								if v316 {
									v319 = clt_r(v314, splat(v170 as u32));
									v320 = and_r(v313, v319);
									v321 = any(&v320);
									if v321 {
										'b47: {
											v325 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v314));
											v326 = add_r(v325, splat(12u32 as u32));
											v329 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v320, v326), 1);
											v330 = ceq_r(v329, splat(0u32 as u32));
											v331 = v330;
											v332 = and_r(v320, v331);
											v333 = add_r(v325, splat(4u32 as u32));
											v336 = ld_u32(base_on(&v332, 0u64.wrapping_add((v169 as u64))), ix_on(v332, v333), 1);
											v339 = bsl_r(v320, and_r(v330, cgt_r(v336, splat(0u32 as u32))), v315);
											v340 = v339;
											v341 = and_r(v320, v340);
											v342 = any(&v341);
											if v342 {
												v345 = (words1(v314)[first(&v341) & 15] as u32);
												v346 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v341, v169, v170, v176, v345);
												v347 = bsl_r(v341, splat(if v346 { u32::MAX } else { 0 }), v339);
												v350 = v347;
												break 'b47;
											} else {
												v350 = v339;
												break 'b47;
											}
										}
										'b59: {
											v351 = v350;
											v352 = and_r(v320, v351);
											v353 = any(&v352);
											if v353 {
												v355 = add_r(v325, splat(8u32 as u32));
												v357 = add64(splat64(v169 as u64), cat_w(v355, R([vdupq_n_u32(0); 1])));
												v358 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v352, v355), 1);
												{ let i = words1(v355); stj_u32(v352, orr_r(v358, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v363 = bic_r(v320, v156);
										v364 = any(&v363);
										if v364 {
											v367 = bsl_r(v363, add_r(v314, splat(1u32 as u32)), v314);
											(v313, v314, v315) = (v363, v367, v339);
											continue 'l28;
										} else {
											(v370, v371) = (v157, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v370, v371) = (v157, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v370, v371) = (v157, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v372 = any(&v370);
									if v372 {
										v375 = clt_r(v371, splat(v170 as u32));
										v376 = and_r(v370, v375);
										v377 = any(&v376);
										if v377 {
											'b60: {
												v381 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v371));
												v382 = add_r(v381, splat(8u32 as u32));
												v385 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v376, v382), 1);
												v388 = cne_r(and_r(v385, splat(8u32 as u32)), splat(0u32 as u32));
												v389 = and_r(v376, v388);
												v390 = any(&v389);
												if v390 {
													v393 = add_r(v381, splat(12u32 as u32));
													{ let i = words1(v393); stj_u32(v389, splat(9u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v399 = bic_r(v376, v156);
											v400 = any(&v399);
											if v400 {
												v403 = bsl_r(v399, add_r(v371, splat(1u32 as u32)), v371);
												(v370, v371) = (v399, v403);
												continue 'l39;
											} else {
												(v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v415 = any(&v406);
										if v415 {
											v424 = clt_r(v407, splat(v170 as u32));
											v425 = and_r(v406, v424);
											v426 = any(&v425);
											if v426 {
												'b73: {
													v430 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v407));
													v433 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v425, v430), 1);
													v434 = add_r(v430, splat(4u32 as u32));
													v437 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v425, v434), 1);
													v438 = add_r(v430, splat(12u32 as u32));
													v441 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v425, v438), 1);
													v443 = cne_r(v441, splat(0u32 as u32));
													v444 = and_r(v425, v443);
													v445 = bic_r(v425, v444);
													v446 = bic_r(v445, v156);
													v447 = any(&v446);
													if v447 {
														v450 = (words1(v407)[first(&v446) & 15] as u32);
														v451 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v446, v169, v170, v176, v450);
														(v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v446, splat(0u32 as u32), v408, v409, v410, v411, v412, v413, v414);
														'l72: loop {
															v473 = any(&v464);
															if v473 {
																v476 = clt_r(v465, v437);
																v477 = and_r(v464, v476);
																v478 = any(&v477);
																if v478 {
																	'b92: {
																		v483 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), add_r(v433, v465)));
																		v486 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v477, v483), 1);
																		v487 = add_r(v486, splat(20u32 as u32));
																		v490 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v477, v487), 1);
																		v492 = ceq_r(v490, splat(0u32 as u32));
																		v493 = and_r(v477, v492);
																		v494 = bsl_r(v493, splat(0u32 as u32), v466);
																		v495 = bic_r(v477, v493);
																		v497 = ceq_r(v490, splat(2u32 as u32));
																		v498 = and_r(v495, v497);
																		v499 = bsl_r(v498, splat(3u32 as u32), v494);
																		v500 = orr_r(v493, v498);
																		v501 = bic_r(v495, v500);
																		v502 = add_r(v486, splat(16u32 as u32));
																		v505 = ld_u32(base_on(&v501, 0u64.wrapping_add((v169 as u64))), ix_on(v501, v502), 1);
																		v507 = ceq_r(v505, splat(4294967295u32 as u32));
																		v508 = and_r(v501, v507);
																		v509 = bic_r(v501, v507);
																		v511 = bsl_r(v509, splat(2u32 as u32), bsl_r(v508, splat(1u32 as u32), v467));
																		v512 = bsl_r(v501, v511, v499);
																		if v451 {
																			v516 = bsl_r(v477, ceq_r(v512, splat(3u32 as u32)), splat(if v451 { u32::MAX } else { 0 }));
																			v519 = v516;
																			break 'b92;
																		} else {
																			v519 = splat(if v451 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v520 = v519;
																		v521 = and_r(v477, v520);
																		v522 = bic_r(v477, v521);
																		v523 = bic_r(v522, v156);
																		v524 = any(&v523);
																		if v524 {
																			'b110: {
																				v527 = ceq_r(v512, splat(0u32 as u32));
																				v528 = and_r(v523, v527);
																				v529 = bic_r(v523, v527);
																				v531 = bsl_r(v528, add_r(v468, splat(1u32 as u32)), v468);
																				v533 = ceq_r(v512, splat(1u32 as u32));
																				v534 = and_r(v529, v533);
																				v535 = bic_r(v529, v533);
																				v537 = bsl_r(v534, add_r(v469, splat(1u32 as u32)), v469);
																				v538 = ceq_r(v512, splat(2u32 as u32));
																				v539 = v538;
																				v540 = and_r(v535, v539);
																				v541 = bic_r(v535, v539);
																				v543 = bsl_r(v540, add_r(v470, splat(1u32 as u32)), v470);
																				v545 = bsl_r(v541, add_r(v471, splat(1u32 as u32)), v471);
																				v546 = and_r(v523, v539);
																				v547 = any(&v546);
																				if v547 {
																					'b117: {
																						v559 = add_r(add_r(v486, splat(48u32 as u32)), splat(4u32 as u32));
																						v562 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v546, v559), 1);
																						v563 = add_r(v486, splat(8u32 as u32));
																						v566 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v546, v563), 1);
																						v567 = ceq_r(v562, v566);
																						v568 = v567;
																						v569 = bic_r(v546, v568);
																						v570 = any(&v569);
																						if v570 {
																							v579 = (words1(v562)[first(&v569) & 15] as u32);
																							v580 = (words1(v566)[first(&v569) & 15] as u32);
																							v581 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v569, v169, v170, v176, v579, v580);
																							v582 = bsl_r(v569, splat(if v581 { u32::MAX } else { 0 }), v567);
																							v585 = v582;
																							break 'b117;
																						} else {
																							v585 = v567;
																							break 'b117;
																						}
																					}
																					v586 = bsl_r(v546, v585, v538);
																					v573 = v586;
																					break 'b110;
																				} else {
																					v573 = v538;
																					break 'b110;
																				}
																			}
																			v574 = v573;
																			v575 = and_r(v523, v574);
																			v577 = bsl_r(v575, add_r(v472, splat(1u32 as u32)), v472);
																			(v550, v551, v552, v553, v554) = (v531, v537, v543, v545, v577);
																			break 'b103;
																		} else {
																			(v550, v551, v552, v553, v554) = (v468, v469, v470, v471, v472);
																			break 'b103;
																		}
																	}
																	v555 = bic_r(v477, v156);
																	v556 = any(&v555);
																	if v556 {
																		v589 = bsl_r(v555, add_r(v465, splat(1u32 as u32)), v465);
																		(v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v555, v589, v512, v511, v550, v551, v552, v553, v554);
																		continue 'l72;
																	} else {
																		(v454, v455, v456, v457, v458, v459, v460) = (v512, v511, v550, v551, v552, v553, v554);
																		break 'b73;
																	}
																} else {
																	(v454, v455, v456, v457, v458, v459, v460) = (v466, v467, v468, v469, v470, v471, v472);
																	break 'b73;
																}
															} else {
																(v454, v455, v456, v457, v458, v459, v460) = (v466, v467, v468, v469, v470, v471, v472);
																break 'b73;
															}
														}
													} else {
														(v454, v455, v456, v457, v458, v459, v460) = (v408, v409, v410, v411, v412, v413, v414);
														break 'b73;
													}
												}
												v461 = bic_r(v425, v156);
												v462 = any(&v461);
												if v462 {
													v593 = bsl_r(v461, add_r(v407, splat(1u32 as u32)), v407);
													(v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v461, v593, v454, v455, v456, v457, v458, v459, v460);
													continue 'l50;
												} else {
													(v417, v418, v419, v420, v421) = (v456, v457, v458, v460, v459);
													break 'b63;
												}
											} else {
												(v417, v418, v419, v420, v421) = (v410, v411, v412, v414, v413);
												break 'b63;
											}
										} else {
											(v417, v418, v419, v420, v421) = (v410, v411, v412, v414, v413);
											break 'b63;
										}
									}
									if v158 {
										v597 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v417));
										v599 = add_r(v597, mul_r(splat(4u32 as u32), v418));
										v601 = add_r(v599, mul_r(splat(4u32 as u32), v419));
										(v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621) = (v157, splat(0u32 as u32), splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v420, splat(0u32 as u32), splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v622 = any(&v604);
												if v622 {
													v633 = clt_r(v605, splat(v170 as u32));
													v634 = and_r(v604, v633);
													v635 = any(&v634);
													if v635 {
														'b93: {
															v639 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v605));
															v642 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v634, v639), 1);
															v643 = add_r(v639, splat(4u32 as u32));
															v646 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v634, v643), 1);
															v647 = add_r(v639, splat(12u32 as u32));
															v650 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v634, v647), 1);
															v652 = cne_r(v650, splat(0u32 as u32));
															v653 = and_r(v634, v652);
															v654 = any(&v653);
															if v654 {
																v658 = bsl_r(v653, add_r(v606, splat(1u32 as u32)), v606);
																v659 = (cx.fp as u64).wrapping_add(20144);
																v660 = (((v659 as u64)) as *const u32).read_unaligned();
																v661 = fla((cx.fp as u64).wrapping_add(45568), 176);
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 16], &v653, 176);
																v663 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, splat(v660 as u32), v605);
																v664 = fla((cx.fp as u64).wrapping_add(51968), 80);
																i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, v663);
																v666 = fla((cx.fp as u64).wrapping_add(64000), 80);
																cpyb((cx.fp as u64).wrapping_add(51968), (cx.fp as u64).wrapping_add(64000), &v653, 80);
																v668 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v664, v605, splat(0u32 as u32));
																v669 = bsl_w(v653, v668, v607);
																v670 = lo::<1, 2>(v669);
																v671 = (((v659 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 16], &v653, 176);
																v673 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, splat(v671 as u32), v605);
																i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, v673);
																cpyb((cx.fp as u64).wrapping_add(51968), (cx.fp as u64).wrapping_add(64000), &v653, 80);
																v676 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v664, v605, splat(1u32 as u32));
																v677 = bsl_w(v653, v676, v608);
																v678 = lo::<1, 2>(v677);
																v679 = ceq_r(v609, splat(0u32 as u32));
																v681 = orr_r(v679, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v670.0[r]), vreinterpretq_s32_u32(v610.0[r])))));
																v682 = ceq_r(v670, v610);
																v686 = orr_r(v681, and_r(v682, clt_r(v678, v611)));
																v687 = and_r(v653, v686);
																v688 = bsl_r(v687, v670, v610);
																v689 = bsl_r(v687, v678, v611);
																v690 = bsl_r(v687, v650, v609);
																(v693, v694, v695, v696, v697, v698, v699) = (v653, v658, v669, v677, v690, v688, v689);
																break 'b93;
															} else {
																(v693, v694, v695, v696, v697, v698, v699) = (v60, v606, v607, v608, v609, v610, v611);
																break 'b93;
															}
														}
														'b105: {
															v700 = bic_r(v634, v693);
															v701 = bic_r(v700, v156);
															v702 = any(&v701);
															if v702 {
																v704 = (words1(v605)[first(&v701) & 15] as u32);
																v705 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v701, v169, v170, v176, v704);
																(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v701, splat(0u32 as u32), v612, v613, v614, v615, v616, v617, v618, v619, v620, v621);
																'l104: loop {
																	v733 = any(&v721);
																	if v733 {
																		v736 = clt_r(v722, v646);
																		v737 = and_r(v721, v736);
																		v738 = any(&v737);
																		if v738 {
																			'b122: {
																				v741 = add_r(v642, v722);
																				v743 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v741));
																				v746 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v737, v743), 1);
																				v747 = add_r(v746, splat(24u32 as u32));
																				v750 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v737, v747), 1);
																				v751 = add_r(v746, splat(48u32 as u32));
																				v752 = add_r(v746, splat(20u32 as u32));
																				v755 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v737, v752), 1);
																				v757 = ceq_r(v755, splat(0u32 as u32));
																				v758 = and_r(v737, v757);
																				v759 = bsl_r(v758, splat(0u32 as u32), v723);
																				v760 = bic_r(v737, v758);
																				v762 = ceq_r(v755, splat(2u32 as u32));
																				v763 = and_r(v760, v762);
																				v764 = bsl_r(v763, splat(3u32 as u32), v759);
																				v765 = orr_r(v758, v763);
																				v766 = bic_r(v760, v765);
																				v767 = add_r(v746, splat(16u32 as u32));
																				v770 = ld_u32(base_on(&v766, 0u64.wrapping_add((v169 as u64))), ix_on(v766, v767), 1);
																				v772 = ceq_r(v770, splat(4294967295u32 as u32));
																				v773 = and_r(v766, v772);
																				v774 = bic_r(v766, v772);
																				v776 = bsl_r(v774, splat(2u32 as u32), bsl_r(v773, splat(1u32 as u32), v724));
																				v777 = bsl_r(v766, v776, v764);
																				if v705 {
																					v781 = bsl_r(v737, ceq_r(v777, splat(3u32 as u32)), splat(if v705 { u32::MAX } else { 0 }));
																					v784 = v781;
																					break 'b122;
																				} else {
																					v784 = splat(if v705 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v785 = v784;
																				v786 = and_r(v737, v785);
																				v787 = bic_r(v737, v786);
																				v788 = bic_r(v787, v156);
																				v789 = any(&v788);
																				if v789 {
																					v791 = add_r(v746, splat(8u32 as u32));
																					v793 = add64(splat64(v169 as u64), cat_w(v791, R([vdupq_n_u32(0); 1])));
																					v794 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v788, v791), 1);
																					(v808, v809, v810) = (v788, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v811 = any(&v808);
																							if v811 {
																								v839 = clt_r(v809, splat(8u32 as u32));
																								v842 = and_r(v839, ceq_r(v810, splat(4294967295u32 as u32)));
																								v843 = and_r(v808, v842);
																								v844 = any(&v843);
																								if v844 {
																									v847 = cne_r(v794, splat(0u32 as u32));
																									v848 = v847;
																									v849 = and_r(v843, v848);
																									v852 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v809)));
																									v855 = ld_u32(base_on(&v849, 0u64.wrapping_add((v169 as u64))), ix_on(v849, v852), 1);
																									v858 = and_r(v847, ceq_r(v855, v794));
																									v859 = and_r(v843, v858);
																									v860 = bsl_r(v859, v809, v810);
																									v861 = bic_r(v843, v156);
																									v862 = any(&v861);
																									if v862 {
																										v866 = bsl_r(v861, add_r(v809, splat(1u32 as u32)), v809);
																										(v808, v809, v810) = (v861, v866, v860);
																										continue 'l125;
																									} else {
																										v813 = v860;
																										break 'b133;
																									}
																								} else {
																									v813 = v810;
																									break 'b133;
																								}
																							} else {
																								v813 = v810;
																								break 'b133;
																							}
																						}
																						'b138: {
																							v814 = add_r(v746, splat(44u32 as u32));
																							{ let i = words1(v814); stj_u32(v788, v813, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v818 = ceq_r(v813, splat(4294967295u32 as u32));
																							v819 = ceq_r(v777, splat(0u32 as u32));
																							v821 = and_r(v818, v819);
																							v822 = and_r(v788, v821);
																							v824 = bsl_r(v822, add_r(v725, splat(1u32 as u32)), v725);
																							v825 = add_r(v746, splat(28u32 as u32));
																							v827 = add64(splat64(v169 as u64), cat_w(v825, R([vdupq_n_u32(0); 1])));
																							v828 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v788, v825), 1);
																							v830 = cgt_r(v828, v726);
																							v831 = and_r(v788, v830);
																							v832 = ld_u32(base_on(&v831, 0u64.wrapping_add((v169 as u64))), ix_on(v831, v825), 1);
																							v833 = bsl_r(v831, v832, v726);
																							v834 = v819;
																							v835 = and_r(v788, v834);
																							v836 = bic_r(v788, v834);
																							v837 = any(&v835);
																							if v837 {
																								v870 = bsl_r(v835, add_r(v727, splat(1u32 as u32)), v727);
																								v872 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v727));
																								{ let i = words1(v872); stj_u32(v835, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v878 = v870;
																								break 'b138;
																							} else {
																								v878 = v727;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v879 = any(&v836);
																							if v879 {
																								'b144: {
																									v882 = ceq_r(v777, splat(1u32 as u32));
																									v883 = and_r(v836, v882);
																									v884 = bic_r(v836, v882);
																									v885 = any(&v883);
																									if v885 {
																										v894 = bsl_r(v883, add_r(v728, splat(1u32 as u32)), v728);
																										v896 = add_r(v597, mul_r(splat(4u32 as u32), v728));
																										{ let i = words1(v896); stj_u32(v883, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v902 = v894;
																										break 'b144;
																									} else {
																										v902 = v728;
																										break 'b144;
																									}
																								}
																								v903 = any(&v884);
																								if v903 {
																									'b157: {
																										v905 = ceq_r(v777, splat(2u32 as u32));
																										v906 = v905;
																										v907 = and_r(v884, v906);
																										v908 = any(&v907);
																										if v908 {
																											'b162: {
																												v911 = add_r(v751, splat(4u32 as u32));
																												v914 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v907, v911), 1);
																												v915 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v907, v791), 1);
																												v916 = ceq_r(v914, v915);
																												v917 = v916;
																												v918 = bic_r(v907, v917);
																												v919 = any(&v918);
																												if v919 {
																													v928 = (words1(v914)[first(&v918) & 15] as u32);
																													v929 = (words1(v915)[first(&v918) & 15] as u32);
																													v930 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v918, v169, v170, v176, v928, v929);
																													v931 = bsl_r(v918, splat(if v930 { u32::MAX } else { 0 }), v916);
																													v934 = v931;
																													break 'b162;
																												} else {
																													v934 = v916;
																													break 'b162;
																												}
																											}
																											v935 = bsl_r(v907, v934, v905);
																											v922 = v935;
																											break 'b157;
																										} else {
																											v922 = v905;
																											break 'b157;
																										}
																									}
																									'b166: {
																										v923 = v922;
																										v924 = and_r(v884, v923);
																										v925 = bic_r(v884, v923);
																										v926 = any(&v924);
																										if v926 {
																											v938 = bsl_r(v924, add_r(v729, splat(1u32 as u32)), v729);
																											v940 = add_r(v599, mul_r(splat(4u32 as u32), v729));
																											{ let i = words1(v940); stj_u32(v924, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v946 = v938;
																											break 'b166;
																										} else {
																											v946 = v729;
																											break 'b166;
																										}
																									}
																									v947 = any(&v925);
																									if v947 {
																										'b173: {
																											v949 = and_r(v925, v906);
																											v950 = bic_r(v925, v906);
																											v951 = any(&v949);
																											if v951 {
																												v955 = bsl_r(v949, add_r(v730, splat(1u32 as u32)), v730);
																												v957 = add_r(v599, mul_r(splat(4u32 as u32), v730));
																												{ let i = words1(v957); stj_u32(v949, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v963 = v955;
																												break 'b173;
																											} else {
																												v963 = v730;
																												break 'b173;
																											}
																										}
																										v964 = any(&v950);
																										if v964 {
																											v967 = bsl_r(v950, add_r(v731, splat(1u32 as u32)), v731);
																											v969 = add_r(v601, mul_r(splat(4u32 as u32), v731));
																											{ let i = words1(v969); stj_u32(v950, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v888, v889, v890, v891) = (v902, v946, v963, v967);
																											break 'b143;
																										} else {
																											(v888, v889, v890, v891) = (v902, v946, v963, v731);
																											break 'b143;
																										}
																									} else {
																										(v888, v889, v890, v891) = (v902, v946, v730, v731);
																										break 'b143;
																									}
																								} else {
																									(v888, v889, v890, v891) = (v902, v729, v730, v731);
																									break 'b143;
																								}
																							} else {
																								(v888, v889, v890, v891) = (v728, v729, v730, v731);
																								break 'b143;
																							}
																						}
																						(v975, v976, v977, v978) = (v788, splat(0u32 as u32), v751, v732);
																						'l145: loop {
																							'b154: {
																								v979 = any(&v975);
																								if v979 {
																									v985 = clt_r(v976, v750);
																									v986 = and_r(v975, v985);
																									v987 = any(&v986);
																									if v987 {
																										'b165: {
																											v992 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v977), 1);
																											v993 = add_r(v977, splat(4u32 as u32));
																											v996 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v993), 1);
																											v997 = add_r(v977, splat(8u32 as u32));
																											v1000 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v997), 1);
																											v1001 = add_r(v977, splat(12u32 as u32));
																											v1004 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v1001), 1);
																											v1005 = add_r(v977, splat(28u32 as u32));
																											v1008 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v1005), 1);
																											v1009 = cne_r(v992, splat(5u32 as u32));
																											v1011 = and_r(v1009, cne_r(v992, splat(7u32 as u32)));
																											v1014 = and_r(v1011, ceq_r(and_r(v1004, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1016 = and_r(v1014, cne_r(v1008, splat(0u32 as u32)));
																											v1017 = v1016;
																											v1018 = and_r(v986, v1017);
																											v1019 = any(&v1018);
																											if v1019 {
																												v1023 = orr_r(v1000, R(core::array::from_fn(|r| vshlq_u32(v1008.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1024 = (words1(v996)[first(&v1018) & 15] as u32);
																												v1025 = (words1(v1023)[first(&v1018) & 15] as u32);
																												v1026 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1018, v169, v172, v174, v1024, v1025);
																												v1027 = bsl_r(v1018, splat(if v1026 { u32::MAX } else { 0 }), v1016);
																												v1030 = v1027;
																												break 'b165;
																											} else {
																												v1030 = v1016;
																												break 'b165;
																											}
																										}
																										v1031 = v1030;
																										v1032 = and_r(v986, v1031);
																										v1034 = bsl_r(v1032, add_r(v978, splat(1u32 as u32)), v978);
																										v1039 = bsl_r(v986, add_r(v977, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1000)))), v977);
																										v1040 = bic_r(v986, v156);
																										v1041 = any(&v1040);
																										if v1041 {
																											v1044 = bsl_r(v1040, add_r(v976, splat(1u32 as u32)), v976);
																											(v975, v976, v977, v978) = (v1040, v1044, v1039, v1034);
																											continue 'l145;
																										} else {
																											(v981, v982) = (v1039, v1034);
																											break 'b154;
																										}
																									} else {
																										(v981, v982) = (v977, v978);
																										break 'b154;
																									}
																								} else {
																									(v981, v982) = (v977, v978);
																									break 'b154;
																								}
																							}
																							if v705 {
																								v1047 = add_r(v981, splat(12u32 as u32));
																								v1049 = add64(splat64(v169 as u64), cat_w(v1047, R([vdupq_n_u32(0); 1])));
																								v1050 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v788, v1047), 1);
																								{ let i = words1(v1047); stj_u32(v788, orr_r(v1050, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v982);
																								break 'b126;
																							} else {
																								(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v982);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v797, v798, v799, v800, v801, v802, v803, v804) = (v725, v726, v727, v728, v729, v730, v731, v732);
																					break 'b126;
																				}
																			}
																			v805 = bic_r(v737, v156);
																			v806 = any(&v805);
																			if v806 {
																				v1056 = bsl_r(v805, add_r(v722, splat(1u32 as u32)), v722);
																				(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v805, v1056, v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																				continue 'l104;
																			} else {
																				(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																				break 'b105;
																			}
																		} else {
																			(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																			break 'b105;
																		}
																	} else {
																		(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																		break 'b105;
																	}
																}
															} else {
																(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v612, v613, v614, v615, v616, v617, v618, v619, v620, v621);
																break 'b105;
															}
														}
														v718 = bic_r(v634, v156);
														v719 = any(&v718);
														if v719 {
															v1060 = bsl_r(v718, add_r(v605, splat(1u32 as u32)), v605);
															(v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621) = (v718, v1060, v694, v695, v696, v697, v698, v699, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717);
															continue 'l74;
														} else {
															(v624, v625, v626, v627, v628, v629, v630) = (v717, v694, v711, v710, v697, v698, v699);
															break 'b85;
														}
													} else {
														(v624, v625, v626, v627, v628, v629, v630) = (v621, v606, v615, v614, v609, v610, v611);
														break 'b85;
													}
												} else {
													(v624, v625, v626, v627, v628, v629, v630) = (v621, v606, v615, v614, v609, v610, v611);
													break 'b85;
												}
											}
											if v158 {
												'b100: {
													(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v624)[last(&v157)] as u32));
													(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v625)[last(&v157)] as u32));
													(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v626)[last(&v157)] as u32));
													(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v417)[last(&v157)] as u32));
													(((v177 as u64)) as *mut u32).write_unaligned(v178);
													(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v157)] as u32));
													(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v597)[last(&v157)] as u32));
													(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v419)[last(&v157)] as u32));
													(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v599)[last(&v157)] as u32));
													(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v157)] as u32));
													(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v601)[last(&v157)] as u32));
													(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v627)[last(&v157)] as u32));
													(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v157)] as u32));
													v1089 = cne_r(v628, splat(0u32 as u32));
													v1090 = and_r(v157, v1089);
													v1091 = any(&v1090);
													if v1091 {
														(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v628)[last(&v1090)] as u32));
														(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v629)[last(&v1090)] as i32));
														(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v630)[last(&v1090)] as u32));
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1102 = v119.wrapping_add(408u64);
												v1104 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1102 as u64)) as *mut u32).write_unaligned(v1104.wrapping_sub(320u32));
												v1108 = cne_r(v625, splat(0u32 as u32));
												v1109 = and_r(v157, v1108);
												v1110 = any(&v1109);
												if v1110 {
													v1112 = v119.wrapping_add(360u64);
													(((v1112 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v628))[last(&v1109)] as u32));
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

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf2f8a8a38042dbb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_sj`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf4b07435774e0b6(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v6, a1);
	v8 = fla((cx.fp as u64).wrapping_add(14080), 80);
	idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v7);
	v10 = fla((cx.fp as u64).wrapping_add(26112), 80);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
	v12 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v8, a1, splat(3u32 as u32));
	return v12;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf50a313f1e82a51(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `wave_gate_gate`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf524eace646214a(cx: Cx) {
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
	ic0369efc3e92fe84(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf9d7e14f6dcd622(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 15] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i196b5fecb32416df(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<1, 2>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i5f32386ca3a32de5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07c8a1674f2ef05(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v42: bool;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v148: u32;
	v6 = k;
	v35 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(v65, v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					(v76, v77, v78) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, v118, v77);
								v121 = bsl_r(v57, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v121, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v77);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v126 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v57, v108);
							if v110 {
								v136 = a2.wrapping_add(((v76.wrapping_mul(v47) as u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v139 = i58d9c517a7903cb7(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v137, splat64(v136 as u64));
								v140 = bsl_r(v109, v139, v78);
								v143 = v140;
								break 'b25;
							} else {
								v143 = v78;
								break 'b25;
							}
						}
						v144 = bsl_r(v132, splat(0u32 as u32), v143);
						v145 = (words1(v144)[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v85, a3, v145);
						if v58 {
							v148 = v76.wrapping_add(1u32);
							if v58 {
								if ((v148 < v45)) {
									(v76, v77, v78) = (v148, v107, v144);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07f444418e51258(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib09915ea77994baa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, splat(0u32 as u32), v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(v42, v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, mul_r(splat(4u32 as u32), v42));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v120 = bsl_r(v89, add_r(v42, splat(1u32 as u32)), v42);
										(v41, v42, v43, v44, v45) = (v89, v120, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `own_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib09c392eb358cae3(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `wv_present`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0edf9eb12c43c67(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v65: R<1>;
	let mut v69: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	'b3: {
		v3 = k;
		v27 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a2 as u64)) as *const u64).read_unaligned();
		v36 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = sub_r(v43, splat(1u32 as u32));
		v45 = (v27 == 4u32);
		if v45 {
			v47 = (v29 == 1u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v45;
			break 'b3;
		}
	}
	'b6: {
		if v50 {
			v52 = i05ee09151cca668d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a3, a5, a6, v44);
			v54 = ge64s(v52, splat64(((v31 as i64)) as u64));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(if v50 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b10: {
		v58 = v57;
		v59 = and_r(v3, v58);
		v60 = bic_r(v3, v59);
		v61 = any(&v60);
		if v61 {
			(v67, v68) = (v60, splat(0u32 as u32));
			'l9: loop {
				'b15: {
					v69 = any(&v67);
					if v69 {
						v85 = clt_r(v68, v44);
						v86 = and_r(v67, v85);
						v87 = any(&v86);
						if v87 {
							v90 = fla((cx.fp as u64).wrapping_add(8960), 128);
							v93 = add64(v90, mul64(cat_w(v68, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
							v94 = ia12f9058a25586e7(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, splat64(a0 as u64), splat64(a1 as u64), a3, a5, a6, v68);
							sta_u64(v93, v86, v94);
							v96 = bic_r(v86, v59);
							v97 = any(&v96);
							if v97 {
								v101 = bsl_r(v96, add_r(v68, splat(1u32 as u32)), v68);
								(v67, v68) = (v96, v101);
								continue 'l9;
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					} else {
						break 'b15;
					}
				}
				v71 = fla((cx.fp as u64).wrapping_add(8960), 128);
				v72 = ifc5aa4a65f43d867(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v60, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v71, v44);
				v73 = ceq_r(v72, splat(0u32 as u32));
				v77 = orr_r(v73, cne_r(and_r(v72, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v78 = and_r(v60, v77);
				v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v80 = orr_r(v59, v78);
				v81 = bic_r(v60, v80);
				v82 = any(&v81);
				if v82 {
					'b22: {
						v105 = sub_r(and_r(v72, splat(268435455u32 as u32)), splat(1u32 as u32));
						v106 = a7;
						v107 = and_r(v81, v106);
						v108 = any(&v107);
						if v108 {
							v112 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
							v115 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v107, v112), 1);
							v117 = bsl_r(v107, cge_r(v105, v115), a7);
							v120 = v117;
							break 'b22;
						} else {
							v120 = a7;
							break 'b22;
						}
					}
					'b25: {
						v121 = v120;
						v122 = and_r(v81, v121);
						v123 = any(&v122);
						if v123 {
							v127 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
							v130 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v122, v127), 1);
							v132 = bsl_r(v122, clt_r(v105, v130), v120);
							v135 = v132;
							break 'b25;
						} else {
							v135 = v120;
							break 'b25;
						}
					}
					'b28: {
						v136 = v135;
						v137 = and_r(v81, v136);
						v138 = any(&v137);
						if v138 {
							v140 = add_r(splat(v36 as u32), a4);
							v144 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v137, v140), 4);
							v145 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, a0, v144);
							v147 = lda_u64(add64(v145, splat64(600u64 as u64)), v137);
							v153 = lda_u32(add64(v145, add64(v147, cat_w(mul_r(splat(4u32 as u32), v105), R([vdupq_n_u32(0); 1])))), v137);
							v155 = bsl_r(v137, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v153.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v135);
							v158 = v155;
							break 'b28;
						} else {
							v158 = v135;
							break 'b28;
						}
					}
					v159 = bsl_r(v81, v158, v79);
					v65 = v159;
					break 'b10;
				} else {
					v65 = v79;
					break 'b10;
				}
			}
		} else {
			v65 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v65;
}

