//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_encruns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfab3daec32db106(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v21 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v30 = a0.wrapping_add(240u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		if ((v21 > 1u32)) {
			v36 = v21;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		v37 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v39 = fla(cx.fp as u64 + 12288, 32);
		v40 = add_r(splat(v23 as u32), v37);
		v41 = fla(cx.fp as u64 + 13312, 32);
		i516c7fec21ac0dc9(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v30, v40, 0u32, 0u32);
		v43 = fla(cx.fp as u64 + 22016, 32);
		cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 22016), &v1, 32);
		cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 13312), &v1, 32);
		v46 = mul_r(splat(4u32 as u32), v37);
		v49 = add_r(splat(v25 as u32), mul_r(v46, splat(v27.wrapping_add(1u32) as u32)));
		v52 = add_r(splat(v29 as u32), mul_r(mul_r(splat(8u32 as u32), v37), splat(v27 as u32)));
		v54 = ceq_r(v38, splat(0u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = fla(cx.fp as u64 + 16896, 104);
			cpy(at((cx.fp as u64 + 16896), iota(0), 104), [(v30 as u64); 8], &v55, 104);
			v60 = fla(cx.fp as u64 + 16936, 104);
			v61 = ld_u32(((cx.fp as u64 + 16936)) as *const u8, iota(0), 104);
			v62 = fla(cx.fp as u64 + 16992, 104);
			v63 = ld_u32(((cx.fp as u64 + 16992)) as *const u8, iota(0), 104);
			v70 = add_r(add_r(v61, mul_r(add_r(mul_r(add_r(mul_r(v40, v63), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
			v73 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v55, v70), 1);
			v75 = add_r(v49, mul_r(splat(4u32 as u32), v73));
			{ let i = words1(v75); stj_u32(v55, splat(v27 as u32), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v81 = mul_r(v38, splat(128u32 as u32));
	v82 = add_r(v81, splat(128u32 as u32));
	v84 = clt_r(splat(v27 as u32), v82);
	v85 = bic_r(v1, v84);
	v86 = bsl_r(v85, v82, splat(v27 as u32));
	v88 = cge_r(v81, v86);
	v89 = and_r(v1, v88);
	v90 = bic_r(v1, v89);
	v91 = any(&v90);
	if v91 {
		'b11: {
			v93 = fla(cx.fp as u64 + 16896, 104);
			cpy(at((cx.fp as u64 + 16896), iota(0), 104), [(v30 as u64); 8], &v90, 104);
			v95 = fla(cx.fp as u64 + 16932, 104);
			v96 = ld_u32(((cx.fp as u64 + 16932)) as *const u8, iota(0), 104);
			v97 = fla(cx.fp as u64 + 16984, 104);
			v98 = ld_u32(((cx.fp as u64 + 16984)) as *const u8, iota(0), 104);
			v105 = add_r(add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(v40, v98), v38), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32));
			v108 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v90, v105), 1);
			v110 = cgt_r(v81, splat(0u32 as u32));
			v111 = and_r(v90, v110);
			v112 = bic_r(v90, v110);
			v113 = any(&v111);
			if v113 {
				v117 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v111, splat64(a0 as u64), v39, sub_r(v81, splat(1u32 as u32)));
				v120 = v117;
				break 'b11;
			} else {
				v120 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v121 = bsl_w(v112, splat64((0i64 as i64) as u64), v120);
		(v123, v124, v125, v126) = (v90, v81, v121, v108);
		'l12: loop {
			v127 = any(&v123);
			if v127 {
				v130 = clt_r(v124, v86);
				v131 = and_r(v123, v130);
				v132 = any(&v131);
				if v132 {
					'b19: {
						v135 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v131, splat64(a0 as u64), v39, v124);
						v136 = ceq_r(v124, splat(0u32 as u32));
						v139 = orr_r(v136, ne64(v135, v125));
						v140 = and_r(v131, v139);
						v141 = any(&v140);
						if v141 {
							v145 = add_r(v49, mul_r(splat(4u32 as u32), v126));
							{ let i = words1(v145); stj_u32(v140, v124, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v150 = add_r(v52, mul_r(splat(8u32 as u32), v126));
							{ let i = words1(v150); stj_u64(v140, v135, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v155 = bsl_r(v140, add_r(v126, splat(1u32 as u32)), v126);
							v158 = v155;
							break 'b19;
						} else {
							v158 = v126;
							break 'b19;
						}
					}
					v159 = bsl_w(v131, v135, v125);
					v160 = bic_r(v131, v89);
					v161 = any(&v160);
					if v161 {
						v164 = bsl_r(v160, add_r(v124, splat(1u32 as u32)), v124);
						(v123, v124, v125, v126) = (v160, v164, v159, v158);
						continue 'l12;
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

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfae45c222d288eb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v17 = add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1])));
			v18 = lda_u32(v17, v0);
			v19 = ceq_r(v18, splat(6u32 as u32));
			v22 = orr_r(v19, ceq_r(v18, splat(8u32 as u32)));
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				v30 = lda_u32(v17, v23);
				v32 = ceq_r(v30, splat(4u32 as u32));
				v33 = bic_r(v23, v32);
				v35 = ceq_r(v30, splat(7u32 as u32));
				v36 = bic_r(v33, v35);
				v38 = ceq_r(v30, splat(8u32 as u32));
				v39 = bic_r(v36, v38);
				v43 = bsl_r(v23, bsl_r(v33, bsl_r(v36, bsl_r(v39, v30, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
				v28 = v43;
				break 'b5;
			} else {
				v28 = splat(5u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i40409016b43e81e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfbca435a49c6f0c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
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

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfbda742bb5ae126(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v109: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: i64;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: i64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: i64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	v4 = k;
	v13 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v13 as u64) as *mut u8, 248); }
	v15 = (cx.fp as u64 + 88);
	v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
	if v16 {
		v18 = v13.wrapping_add(96u64);
		v19 = (cx.fp as u64 + 12800);
		{ let f = [(v18 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v19 as u64) as *mut u8, 64); }
		return ;
	} else {
		'b5: {
			v22 = (cx.fp as u64 + 7936);
			v23 = (cx.fp as u64 + 84);
			v24 = (((v23 as u64)) as *const u32).read_unaligned();
			v25 = (((v13 as u64)) as *const i64).read_unaligned();
			v26 = (cx.fp as u64 + 15360);
			(((v26 as u64)) as *mut u32).write_unaligned(0u32);
			v28 = (cx.fp as u64 + 15364);
			(((v28 as u64)) as *mut u32).write_unaligned(0u32);
			v30 = (cx.fp as u64 + 15368);
			(((v30 as u64)) as *mut u32).write_unaligned(0u32);
			v32 = (cx.fp as u64 + 15372);
			(((v32 as u64)) as *mut u32).write_unaligned(0u32);
			v34 = (cx.fp as u64 + 15376);
			(((v34 as u64)) as *mut u32).write_unaligned(v24);
			v36 = (cx.fp as u64 + 15384);
			(((v36 as u64)) as *mut i64).write_unaligned(v25);
			v38 = (cx.fp as u64 + 15392);
			(((v38 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v40 = (cx.fp as u64 + 15400);
			(((v40 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v42 = (cx.fp as u64 + 15408);
			(((v42 as u64)) as *mut u64).write_unaligned(1u64);
			v44 = (cx.fp as u64 + 15416);
			(((v44 as u64)) as *mut u64).write_unaligned(0u64);
			v46 = (cx.fp as u64 + 17408);
			{ let f = [(v26 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v46 as u64) as *mut u8, 64); }
			v48 = (cx.fp as u64 + 9984);
			{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 64); }
			{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v22 as u64) as *mut u8, 64); }
			v51 = (cx.fp as u64 + 200);
			v52 = (((v51 as u64)) as *const u64).read_unaligned();
			v53 = (cx.fp as u64 + 208);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			v55 = v52.wrapping_add(v54);
			v56 = (cx.fp as u64 + 216);
			v57 = (((v56 as u64)) as *const u64).read_unaligned();
			v58 = (cx.fp as u64 + 224);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = v57.wrapping_add(v59);
			v61 = (cx.fp as u64 + 192);
			v62 = (((v61 as u64)) as *const u64).read_unaligned();
			if ((v55 < v62)) {
				v67 = v55;
				break 'b5;
			} else {
				v67 = v62;
				break 'b5;
			}
		}
		'b8: {
			v68 = (cx.fp as u64 + 232);
			v69 = (((v68 as u64)) as *const u64).read_unaligned();
			if ((v69 < v67)) {
				v72 = (((v68 as u64)) as *const u64).read_unaligned();
				v75 = v72;
				break 'b8;
			} else {
				v75 = v67;
				break 'b8;
			}
		}
		'b13: {
			v76 = (cx.fp as u64 + 240);
			v77 = (((v76 as u64)) as *const u64).read_unaligned();
			if ((v77 == v60)) {
				v80 = (((v76 as u64)) as *const u64).read_unaligned();
				if ((v80 < v75)) {
					(((v22 as u64)) as *mut u32).write_unaligned(4u32);
					v85 = (cx.fp as u64 + 7940);
					v86 = (cx.fp as u64 + 168);
					v87 = (((v86 as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v87);
					v89 = (cx.fp as u64 + 7944);
					v90 = (cx.fp as u64 + 172);
					v91 = (((v90 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(v91);
					v93 = (cx.fp as u64 + 7948);
					v94 = (((v23 as u64)) as *const u32).read_unaligned();
					(((v93 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v99 = (cx.fp as u64 + 7984);
					v100 = (((v56 as u64)) as *const u64).read_unaligned();
					(((v99 as u64)) as *mut u64).write_unaligned(v100);
					v102 = (cx.fp as u64 + 7992);
					v103 = (((v58 as u64)) as *const u64).read_unaligned();
					(((v102 as u64)) as *mut u64).write_unaligned(v103);
					v105 = (cx.fp as u64 + 12800);
					{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v105 as u64) as *mut u8, 64); }
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v109 = (((v76 as u64)) as *const u64).read_unaligned();
		if ((v109 == v55)) {
			(((v22 as u64)) as *mut u32).write_unaligned(2u32);
			v113 = (cx.fp as u64 + 7940);
			v114 = (cx.fp as u64 + 160);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			(((v113 as u64)) as *mut u32).write_unaligned(v115);
			v117 = (cx.fp as u64 + 7944);
			v118 = (cx.fp as u64 + 164);
			v119 = (((v118 as u64)) as *const u32).read_unaligned();
			(((v117 as u64)) as *mut u32).write_unaligned(v119);
			v121 = (cx.fp as u64 + 7948);
			v122 = (cx.fp as u64 + 80);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			(((v121 as u64)) as *mut u32).write_unaligned(v123);
			v125 = (cx.fp as u64 + 7984);
			v126 = (((v51 as u64)) as *const u64).read_unaligned();
			(((v125 as u64)) as *mut u64).write_unaligned(v126);
			v128 = (cx.fp as u64 + 7992);
			v129 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v128 as u64)) as *mut u64).write_unaligned(v129);
			v131 = (cx.fp as u64 + 12800);
			{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v131 as u64) as *mut u8, 64); }
			return ;
		} else {
			'b20: {
				v134 = (((v76 as u64)) as *const u64).read_unaligned();
				v135 = (((v68 as u64)) as *const u64).read_unaligned();
				if ((v134 == v135)) {
					v138 = (((v68 as u64)) as *const u64).read_unaligned();
					v139 = (((v61 as u64)) as *const u64).read_unaligned();
					if ((v138 < v139)) {
						(((v22 as u64)) as *mut u32).write_unaligned(3u32);
						v144 = (cx.fp as u64 + 7940);
						v145 = (cx.fp as u64 + 176);
						v146 = (((v145 as u64)) as *const u32).read_unaligned();
						(((v144 as u64)) as *mut u32).write_unaligned(v146);
						v148 = (cx.fp as u64 + 7960);
						v149 = (cx.fp as u64 + 24);
						v150 = (((v149 as u64)) as *const i64).read_unaligned();
						(((v148 as u64)) as *mut i64).write_unaligned(v150);
						v152 = (cx.fp as u64 + 7968);
						v153 = (cx.fp as u64 + 32);
						v154 = (((v153 as u64)) as *const i64).read_unaligned();
						(((v152 as u64)) as *mut i64).write_unaligned(v154);
						v156 = (cx.fp as u64 + 7976);
						v157 = (cx.fp as u64 + 184);
						v158 = (((v157 as u64)) as *const i64).read_unaligned();
						(((v156 as u64)) as *mut i64).write_unaligned(v158);
						v160 = (cx.fp as u64 + 7984);
						v161 = (((v68 as u64)) as *const u64).read_unaligned();
						(((v160 as u64)) as *mut u64).write_unaligned(v161);
						v163 = (cx.fp as u64 + 12800);
						{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v163 as u64) as *mut u8, 64); }
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v22 as u64)) as *mut u32).write_unaligned(1u32);
			v168 = (cx.fp as u64 + 7940);
			v169 = (cx.fp as u64 + 160);
			v170 = (((v169 as u64)) as *const u32).read_unaligned();
			(((v168 as u64)) as *mut u32).write_unaligned(v170);
			v172 = (cx.fp as u64 + 7984);
			v173 = (((v61 as u64)) as *const u64).read_unaligned();
			(((v172 as u64)) as *mut u64).write_unaligned(v173);
			v175 = (cx.fp as u64 + 12800);
			{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v175 as u64) as *mut u8, 64); }
			return ;
		}
	}
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfc539cbb13f2651(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v77: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v79: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a2)[first(&v3)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a3)[first(&v3)] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v34 = fla(cx.fp as u64 + 6400, 352);
				v36 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
				v37 = fla(cx.fp as u64 + 17664, 352);
				v38 = any(&v21);
				if v38 {
					i53238745dc903850(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v36);
					v45 = fla(cx.fp as u64 + 59392, 352);
					cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 59392), &v3, 352);
					break 'b6;
				} else {
					idba1a422415b611a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v18, a1, 0u32, v36);
					v49 = fla(cx.fp as u64 + 59392, 352);
					cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 59392), &v3, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 17664), &v3, 352);
			v53 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v34);
			(v55, v56, v57, v58) = (v3, v53, v8, splat(if v17 { u32::MAX } else { 0 }));
			'l7: loop {
				'b12: {
					v59 = any(&v55);
					if v59 {
						v67 = cne_r(v56, splat(4294967295u32 as u32));
						v68 = and_r(v55, v67);
						v69 = any(&v68);
						if v69 {
							(v74, v75, v76) = (v68, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l13: loop {
								'b18: {
									v77 = any(&v74);
									if v77 {
										v90 = and_r(clt_r(v75, splat(4u32 as u32)), v76);
										v91 = and_r(v74, v90);
										v92 = any(&v91);
										if v92 {
											v95 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v91, a0, a1, v56, v75);
											v99 = lda_u64(add64(a2, mul64(cat_w(v75, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v91);
											v101 = bsl_r(v91, eq64(v95, v99), v76);
											v102 = bic_r(v91, v57);
											v103 = any(&v102);
											if v103 {
												v107 = bsl_r(v102, add_r(v75, splat(1u32 as u32)), v75);
												(v74, v75, v76) = (v102, v107, v101);
												continue 'l13;
											} else {
												v79 = v101;
												break 'b18;
											}
										} else {
											v79 = v76;
											break 'b18;
										}
									} else {
										v79 = v76;
										break 'b18;
									}
								}
								'b23: {
									v80 = bic_r(v68, v57);
									v82 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
									v83 = and_r(v80, v82);
									v84 = bic_r(v80, v83);
									v85 = bic_r(v84, v57);
									v86 = any(&v85);
									if v86 {
										v110 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, a1, v56, splat(4u32 as u32));
										sta_u32(a3, v85, (lo::<1, 2>(v110)));
										v113 = add64(a3, splat64(4u64 as u64));
										v114 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, a1, v56, splat(5u32 as u32));
										sta_u32(v113, v85, (lo::<1, 2>(v114)));
										v117 = add64(a3, splat64(8u64 as u64));
										v118 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, a1, v56, splat(6u32 as u32));
										sta_u32(v117, v85, (lo::<1, 2>(v118)));
										v121 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v58);
										v122 = orr_r(v57, v85);
										(v125, v126) = (v122, v121);
										break 'b23;
									} else {
										(v125, v126) = (v57, v58);
										break 'b23;
									}
								}
								v127 = bic_r(v68, v125);
								v128 = any(&v127);
								if v128 {
									v130 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v127, v34);
									v131 = bsl_r(v127, v130, v56);
									(v55, v56, v57, v58) = (v127, v131, v125, v126);
									continue 'l7;
								} else {
									(v61, v62) = (v125, v126);
									break 'b12;
								}
							}
						} else {
							(v61, v62) = (v57, v58);
							break 'b12;
						}
					} else {
						(v61, v62) = (v57, v58);
						break 'b12;
					}
				}
				v63 = bic_r(v3, v61);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v62);
				v42 = v64;
				break 'b5;
			}
		} else {
			v40 = i218068fbe6bfc66f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, v22, v27);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic00ec2c2831bb3eb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v225: R<2>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v250: R<1>;
	let mut v271: R<2>;
	let mut v275: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 48128);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v8, v99);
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
		v110 = and_r(v8, v109);
		v111 = bic_r(v8, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v64, v127);
			v130 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, splat64(v125 as u64), splat64(v128 as u64), v92, v130, v132);
			v134 = mul_r(splat(8u32 as u32), v92);
			v137 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v137), 1);
			v141 = ceq_r(v133, splat(4294967295u32 as u32));
			v144 = orr_r(v141, ceq_r(v140, splat(268435455u32 as u32)));
			v145 = and_r(v111, v144);
			v146 = orr_r(v110, v145);
			v147 = bic_r(v111, v146);
			v148 = any(&v147);
			if v148 {
				v153 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(5u32 as u32))));
				v155 = add64(splat64(v128 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
				v156 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v153), 1);
				v159 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(0u32 as u32))));
				v162 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v159), 1);
				v163 = mul_r(splat(8u32 as u32), v162);
				v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(2u32 as u32))));
				v169 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v166), 1);
				v172 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(1u32 as u32))));
				v175 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v172), 1);
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(1u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v178), 1);
				v183 = ceq_r(v156, splat(6u32 as u32));
				v184 = bic_r(v147, v183);
				v185 = bsl_r(v184, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
				v186 = add_r(splat(2u32 as u32), v133);
				v190 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v147, v186), 4);
				v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v190);
				(v194, v195) = (v147, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v196 = any(&v194);
						if v196 {
							v212 = clt_r(v195, v181);
							v213 = and_r(v194, v212);
							v214 = any(&v213);
							if v214 {
								'b23: {
									v217 = id1c0f2146ce7f6f3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v213, v64, v169, v175, v195);
									v218 = add_r(v195, splat(1u32 as u32));
									v220 = clt_r(v218, v181);
									v221 = and_r(v213, v220);
									v222 = any(&v221);
									if v222 {
										v225 = fla(cx.fp as u64 + 23296, 128);
										sta_u64(add64(v225, mul64(cat_w(v195, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v221, v217);
										break 'b23;
									} else {
										break 'b23;
									}
								}
								v232 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v235 = and_r(v232, ceq_r(v218, v181));
								v236 = and_r(v213, v235);
								v239 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(2u32 as u32))));
								v242 = ld_u32(base_on(&v236, 0u64.wrapping_add((v128 as u64))), ix_on(v236, v239), 1);
								ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v213, v191, v140, v195, bsl_w(v236, cat_w(sub_r(splat(4294967295u32 as u32), v242), R([vdupq_n_u32(0); 1])), v217));
								v247 = bic_r(v213, v146);
								v248 = any(&v247);
								if v248 {
									v250 = bsl_r(v247, v218, v195);
									(v194, v195) = (v247, v250);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v198 = v185;
					v200 = lda_u64(add64(v191, splat64(600u64 as u64)), v147);
					v205 = add64(v191, add64(v200, cat_w(mul_r(splat(4u32 as u32), v140), R([vdupq_n_u32(0); 1]))));
					v206 = v198;
					sta_u32(v205, v147, v206);
					i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v147, v191, v140, v206);
					if ((v132 != 4u32)) {
						return ;
					} else {
						if v148 {
							'b30: {
								v255 = fla(cx.fp as u64 + 27392, 48);
								v256 = v78.wrapping_add(40u64);
								v257 = (((v256 as u64)) as *const u32).read_unaligned();
								v258 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v257);
								v259 = fla(cx.fp as u64 + 28928, 48);
								v261 = splat(if ((v128 == v128)) { u32::MAX } else { 0 });
								v262 = bic_r(v147, v261);
								v264 = splat(if ((v258 == v258)) { u32::MAX } else { 0 });
								v265 = bic_r(v147, v264);
								v266 = orr_r(v262, v265);
								v267 = any(&v266);
								if v267 {
									i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v78, splat64(v128 as u64), splat64(v258 as u64), 2u32, v130, v132);
									v271 = fla(cx.fp as u64 + 34304, 48);
									cpyb((cx.fp as u64 + 28928), (cx.fp as u64 + 34304), &v147, 48);
									break 'b30;
								} else {
									ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v78, v128, v258, 2u32, v130, v132);
									v275 = (cx.fp as u64 + 34304);
									cpy(at((cx.fp as u64 + 28928), iota(0), 48), [(v275 as u64); 8], &v147, 48);
									break 'b30;
								}
							}
							cpyb((cx.fp as u64 + 27392), (cx.fp as u64 + 28928), &v147, 48);
							v279 = (((v256 as u64)) as *const u32).read_unaligned();
							v280 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v279);
							v281 = fla(cx.fp as u64 + 23296, 128);
							v282 = sub_r(v181, splat(1u32 as u32));
							v283 = R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							ib3fb15d6fe07759f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, splat64(v64 as u64), splat64(v125 as u64), v255, splat64(v280 as u64), v133, v281, v282, splat(if true { u32::MAX } else { 0 }), orr_r(v283, add_r(v140, splat(1u32 as u32))));
							v288 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v289 = bic_r(v147, v288);
							{ let i = words1(v153); stj_u32(v147, bsl_r(v289, splat(4u32 as u32), splat(3u32 as u32)), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v293 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v294 = and_r(v147, v293);
							v295 = any(&v294);
							if v295 {
								v297 = (((v256 as u64)) as *const u32).read_unaligned();
								v298 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v294, v64, v297);
								v300 = (((v128.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								if2089b7461c2d26c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v294, splat64(v298 as u64), splat(v300 as u32), v133, v191, v140);
								return ;
							} else {
								return ;
							}
						} else {
							return ;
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

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0acf8f5b7f70de7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i3b23b8233d50ec74(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i3b91dc058789d163(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `row_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0afd5331d291a7b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v25: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = clt_r(v18, splat(v13 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v36 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v30, v18), 1);
					v37 = v36;
					v38 = i41b58f88f7c1bbc8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, v37);
					v39 = i41b58f88f7c1bbc8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v30, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v19);
					v45 = orr_r(v20, v42);
					v46 = bic_r(v30, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v46, v51, v44, v45);
						continue 'l1;
					} else {
						(v23, v24) = (v45, v44);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v1, v23);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
	}
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0b8790403cc6c06(cx: Cx) {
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
	i498bb9783aa60e21(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0cfca115ae16fff(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32(add64(a1, splat64(328u64 as u64)), v2);
			v22 = ceq_r(v21, splat(4294967295u32 as u32));
			v23 = v22;
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				v32 = lda_u32(add64(a0, splat64(488u64 as u64)), v24);
				v37 = lda_u32(add64(a0, cat_w(add_r(v32, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v24);
				v41 = lda_u32(add64(a0, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v43 = bsl_r(v24, ceq_r(v41, v21), v22);
				v29 = v43;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = i2517d294bafcf67e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic13463d04c5ad273(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v24: R<1>;
	let mut v62: R<1>;
	v1 = k;
	v5 = 0u32;
	v6 = R([vdupq_n_u32(0); 1]);
	(v13, v14, v15, v16, v17, v18) = (v1, splat(0u32 as u32), splat(v5 as u32), a1, splat(v5 as u32), v6);
	'l1: loop {
		'b6: {
			v19 = any(&v13);
			if v19 {
				v28 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v30 = clt_r(v14, splat(v28 as u32));
				v31 = and_r(v13, v30);
				v32 = any(&v31);
				if v32 {
					v36 = add_r(splat(64u32 as u32), mul_r(v14, splat(16u32 as u32)));
					v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v36), 1);
					v40 = bsl_r(v31, v39, v15);
					v41 = ceq_r(v40, splat(32u32 as u32));
					v42 = v41;
					v43 = and_r(v31, v42);
					v45 = bsl_r(v43, sub_r(v16, splat(1u32 as u32)), v16);
					v48 = bsl_r(v43, ceq_r(v16, splat(0u32 as u32)), v41);
					v49 = and_r(v31, v48);
					v50 = add_r(v36, splat(8u32 as u32));
					v53 = ld_u8(base_on(&v49, 0u64.wrapping_add((a0 as u64))), ix_on(v49, v50), 1);
					v55 = bsl_r(v49, v53, v17);
					v56 = orr_r(v18, v49);
					v57 = bic_r(v31, v56);
					v58 = any(&v57);
					if v58 {
						v62 = bsl_r(v57, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16, v17, v18) = (v57, v62, v40, v45, v55, v56);
						continue 'l1;
					} else {
						(v21, v22, v23) = (v56, v45, v55);
						break 'b6;
					}
				} else {
					(v21, v22, v23) = (v18, v16, v17);
					break 'b6;
				}
			} else {
				(v21, v22, v23) = (v18, v16, v17);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v21);
		return bsl_r(v24, v22, v23);
	}
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic14bacb1e84bcdb9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: i32;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v57: u64;
	let mut v58: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v92: R<1>;
	let mut v94: u32;
	let mut v98: u32;
	let mut v100: u64;
	let mut v101: R<1>;
	let mut v105: R<2>;
	let mut v106: i32;
	let mut v95: R<2>;
	let mut v115: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v18 = i274e302d21843019(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v20 = ceq_r(v18, R([vdupq_n_u32(0); 1]));
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v28 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v26 < v28)) {
					v36 = v26;
					break 'b6;
				} else {
					v36 = v28;
					break 'b6;
				}
			}
			(v38, v39, v40, v41, v42) = (v22, splat(0u32 as u32), splat(v16 as u32), splat(0u32 as u32), v21);
			'l7: loop {
				'b12: {
					v43 = any(&v38);
					if v43 {
						v51 = clt_r(v39, splat(v36 as u32));
						v52 = and_r(v38, v51);
						v53 = any(&v52);
						if v53 {
							'b17: {
								v57 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v58 = mul_r(splat(4u32 as u32), v39);
								v63 = ld_u32((0u64.wrapping_add((v57 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v52, v58), 1);
								v64 = bsl_r(v52, v63, v40);
								v65 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v64.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v66 = v65;
								v67 = and_r(v52, v66);
								v68 = any(&v67);
								if v68 {
									v71 = i0194566b68d99665(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, splat64(a0 as u64), a1, a2, splat64(a3 as u64), v39, a4);
									v72 = bsl_r(v67, v71, v65);
									v75 = v72;
									break 'b17;
								} else {
									v75 = v65;
									break 'b17;
								}
							}
							v76 = v75;
							v77 = and_r(v52, v76);
							v78 = bsl_r(v77, splat(0u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v52, v79);
							v81 = any(&v80);
							if v81 {
								v84 = bsl_r(v80, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41, v42) = (v80, v84, v64, v78, v79);
								continue 'l7;
							} else {
								(v45, v46) = (v79, v78);
								break 'b12;
							}
						} else {
							(v45, v46) = (v42, v41);
							break 'b12;
						}
					} else {
						(v45, v46) = (v42, v41);
						break 'b12;
					}
				}
				v47 = bic_r(v22, v45);
				v48 = any(&v47);
				if v48 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v48 {
									if ((0u32 < a4)) {
										v94 = 0u32;
										'l28: loop {
											v95 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, a1, a2, v94);
											ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, splat64(a5 as u64), a6, splat(v94 as u32), v95);
											if v48 {
												v115 = v94.wrapping_add(1u32);
												if v48 {
													if ((v115 < a4)) {
														v94 = v115;
														continue 'l28;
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
							v98 = ((-1i64 as i32) as u32);
							v100 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v101 = mul_r(splat(4u32 as u32), a6);
							v105 = add64(splat64(a5 as u64), add64(splat64(v100 as u64), cat_w(v101, R([vdupq_n_u32(0); 1]))));
							v106 = (v98 as i32);
							{ let i = words1(v101); stj_u32(v47, splat(v106 as u32), |j| ((0u64.wrapping_add((v100 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i3714e75390497d69(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v47, a5, a6, v106);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v92 = bsl_r(v47, splat(1u32 as u32), v46);
					v32 = v92;
					break 'b5;
				} else {
					v32 = v46;
					break 'b5;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1604c0999bfca0b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	'b3: {
		v2 = k;
		v16 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<1, 2>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<1, 2>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<1, 2>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = i0ace24770fe25b37(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1941d70578c9e0d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1aa3ebc395c6001(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v169: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a2), 1);
		v37 = ceq_r(v36, splat(1u32 as u32));
		v40 = orr_r(v37, ceq_r(v36, splat(2u32 as u32)));
		v41 = and_r(v5, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i5faffbc28f301949(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, a0, a2, false, a3, a4);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v5, v47);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v53 = ceq_r(v36, splat(7u32 as u32));
				v54 = and_r(v49, v53);
				v55 = bic_r(v49, v53);
				v56 = any(&v54);
				if v56 {
					v61 = i12615921e1cbea56(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v54, a0, a1, a2);
					v62 = v61;
					v63 = bic_r(v54, v62);
					v64 = bsl_r(v63, splat(0u32 as u32), splat(1u32 as u32));
					v67 = v64;
					break 'b9;
				} else {
					v67 = splat(v13 as u32);
					break 'b9;
				}
			}
			'b14: {
				v68 = any(&v55);
				if v68 {
					'b15: {
						v70 = ceq_r(v36, splat(4u32 as u32));
						v71 = v70;
						v72 = and_r(v55, v71);
						v73 = any(&v72);
						if v73 {
							v84 = add_r(a2, splat(12u32 as u32));
							v87 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v72, v84), 1);
							v91 = bsl_r(v72, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v70);
							v94 = v91;
							break 'b15;
						} else {
							v94 = v70;
							break 'b15;
						}
					}
					'b23: {
						v95 = v94;
						v96 = and_r(v55, v95);
						v97 = bic_r(v55, v95);
						v98 = any(&v96);
						if v98 {
							'b24: {
								v100 = i9fedbc40d6643307(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, 0u32);
								v101 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
								v102 = v101;
								v103 = and_r(v96, v102);
								v104 = any(&v103);
								if v104 {
									v110 = i9fedbc40d6643307(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v103, a0, a2, 1u32);
									v112 = bsl_r(v103, ceq_r(v110, R([vdupq_n_u32(0); 1])), v101);
									v115 = v112;
									break 'b24;
								} else {
									v115 = v101;
									break 'b24;
								}
							}
							v116 = v115;
							v117 = bic_r(v96, v116);
							v119 = bsl_r(v96, bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)), v67);
							v107 = v119;
							break 'b23;
						} else {
							v107 = v67;
							break 'b23;
						}
					}
					v108 = any(&v97);
					if v108 {
						'b29: {
							v123 = orr_r(ceq_r(v36, splat(3u32 as u32)), v70);
							v124 = and_r(v97, v123);
							v125 = bic_r(v97, v123);
							v126 = any(&v124);
							if v126 {
								v129 = i79c373202ead8de8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v124, a0, a2, true, 0u64, 0u32);
								v130 = cgt_r(v129, splat(0u32 as u32));
								v131 = add_r(a2, splat(12u32 as u32));
								v134 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v124, v131), 1);
								v138 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v141 = cne_r(and_r(v130, splat(1)), v138);
								v142 = bic_r(v124, v141);
								v144 = bsl_r(v124, bsl_r(v142, splat(0u32 as u32), splat(1u32 as u32)), v107);
								v147 = v144;
								break 'b29;
							} else {
								v147 = v107;
								break 'b29;
							}
						}
						v148 = any(&v125);
						if v148 {
							v150 = add_r(a2, splat(12u32 as u32));
							v153 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v125, v150), 1);
							v154 = and_r(v153, splat(255u32 as u32));
							v156 = i709d52a5e9231230(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, a0, add_r(a2, splat(32u32 as u32)));
							v158 = i709d52a5e9231230(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, a0, add_r(a2, splat(48u32 as u32)));
							v159 = ib3f1a1786111700a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, v154, v156, v158);
							v160 = v159;
							v161 = bic_r(v125, v160);
							v163 = bsl_r(v125, bsl_r(v161, splat(0u32 as u32), splat(1u32 as u32)), v147);
							v76 = v163;
							break 'b14;
						} else {
							v76 = v147;
							break 'b14;
						}
					} else {
						v76 = v107;
						break 'b14;
					}
				} else {
					v76 = v67;
					break 'b14;
				}
			}
			'b20: {
				v77 = ceq_r(v76, splat(1u32 as u32));
				v80 = and_r(v77, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
				v81 = and_r(v49, v80);
				v82 = any(&v81);
				if v82 {
					i4e9d7176605d0c6b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v81, v31, v33, a3, a4, (1i64 as i32), 4294967295u32, 0u32);
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v169 = bsl_r(v49, v76, v48);
			v59 = v169;
			break 'b8;
		} else {
			v59 = v48;
			break 'b8;
		}
	}
	return v59;
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1ad74f0503cda3c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i30557a1b51501c61(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_xany`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic215b57ccbc7c29e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v24 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
			v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v29 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v22, v28);
			v31 = ceq_r(v29, splat(4294967295u32 as u32));
			v32 = and_r(v3, v31);
			v33 = bic_r(v3, v32);
			v34 = any(&v33);
			if v34 {
				v40 = add64(a0, splat64(192u64 as u64));
				v41 = lda_u64(v40, v33);
				v42 = lda_u64(v40, v33);
				v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
				v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v33);
				v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
				v55 = idf895e984c1884a5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v33, a0, v29, splat(a2 as u32), v53);
				v57 = ceq_r(v55, splat(4294967295u32 as u32));
				v58 = and_r(v33, v57);
				v59 = orr_r(v32, v58);
				v60 = bic_r(v33, v59);
				v61 = any(&v60);
				if v61 {
					'b10: {
						v64 = fla(cx.fp as u64 + 9216, 352);
						v65 = fla(cx.fp as u64 + 20480, 352);
						v66 = (l64(a0)[first(&v60)] as u64);
						v68 = eq64(a0, splat64(v66 as u64));
						v69 = bic_r(v60, v68);
						v70 = any(&v69);
						if v70 {
							i8100272bd1163b98(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, a0, a1, v29, v55);
							v74 = fla(cx.fp as u64 + 65536, 352);
							cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 65536), &v60, 352);
							break 'b10;
						} else {
							i740bcdd3f2431a1e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, v66, a1, v29, v55);
							v78 = fla(cx.fp as u64 + 65536, 352);
							cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 65536), &v60, 352);
							break 'b10;
						}
					}
					cpyb((cx.fp as u64 + 9216), (cx.fp as u64 + 20480), &v60, 352);
					v82 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, v64);
					(v84, v85, v86, v87) = (v60, v82, splat(if false { u32::MAX } else { 0 }), v59);
					'l11: loop {
						'b16: {
							v88 = any(&v84);
							if v88 {
								v96 = cne_r(v85, splat(4294967295u32 as u32));
								v97 = and_r(v84, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ibe1ecc2ed089c5a9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v97, a0, a1, v29, v55, v85);
									v102 = v101;
									v103 = and_r(v97, v102);
									v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v86);
									v105 = orr_r(v87, v103);
									v106 = bic_r(v97, v105);
									v107 = any(&v106);
									if v107 {
										v110 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v106, v64);
										v111 = bsl_r(v106, v110, v85);
										(v84, v85, v86, v87) = (v106, v111, v104, v105);
										continue 'l11;
									} else {
										(v90, v91) = (v105, v104);
										break 'b16;
									}
								} else {
									(v90, v91) = (v87, v86);
									break 'b16;
								}
							} else {
								(v90, v91) = (v87, v86);
								break 'b16;
							}
						}
						v92 = bic_r(v60, v90);
						v93 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v91);
						v38 = v93;
						break 'b5;
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = i9fedbc40d6643307(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic223e4bdcfb66519(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = iff4680d46b422e8f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2329e890273ac47(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 53760);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 168);
					v128 = fla(cx.fp as u64 + 25344, 168);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i366336ccf1503a94(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v129, v130);
					v132 = fla(cx.fp as u64 + 49664, 168);
					cpyb((cx.fp as u64 + 25344), (cx.fp as u64 + 49664), &v124, 168);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 25344), &v124, 168);
					v135 = fla(cx.fp as u64 + 30720, 16);
					v137 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 37120, 16);
					zrob((cx.fp as u64 + 37120), &v124, 16);
					{ let i = words1(iota(0)); stj_u64(v124, v138, |j| (((cx.fp as u64 + 37120)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v142 = fla(cx.fp as u64 + 37128, 16);
					v144 = lda_u32(add64(v138, splat64(40u64 as u64)), v124);
					{ let i = words1(iota(0)); stj_u32(v124, v144, |j| (((cx.fp as u64 + 37128)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v146 = fla(cx.fp as u64 + 37888, 16);
					cpyb((cx.fp as u64 + 37888), (cx.fp as u64 + 37120), &v124, 16);
					v148 = fla(cx.fp as u64 + 31232, 16);
					cpyb((cx.fp as u64 + 31232), (cx.fp as u64 + 37888), &v124, 16);
					cpyb((cx.fp as u64 + 30720), (cx.fp as u64 + 31232), &v124, 16);
					v151 = fla(cx.fp as u64 + 31744, 56);
					v152 = fla(cx.fp as u64 + 33536, 56);
					v153 = (l64(v127)[first(&v124)] as u64);
					v155 = eq64(v127, splat64(v153 as u64));
					v156 = bic_r(v124, v155);
					v157 = any(&v156);
					if v157 {
						i53e4e9589ee1de9d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v127, v95);
						v161 = fla(cx.fp as u64 + 40448, 56);
						cpyb((cx.fp as u64 + 33536), (cx.fp as u64 + 40448), &v124, 56);
						break 'b12;
					} else {
						i3862ef4cfea542b4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v153, v95);
						v165 = fla(cx.fp as u64 + 40448, 56);
						cpyb((cx.fp as u64 + 33536), (cx.fp as u64 + 40448), &v124, 56);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 31744), (cx.fp as u64 + 33536), &v124, 56);
					v169 = fla(cx.fp as u64 + 31792, 56);
					v170 = cne_r(ld_u8(((cx.fp as u64 + 31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v171 = v170;
					v172 = and_r(v124, v171);
					v173 = any(&v172);
					if v173 {
						v175 = i41e825f9e9f13874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v172, v151);
						v176 = ie3061e4306f5c2a7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v172, v135, v151, v175);
						v177 = bsl_r(v172, v176, splat(0u32 as u32));
						v179 = ceq_r(v177, splat(4294967295u32 as u32));
						v180 = and_r(v172, v179);
						v181 = fla(cx.fp as u64 + 31793, 56);
						v182 = cne_r(ld_u8(((cx.fp as u64 + 31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
						v183 = v182;
						v184 = bic_r(v180, v183);
						v186 = bsl_r(v180, bsl_r(v184, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v177);
						v189 = v186;
						break 'b15;
					} else {
						v189 = splat(0u32 as u32);
						break 'b15;
					}
				}
				'b18: {
					v190 = fla(cx.fp as u64 + 31794, 56);
					v191 = cne_r(ld_u8(((cx.fp as u64 + 31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v192 = v191;
					v193 = and_r(v124, v192);
					v194 = any(&v193);
					if v194 {
						v196 = add64(v151, splat64(24u64 as u64));
						v197 = i41e825f9e9f13874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v193, v196);
						v198 = ie3061e4306f5c2a7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v193, v135, v196, v197);
						v199 = bsl_r(v193, v198, splat(0u32 as u32));
						v201 = ceq_r(v199, splat(4294967295u32 as u32));
						v202 = and_r(v193, v201);
						v203 = bsl_r(v202, splat(4294967295u32 as u32), v199);
						v206 = v203;
						break 'b18;
					} else {
						v206 = splat(0u32 as u32);
						break 'b18;
					}
				}
				v208 = lda_u32(add64(v76, splat64(12u64 as u64)), v124);
				v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v208);
				v211 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v95));
				v212 = cat_w(v211, R([vdupq_n_u32(0); 1]));
				sta_u32(add64(v209, cat_w(v211, R([vdupq_n_u32(0); 1]))), v124, v189);
				sta_u32(add64(v209, add64(v212, splat64(4u64 as u64))), v124, v206);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3d0cfc22c3c47e5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27e51255017c574(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ica4a2157465c30f6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2870ebf066181ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v105: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v398: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: u32;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v366: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v373: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v19 = 0i64;
	v32 = false;
	v33 = 0u64;
	v34 = (((a3 as u64)) as *const u64).read_unaligned();
	v36 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v37 = a4.wrapping_add(324u64);
	v38 = (((v37 as u64)) as *const u32).read_unaligned();
	v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a5), splat(0u32 as u32))));
	v45 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v42), 1);
	v47 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v49 = add_r(splat(v47 as u32), mul_r(splat(4u32 as u32), v45));
	v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v49), 1);
	v53 = add_r(v52, splat(24u32 as u32));
	v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v53), 1);
	v57 = fla(cx.fp as u64 + 8704, 256);
	v58 = fla(cx.fp as u64 + 35840, 256);
	cpy(at((cx.fp as u64 + 35840), iota(0), 256), [(a0 as u64); 8], &v5, 176);
	v60 = fla(cx.fp as u64 + 36016, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a1 as u64), |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 36024, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a2 as u64), |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 36032, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a4 as u64), |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 36040, 256);
	{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), [(a3 as u64); 8], &v5, 48);
	v70 = fla(cx.fp as u64 + 44032, 256);
	cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 35840), &v5, 256);
	v72 = fla(cx.fp as u64 + 16896, 256);
	cpyb((cx.fp as u64 + 16896), (cx.fp as u64 + 44032), &v5, 256);
	cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 16896), &v5, 256);
	(v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v103 = any(&v76);
			if v103 {
				v109 = clt_r(v77, v56);
				v110 = and_r(v76, v109);
				v111 = any(&v110);
				if v111 {
					'b11: {
						v114 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v110, splat64(a1 as u64), v45, v77);
						v116 = add64(splat64(a1 as u64), cat_w(v114, R([vdupq_n_u32(0); 1])));
						v117 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v110, v114), 1);
						v118 = bsl_r(v110, v117, v78);
						v119 = ceq_r(v118, splat(6u32 as u32));
						v122 = bsl_r(v110, orr_r(v119, ceq_r(v118, splat(8u32 as u32))), v79);
						v123 = v122;
						v124 = and_r(v110, v123);
						v125 = orr_r(v80, v124);
						v126 = bic_r(v110, v125);
						v127 = any(&v126);
						if v127 {
							'b12: {
								v130 = add_r(v114, splat(24u32 as u32));
								v132 = add64(splat64(a1 as u64), cat_w(v130, R([vdupq_n_u32(0); 1])));
								v133 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v126, v130), 1);
								v134 = bsl_r(v126, v133, v81);
								v135 = ceq_r(v134, splat(4294967295u32 as u32));
								v136 = v135;
								v137 = bic_r(v126, v136);
								v138 = any(&v137);
								if v138 {
									v164 = add_r(v114, splat(12u32 as u32));
									v167 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v137, v164), 1);
									v169 = bsl_r(v137, and_r(v167, splat(255u32 as u32)), v82);
									v171 = bsl_r(v137, cne_r(v169, splat(255u32 as u32)), v135);
									(v174, v175) = (v171, v169);
									break 'b12;
								} else {
									(v174, v175) = (v135, v82);
									break 'b12;
								}
							}
							'b17: {
								v176 = v174;
								v177 = bic_r(v126, v176);
								v178 = any(&v177);
								if v178 {
									v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v177, v114), 1);
									v181 = bsl_r(v177, v180, v83);
									v183 = bsl_r(v177, ceq_r(v181, splat(7u32 as u32)), v174);
									(v186, v187) = (v183, v181);
									break 'b17;
								} else {
									(v186, v187) = (v174, v83);
									break 'b17;
								}
							}
							v188 = v186;
							v189 = and_r(v126, v188);
							v190 = bic_r(v126, v189);
							v191 = any(&v190);
							if v191 {
								'b22: {
									v193 = add_r(v114, splat(4u32 as u32));
									v196 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v190, v193), 1);
									v197 = bsl_r(v190, v196, v84);
									v198 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v190, splat64(a2 as u64), v197);
									v199 = ceq_r(v198, splat(4294967295u32 as u32));
									v200 = v199;
									v201 = bic_r(v190, v200);
									v202 = any(&v201);
									if v202 {
										v208 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(4u32 as u32))));
										v211 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v201, v208), 1);
										v212 = bsl_r(v201, v211, v85);
										v214 = bsl_r(v201, ceq_r(v212, splat(4294967295u32 as u32)), v199);
										(v217, v218) = (v214, v212);
										break 'b22;
									} else {
										(v217, v218) = (v199, v85);
										break 'b22;
									}
								}
								'b25: {
									v219 = v217;
									v220 = bic_r(v190, v219);
									v221 = any(&v220);
									if v221 {
										v226 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(4u32 as u32))));
										v229 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v220, v226), 1);
										v230 = bsl_r(v220, v229, v86);
										v232 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v235 = add_r(add_r(splat(v232 as u32), mul_r(splat(128u32 as u32), v230)), splat(8u32 as u32));
										v238 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v220, v235), 1);
										v240 = bsl_r(v220, cne_r(v238, splat(0u32 as u32)), v87);
										v242 = bsl_r(v220, ceq_r(v240, R([vdupq_n_u32(0); 1])), v217);
										(v245, v246, v247) = (v242, v230, v240);
										break 'b25;
									} else {
										(v245, v246, v247) = (v217, v86, v87);
										break 'b25;
									}
								}
								v248 = v245;
								v249 = and_r(v190, v248);
								v250 = orr_r(v189, v249);
								v251 = bic_r(v190, v125);
								v252 = bic_r(v251, v250);
								v253 = any(&v252);
								if v253 {
									'b30: {
										v255 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v130), 1);
										v256 = bsl_r(v252, v255, v88);
										v257 = add_r(splat(4u32 as u32), v256);
										v258 = (((v37 as u64)) as *const u32).read_unaligned();
										v259 = bsl_r(v252, splat(v258 as u32), v89);
										v264 = bsl_r(v252, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v259, a5), v257))), v90);
										v267 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v252, v264), 1);
										v268 = add_r(v114, splat(12u32 as u32));
										v270 = add64(splat64(a1 as u64), cat_w(v268, R([vdupq_n_u32(0); 1])));
										v271 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v268), 1);
										v274 = bsl_r(v252, and_r(R(core::array::from_fn(|r| vshlq_u32(v271.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v91);
										v276 = ceq_r(v274, splat(2u32 as u32));
										v277 = and_r(v252, v276);
										v278 = bic_r(v252, v276);
										v279 = any(&v277);
										if v279 {
											v282 = id453c3419d3622a6(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v277, splat64(a2 as u64), splat64(a3 as u64), v198);
											v283 = bsl_r(v277, v282, v92);
											v286 = v283;
											break 'b30;
										} else {
											v286 = v92;
											break 'b30;
										}
									}
									'b33: {
										v287 = bsl_r(v278, splat(4294967295u32 as u32), v286);
										v288 = ceq_r(v287, splat(4294967295u32 as u32));
										v291 = and_r(v288, cne_r(and_r(v267, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v292 = v291;
										v293 = and_r(v252, v292);
										v294 = any(&v293);
										if v294 {
											v296 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v293, splat64(a2 as u64), splat64(a3 as u64), v198);
											v298 = bsl_r(v293, cne_r(v296, splat(4294967295u32 as u32)), v291);
											v301 = v298;
											break 'b33;
										} else {
											v301 = v291;
											break 'b33;
										}
									}
									'b36: {
										v302 = v301;
										v303 = and_r(v252, v302);
										v304 = bic_r(v252, v302);
										v305 = any(&v303);
										if v305 {
											v307 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, splat64(a2 as u64), splat64(a3 as u64), v198);
											v308 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, splat64(a2 as u64), splat64(a3 as u64), v198);
											v309 = add_r(splat(v36 as u32), v308);
											v313 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v303, v309), 4);
											v314 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v303, a0, v313);
											v315 = bsl_w(v303, v314, v93);
											v317 = lda_u32(add64(v315, splat64(344u64 as u64)), v303);
											v318 = bsl_r(v303, v317, v94);
											v320 = ia8ec64c0e5ff0367(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, a0, a3, v307, v267, sub_r(v318, splat(1u32 as u32)));
											v321 = bsl_w(v303, v320, v95);
											(v324, v325, v326) = (v321, v315, v318);
											break 'b36;
										} else {
											(v324, v325, v326) = (v95, v93, v94);
											break 'b36;
										}
									}
									'b41: {
										v327 = any(&v304);
										if v327 {
											'b42: {
												v330 = cne_r(v287, splat(4294967295u32 as u32));
												v331 = and_r(v304, v330);
												v332 = bic_r(v304, v330);
												v333 = any(&v331);
												if v333 {
													v348 = add_r(splat(v36 as u32), v287);
													v352 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v331, v348), 4);
													v353 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v331, a0, v352);
													v354 = bsl_w(v331, v353, v96);
													v356 = lda_u32(add64(v354, splat64(344u64 as u64)), v331);
													v357 = bsl_r(v331, v356, v97);
													v359 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v331, v354, v267, sub_r(v357, splat(1u32 as u32)));
													v360 = bsl_w(v331, v359, v324);
													(v363, v364, v365) = (v360, v354, v357);
													break 'b42;
												} else {
													(v363, v364, v365) = (v324, v96, v97);
													break 'b42;
												}
											}
											v366 = any(&v332);
											if v366 {
												v368 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v332, v268), 1);
												v371 = bsl_r(v332, and_r(R(core::array::from_fn(|r| vshlq_u32(v368.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v98);
												v372 = (((v37 as u64)) as *const u32).read_unaligned();
												v373 = bsl_r(v332, splat(v372 as u32), v99);
												v378 = bsl_r(v332, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v373, a5), splat(2u32 as u32)))), v100);
												v381 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v332, v378), 1);
												v383 = idf895e984c1884a5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v332, v57, v198, v371, v381);
												v387 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(1u32 as u32))));
												v390 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v332, v387), 1);
												v391 = bsl_r(v332, v390, v101);
												v393 = id1c0f2146ce7f6f3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v332, a0, v383, v267, sub_r(v391, splat(1u32 as u32)));
												v394 = bsl_w(v332, v393, v363);
												(v336, v337, v338, v339, v340, v341, v342) = (v394, v364, v365, v371, v373, v378, v391);
												break 'b41;
											} else {
												(v336, v337, v338, v339, v340, v341, v342) = (v363, v364, v365, v98, v99, v100, v101);
												break 'b41;
											}
										} else {
											(v336, v337, v338, v339, v340, v341, v342) = (v324, v96, v97, v98, v99, v100, v101);
											break 'b41;
										}
									}
									v344 = lt64s(v102, v336);
									v345 = and_r(v252, v344);
									v346 = bsl_w(v345, v336, v102);
									(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v197, v218, v246, v247, v256, v259, v264, v274, v287, v325, v326, v336, v337, v338, v339, v340, v341, v342, v346);
									break 'b11;
								} else {
									(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v197, v218, v246, v247, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b11;
								}
							} else {
								(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b11;
							}
						} else {
							(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
							break 'b11;
						}
					}
					if v127 {
						v398 = bsl_r(v126, add_r(v77, splat(1u32 as u32)), v77);
						(v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v126, v398, v118, v122, v125, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162);
						continue 'l1;
					} else {
						v105 = v162;
						break 'b6;
					}
				} else {
					v105 = v102;
					break 'b6;
				}
			} else {
				v105 = v102;
				break 'b6;
			}
		}
		return add64(v105, splat64((1i64 as i64) as u64));
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2892f349fd69630(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i091d945ca3701af2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

