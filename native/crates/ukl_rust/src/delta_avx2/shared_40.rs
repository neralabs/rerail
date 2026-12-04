//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `scan_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e4dd24bdb4af609(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words1(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(splat(a4 as u32), a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v36 = fla(cx.fp as u64 + 2304, 24);
			id1fd6a380084c613(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v35, a4);
			v38 = (cx.fp as u64 + 11264);
			cpy(at((cx.fp as u64 + 2304), iota(0), 24), [(v38 as u64); 8], &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v41 = fla(cx.fp as u64 + 7680, 32);
			cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v30, 32);
			v45 = v30;
			break 'b3;
		} else {
			v45 = v11;
			break 'b3;
		}
	}
	v46 = bic_r(v4, v45);
	v47 = any(&v46);
	if v47 {
		'b8: {
			v50 = bsl_r(v46, sub_r(splat(a4 as u32), a3), splat(a4 as u32));
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v46, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla(cx.fp as u64 + 1280, 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla(cx.fp as u64 + 9472, 24);
				zro(at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words1(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla(cx.fp as u64 + 10240, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				v74 = fla(cx.fp as u64 + 2816, 24);
				cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v57, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla(cx.fp as u64 + 7680, 32);
				cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v57, 32);
				v80 = orr_r(v45, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v45;
				break 'b8;
			}
		}
		v84 = bic_r(v46, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla(cx.fp as u64 + 1280, 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla(cx.fp as u64 + 9472, 24);
					zro(at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words1(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla(cx.fp as u64 + 10240, 24);
					cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					v107 = fla(cx.fp as u64 + 2816, 24);
					cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v89, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words1(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words1(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla(cx.fp as u64 + 1280, 32);
						v152 = fla(cx.fp as u64 + 9472, 24);
						zro(at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						{ let i = words1(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words1(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla(cx.fp as u64 + 10240, 24);
						cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						v163 = fla(cx.fp as u64 + 3840, 24);
						cpy(at((cx.fp as u64 + 3840), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v147, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v147, 24);
						v166 = fla(cx.fp as u64 + 7680, 32);
						cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					v175 = fla(cx.fp as u64 + 3840, 56);
					v176 = fla(cx.fp as u64 + 5632, 56);
					i808840123325167c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
					v178 = fla(cx.fp as u64 + 12288, 56);
					cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v172, 56);
					cpy(at((cx.fp as u64 + 3840), iota(0), 56), at((cx.fp as u64 + 5632), iota(0), 56), &v172, 56);
					v181 = and_r(v172, v131);
					v182 = bic_r(v172, v131);
					v183 = fla(cx.fp as u64 + 3890, 56);
					v184 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v185 = and_r(v184, splat(1));
					v186 = fla(cx.fp as u64 + 3888, 56);
					v187 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v182, and_r(v187, splat(1)), v185), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v194 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v182, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v198 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v172, 32);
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
	} else {
		return ;
	}
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e709157dc832581(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v30: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	(v22, v23, v24, v25) = (v2, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v33 = add_r(a1, splat(8u32 as u32));
				v36 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v22, v33), 1);
				v38 = clt_r(v23, v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v23))));
						v48 = add64(splat64(v20 as u64), cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v39, v46), 1);
						v51 = ceq_r(v49, splat(3u32 as u32));
						v52 = and_r(v39, v51);
						v53 = bic_r(v39, v51);
						v54 = any(&v52);
						if v54 {
							v57 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v52, splat64(a2 as u64), a3, v23);
							v58 = add_r(v46, splat(4u32 as u32));
							v61 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v52, v58), 1);
							v64 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v52, splat64(a2 as u64), a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v61.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v66 = ne64(v57, v64);
							v67 = and_r(v52, v66);
							v68 = bsl_r(v67, splat(if false { u32::MAX } else { 0 }), v24);
							v69 = orr_r(v25, v67);
							(v72, v73) = (v68, v69);
							break 'b9;
						} else {
							(v72, v73) = (v24, v25);
							break 'b9;
						}
					}
					'b14: {
						v74 = any(&v53);
						if v74 {
							'b15: {
								v76 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v53, v46), 1);
								v77 = ceq_r(v76, splat(2u32 as u32));
								v79 = orr_r(v77, ceq_r(v76, splat(4u32 as u32)));
								v81 = orr_r(v79, ceq_r(v76, splat(5u32 as u32)));
								v82 = v81;
								v83 = and_r(v53, v82);
								v84 = any(&v83);
								if v84 {
									v92 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v83, splat64(a2 as u64), a3, v23);
									v93 = i441e4226f1ccdb66(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v83, a0, v46);
									v95 = bsl_r(v83, ne64(v92, v93), v81);
									v98 = v95;
									break 'b15;
								} else {
									v98 = v81;
									break 'b15;
								}
							}
							v99 = v98;
							v100 = and_r(v53, v99);
							v101 = bsl_r(v100, splat(if false { u32::MAX } else { 0 }), v72);
							v102 = orr_r(v73, v100);
							(v87, v88) = (v102, v101);
							break 'b14;
						} else {
							(v87, v88) = (v73, v72);
							break 'b14;
						}
					}
					v89 = bic_r(v39, v87);
					v90 = any(&v89);
					if v90 {
						v105 = bsl_r(v89, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23, v24, v25) = (v89, v105, v88, v87);
						continue 'l1;
					} else {
						(v28, v29) = (v87, v88);
						break 'b6;
					}
				} else {
					(v28, v29) = (v25, v24);
					break 'b6;
				}
			} else {
				(v28, v29) = (v25, v24);
				break 'b6;
			}
		}
		v30 = bic_r(v2, v28);
		return bsl_r(v30, splat(if true { u32::MAX } else { 0 }), v29);
	}
}

/// `wv_xknown`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ea16239ee38050b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: bool;
	let mut v17: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v22 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v23 = add_r(a1, splat(v22 as u32));
		v25 = add64(splat64(v17 as u64), cat_w(v23, R([vdupq_n_u32(0); 1])));
		v26 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v23), 1);
		v28 = ceq_r(v26, splat(1u32 as u32));
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i1dbcfc9ed30b464c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v29, a0, a2);
			v33 = (v32 != 4294967295u32);
			(v36, v37) = (v29, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, v11);
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v1, v36);
		v39 = any(&v38);
		if v39 {
			v41 = ceq_r(v26, splat(2u32 as u32));
			v42 = v41;
			v43 = and_r(v38, v42);
			v44 = add_r(v23, splat(4u32 as u32));
			v47 = ld_u32(base_on(&v43, 0u64.wrapping_add((v17 as u64))), ix_on(v43, v44), 1);
			v51 = and_r(v41, ceq_r(and_r(v47, splat(255u32 as u32)), splat(v19 as u32)));
			v52 = and_r(v38, v51);
			v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), splat(if v37 { u32::MAX } else { 0 }));
			v54 = orr_r(v36, v52);
			v55 = bic_r(v38, v54);
			v56 = any(&v55);
			if v56 {
				v61 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v55, v23), 1);
				v62 = ceq_r(v61, splat(2u32 as u32));
				v64 = orr_r(v62, ceq_r(v61, splat(4u32 as u32)));
				v67 = bsl_r(v55, orr_r(v64, ceq_r(v61, splat(5u32 as u32))), v53);
				v59 = v67;
				break 'b8;
			} else {
				v59 = v53;
				break 'b8;
			}
		} else {
			v59 = splat(if v37 { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v59;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f12e02ba72ec633(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla(cx.fp as u64 + 4096, 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 4108, 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 4112, 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = a3.wrapping_shl(12u32 as u32);
			v64 = v61;
			break 'b6;
		} else {
			v64 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, splat(v64 as u32), |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 4116, 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla(cx.fp as u64 + 4120, 32);
	v79 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f1e58fc5701675f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: u64;
	let mut v139: u32;
	let mut v140: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 44544);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v98, v76, 11u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 1]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				'b15: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v125 = splat(if ((v68 == v68)) { u32::MAX } else { 0 });
					v126 = bic_r(v119, v125);
					v127 = any(&v126);
					if v127 {
						i862537cc68cb9a89(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, splat64(v51 as u64), splat64(v68 as u64));
						v131 = fla(cx.fp as u64 + 42496, 216);
						cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 42496), iota(0), 216), &v119, 216);
						break 'b15;
					} else {
						i79d6097bbbc7b6ed(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v51, v68);
						v135 = (cx.fp as u64 + 42496);
						cpy(at((cx.fp as u64 + 19968), iota(0), 216), [(v135 as u64); 8], &v119, 216);
						break 'b15;
					}
				}
				v139 = (((v65.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v51, v139);
				i4f2be9f62f162aec(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v123, splat64(v140 as u64), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f2e65309bf6afc3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v31: u64;
	let mut v37: u64;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	v3 = k;
	v12 = (l64(a0)[first(&v3)] as u64);
	v14 = eq64(a0, splat64(v12 as u64));
	v15 = bic_r(v3, v14);
	v16 = any(&v15);
	if v16 {
		'b5: {
			v19 = add64(a0, a1);
			v23 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
			v25 = sub64(v19, cat_w(v23, R([vdupq_n_u32(0); 1])));
			v26 = mul_r(v23, splat(8u32 as u32));
			if ((a3 >= 64u32)) {
				v31 = (!0u64);
				v37 = v31;
				break 'b5;
			} else {
				v35 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
				v37 = v35;
				break 'b5;
			}
		}
		v38 = and_r(a2, splat64(v37 as u64));
		v39 = lda_u64(v25, v3);
		v40 = cat_w(v26, R([vdupq_n_u32(0); 1]));
		v43 = and_r(v39, mvn_r(shlv64(splat64(v37 as u64), and_r(lo::<1, 2>(v40), splat(63)))));
		sta_u64(v25, v3, orr_r(v43, shlv64(v38, and_r(lo::<1, 2>(v40), splat(63)))));
		v47 = cne_r(v26, splat(0u32 as u32));
		v51 = and_r(v47, cgt_r(add_r(v26, splat(a3 as u32)), splat(64u32 as u32)));
		v52 = and_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = sub_r(splat(64u32 as u32), v26);
			v56 = add64(v25, splat64(8u64 as u64));
			v57 = lda_u64(v56, v52);
			v58 = cat_w(v55, R([vdupq_n_u32(0); 1]));
			v61 = and_r(v57, mvn_r(shrv64(splat64(v37 as u64), and_r(lo::<1, 2>(v58), splat(63)))));
			sta_u64(v56, v52, orr_r(v61, shrv64(v38, and_r(lo::<1, 2>(v58), splat(63)))));
			return ;
		} else {
			return ;
		}
	} else {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
		return ;
	}
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f38d77117ad1b94(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v151: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64 + 7936);
	v87 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64 + 37376);
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v36, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v36, v131);
		v133 = bic_r(v36, v132);
		v134 = any(&v133);
		if v134 {
			v146 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v146);
			i253287539c78d997(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v147, v103.wrapping_add(16u64), 16u32);
			v151 = (((v103.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v151.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v157 = v100.wrapping_add(8u64);
				v158 = (((v157 as u64)) as *const u32).read_unaligned();
				v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v158);
				(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v162 = (((v157 as u64)) as *const u32).read_unaligned();
				v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v162);
				(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v166 = (((v157 as u64)) as *const u32).read_unaligned();
				v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v166);
				(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v170 = (((v157 as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v170);
				(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v174 = (((v157 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v174);
				(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v157 as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v178);
				(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v157 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v182);
				(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v157 as u64)) as *const u32).read_unaligned();
				v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v186);
				(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v157 as u64)) as *const u32).read_unaligned();
				v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v190);
				(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v194 = (((v157 as u64)) as *const u32).read_unaligned();
				v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v194);
				(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v198 = (((v157 as u64)) as *const u32).read_unaligned();
				v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v198);
				(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v157 as u64)) as *const u32).read_unaligned();
				v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v202);
				(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v157 as u64)) as *const u32).read_unaligned();
				v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v206);
				(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v210 = (((v157 as u64)) as *const u32).read_unaligned();
				v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v210);
				(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v214 = (((v157 as u64)) as *const u32).read_unaligned();
				v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v214);
				(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v157 as u64)) as *const u32).read_unaligned();
				v219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v218);
				(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v157 as u64)) as *const u32).read_unaligned();
				v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v222);
				(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v157 as u64)) as *const u32).read_unaligned();
				v227 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v226);
				(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v157 as u64)) as *const u32).read_unaligned();
				v231 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v230);
				(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v157 as u64)) as *const u32).read_unaligned();
				v235 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v234);
				(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v157 as u64)) as *const u32).read_unaligned();
				v239 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v238);
				(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v157 as u64)) as *const u32).read_unaligned();
				v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v242);
				(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v157 as u64)) as *const u32).read_unaligned();
				v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v246);
				(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v157 as u64)) as *const u32).read_unaligned();
				v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v250);
				(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v157 as u64)) as *const u32).read_unaligned();
				v255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v254);
				(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v157 as u64)) as *const u32).read_unaligned();
				v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v258);
				(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v157 as u64)) as *const u32).read_unaligned();
				v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v262);
				(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v157 as u64)) as *const u32).read_unaligned();
				v267 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v266);
				(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v157 as u64)) as *const u32).read_unaligned();
				v271 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v270);
				(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v157 as u64)) as *const u32).read_unaligned();
				v275 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v274);
				(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v157 as u64)) as *const u32).read_unaligned();
				v279 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v278);
				(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v157 as u64)) as *const u32).read_unaligned();
				v283 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v282);
				(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v157 as u64)) as *const u32).read_unaligned();
				v287 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v286);
				v288 = (((v86 as u64)) as *const u64).read_unaligned();
				v289 = (((v157 as u64)) as *const u32).read_unaligned();
				v290 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v288, v289);
				v292 = (((v290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v287, v292);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f3e93d2ad526a63(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v81: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v91: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: R<2>;
	let mut v190: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v200: R<1>;
	let mut v216: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v234: R<1>;
	let mut v253: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v257: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v271: R<1>;
	let mut v279: bool;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v293: R<1>;
	let mut v295: u32;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v785: u32;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v343: bool;
	let mut v795: bool;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v335: R<1>;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v345: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v797: R<1>;
	let mut v961: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: bool;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v963: R<1>;
	let mut v377: u32;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v825: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v854: u32;
	let mut v855: u64;
	let mut v856: u32;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<2>;
	let mut v864: R<2>;
	let mut v971: u32;
	let mut v972: u32;
	let mut v973: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v416: bool;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v870: bool;
	let mut v981: R<1>;
	let mut v977: R<1>;
	let mut v979: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v836: u32;
	let mut v837: u32;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v948: u32;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1014: u32;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v426: u32;
	let mut v427: u32;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v989: u32;
	let mut v993: R<1>;
	let mut v995: R<2>;
	let mut v999: R<1>;
	let mut v1002: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v409: R<1>;
	let mut v445: bool;
	let mut v847: R<1>;
	let mut v885: R<1>;
	let mut v889: R<1>;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v898: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1024: bool;
	let mut v1142: u64;
	let mut v1143: u64;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v1007: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: bool;
	let mut v1026: R<1>;
	let mut v457: u32;
	let mut v458: u32;
	let mut v460: u32;
	let mut v465: u32;
	let mut v469: u32;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v449: bool;
	let mut v903: u32;
	let mut v904: u32;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v1040: u32;
	let mut v1041: u32;
	let mut v1042: bool;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: bool;
	let mut v476: bool;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v1045: R<1>;
	let mut v1047: R<1>;
	let mut v1050: R<1>;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1068: u32;
	let mut v1069: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<2>;
	let mut v1076: R<2>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v564: R<1>;
	let mut v565: u64;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v919: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v929: R<1>;
	let mut v930: R<2>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: bool;
	let mut v1082: bool;
	let mut v489: u32;
	let mut v490: u32;
	let mut v491: u32;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v934: u32;
	let mut v935: u32;
	let mut v937: R<1>;
	let mut v938: u32;
	let mut v941: R<2>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v1059: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: bool;
	let mut v1134: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v496: bool;
	let mut v554: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v945: R<1>;
	let mut v1090: u32;
	let mut v1091: u32;
	let mut v1092: bool;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v585: u32;
	let mut v586: u64;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v1099: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v550: R<1>;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: u32;
	let mut v522: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v591: bool;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: bool;
	let mut v527: bool;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v1107: u32;
	let mut v1111: R<1>;
	let mut v1113: R<2>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1122: R<2>;
	let mut v1125: R<1>;
	let mut v1126: R<2>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v606: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v1127: R<1>;
	let mut v1128: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v535: R<1>;
	let mut v615: R<1>;
	let mut v622: bool;
	let mut v1131: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v631: u32;
	let mut v632: u32;
	let mut v634: u32;
	let mut v639: u32;
	let mut v643: u32;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v665: u32;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v670: bool;
	let mut v777: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v773: R<1>;
	let mut v680: u32;
	let mut v681: u32;
	let mut v683: R<1>;
	let mut v688: u32;
	let mut v689: u64;
	let mut v691: u32;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v697: u32;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v710: R<1>;
	let mut v712: R<2>;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v723: R<1>;
	let mut v725: R<2>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v760: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v749: R<1>;
	let mut v751: R<1>;
	let mut v769: R<1>;
	v24 = k;
	v81 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v83 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3 as u64)) as *const u32).read_unaligned();
	v85 = (cx.fp as u64 + 7936);
	v86 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v88 = (cx.fp as u64 + 48640);
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v86 as u64) as *mut u8, 176); }
	{ let f = [(v86 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v85 as u64) as *mut u8, 176); }
	v91 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v95 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v91);
			v99 = a1.wrapping_add((((v91.wrapping_mul(v81) as u64)).wrapping_mul(4u64)));
			v102 = a2.wrapping_add(((v91.wrapping_mul(v83) as u64)));
			v108 = ((v91.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v109 = a4.wrapping_add(v108);
			v110 = a5.wrapping_add(v108);
			v113 = add_r(splat(a27.wrapping_sub(v95).wrapping_mul(8u32) as u32), a28);
			v118 = (((v109.wrapping_add((((0u32.wrapping_add(v84) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v113, splat(v118 as u32));
			v120 = v119;
			v121 = bic_r(v24, v120);
			v122 = any(&v121);
			if v122 {
				'b8: {
					v125 = (((v110.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v126 = (v125 != 0u32);
					if v126 {
						v141 = splat(if v126 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v137 = (((v110.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v121, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v141 = v139;
						break 'b8;
					}
				}
				v142 = bsl_r(v121, v141, v119);
				v129 = v142;
				break 'b7;
			} else {
				v129 = v119;
				break 'b7;
			}
		}
		v130 = v129;
		v131 = and_r(v24, v130);
		v132 = bic_r(v24, v131);
		v133 = any(&v132);
		if v133 {
			'b13: {
				v145 = (((v99.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v145);
				v148 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v148);
				v151 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v151);
				v154 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v154);
				v157 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v157);
				v160 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v161 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v160);
				v162 = (((v102 as u64)) as *const u32).read_unaligned();
				v164 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v166 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v167 = fla(cx.fp as u64 + 22528, 48);
				v168 = v99.wrapping_add(56u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v169);
				v171 = v99.wrapping_add(60u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v172);
				v174 = fla(cx.fp as u64 + 24064, 48);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v132, v176);
				v179 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v180 = bic_r(v132, v179);
				v181 = orr_r(v177, v180);
				v182 = any(&v181);
				if v182 {
					i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v99, splat64(v170 as u64), splat64(v173 as u64), 5u32, v164, 2u32);
					v186 = fla(cx.fp as u64 + 34816, 48);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v132, 48);
					break 'b13;
				} else {
					ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v99, v170, v173, 5u32, v164, 2u32);
					v190 = (cx.fp as u64 + 34816);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v190 as u64); 8], &v132, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v132, 48);
			(v195, v196, v197) = (v132, splat(0u32 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v198 = any(&v195);
					if v198 {
						v211 = clt_r(v196, splat(v166 as u32));
						v212 = and_r(v195, v211);
						v213 = any(&v212);
						if v213 {
							'b24: {
								v216 = (words1(v196)[first(&v212)] as u32);
								v217 = ib02072d8d0c267db(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v212, v146, v155, v158, v216, v162, v164);
								v218 = (v217 != 4294967295u32);
								if v218 {
									v221 = id4dec56bae7fb6f1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v212, v146, v155, v158, v216, v162);
									v222 = bsl_r(v212, v221, splat(if v218 { u32::MAX } else { 0 }));
									v225 = v222;
									break 'b24;
								} else {
									v225 = splat(if v218 { u32::MAX } else { 0 });
									break 'b24;
								}
							}
							v226 = v225;
							v227 = and_r(v212, v226);
							v229 = bsl_r(v227, add_r(v197, splat(1u32 as u32)), v197);
							v230 = bic_r(v212, v131);
							v231 = any(&v230);
							if v231 {
								v234 = bsl_r(v230, add_r(v196, splat(1u32 as u32)), v196);
								(v195, v196, v197) = (v230, v234, v229);
								continue 'l14;
							} else {
								v200 = v229;
								break 'b19;
							}
						} else {
							v200 = v197;
							break 'b19;
						}
					} else {
						v200 = v197;
						break 'b19;
					}
				}
				'b25: {
					v201 = (((v168 as u64)) as *const u32).read_unaligned();
					v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v201);
					v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v205 = cgt_r(v200, splat(0u32 as u32));
					v206 = v205;
					v207 = and_r(v132, v206);
					v208 = any(&v207);
					if v208 {
						v241 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v207, v110, 14u32, cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v204 as u32), v200))), R([vdupq_n_u32(0); 1])));
						v243 = bsl_r(v207, ceq_r(v241, R([vdupq_n_u32(0); 1])), v205);
						v246 = v243;
						break 'b25;
					} else {
						v246 = v205;
						break 'b25;
					}
				}
				v247 = v246;
				v248 = and_r(v132, v247);
				v249 = orr_r(v131, v248);
				v250 = bic_r(v132, v249);
				v251 = any(&v250);
				if v251 {
					'b33: {
						v253 = (((v168 as u64)) as *const u32).read_unaligned();
						v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v250, v85, v253);
						v256 = (((v254.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
						v257 = (v256 != 0u32);
						v258 = splat(if v257 { u32::MAX } else { 0 });
						v259 = and_r(v250, v258);
						v260 = v254.wrapping_add(360u64);
						v261 = (((base_on(&v259, (v260 as u64)) as u64)) as *const u32).read_unaligned();
						v264 = splat(if ((v257 & ((v261 == 0u32)))) { u32::MAX } else { 0 });
						v265 = and_r(v250, v264);
						v266 = any(&v265);
						if v266 {
							(v275, v276, v277, v278) = (v265, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l32: loop {
								'b40: {
									v279 = any(&v275);
									if v279 {
										v287 = clt_r(v276, splat(8u32 as u32));
										v288 = and_r(v275, v287);
										v289 = any(&v288);
										if v289 {
											'b49: {
												v293 = add_r(splat(v164.wrapping_mul(8u32) as u32), v276);
												v295 = (((v155.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
												v298 = add_r(add_r(splat(v295 as u32), mul_r(splat(128u32 as u32), v293)), splat(8u32 as u32));
												v301 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v288, v298), 1);
												v304 = ceq_r(cne_r(v301, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
												v305 = and_r(v288, v304);
												v306 = bic_r(v288, v305);
												v307 = bic_r(v306, v249);
												v308 = any(&v307);
												if v308 {
													v311 = bsl_r(v307, splat(if true { u32::MAX } else { 0 }), v277);
													v312 = add_r(splat(5u32 as u32), v276);
													v316 = ld_u32((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v307, v312), 4);
													v317 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v307, v85, v316);
													v319 = lda_u32(add64(v317, splat64(328u64 as u64)), v307);
													v321 = ceq_r(v319, splat(810440018u32 as u32));
													v322 = and_r(v307, v321);
													v324 = lda_u32(add64(v317, splat64(332u64 as u64)), v322);
													v326 = bsl_r(v322, add_r(v278, v324), v278);
													(v329, v330) = (v311, v326);
													break 'b49;
												} else {
													(v329, v330) = (v277, v278);
													break 'b49;
												}
											}
											v331 = bic_r(v288, v249);
											v332 = any(&v331);
											if v332 {
												v335 = bsl_r(v331, add_r(v276, splat(1u32 as u32)), v276);
												(v275, v276, v277, v278) = (v331, v335, v329, v330);
												continue 'l32;
											} else {
												(v281, v282) = (v330, v329);
												break 'b40;
											}
										} else {
											(v281, v282) = (v278, v277);
											break 'b40;
										}
									} else {
										(v281, v282) = (v278, v277);
										break 'b40;
									}
								}
								v283 = bic_r(v265, v249);
								v284 = any(&v283);
								if v284 {
									(v340, v341, v342) = (v283, splat(0u32 as u32), v281);
									'l50: loop {
										'b63: {
											v343 = any(&v340);
											if v343 {
												v351 = (((v155.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v353 = clt_r(v341, splat(v351 as u32));
												v354 = and_r(v340, v353);
												v355 = any(&v354);
												if v355 {
													'b80: {
														v358 = mul_r(splat(8u32 as u32), v341);
														v361 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(4u32 as u32))));
														v364 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v354, v361), 1);
														v365 = cne_r(v364, splat(4294967295u32 as u32));
														v366 = v365;
														v367 = and_r(v354, v366);
														v370 = and_r(v365, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v364.0[r], vdupq_n_s32(-3)))), splat(v164 as u32)));
														v371 = v370;
														v372 = and_r(v354, v371);
														v373 = any(&v372);
														if v373 {
															v377 = (((v155.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v380 = add_r(add_r(splat(v377 as u32), mul_r(splat(128u32 as u32), v364)), splat(8u32 as u32));
															v383 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v372, v380), 1);
															v385 = bsl_r(v372, cne_r(v383, splat(0u32 as u32)), v370);
															v388 = v385;
															break 'b80;
														} else {
															v388 = v370;
															break 'b80;
														}
													}
													'b102: {
														v389 = v388;
														v390 = and_r(v354, v389);
														v391 = any(&v390);
														if v391 {
															v395 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(2u32 as u32))));
															v398 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v390, v395), 1);
															v399 = i807e6571f048755a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v390, v85, v398);
															v401 = bsl_r(v390, add_r(v342, v399), v342);
															v404 = v401;
															break 'b102;
														} else {
															v404 = v342;
															break 'b102;
														}
													}
													v405 = bic_r(v354, v249);
													v406 = any(&v405);
													if v406 {
														v409 = bsl_r(v405, add_r(v341, splat(1u32 as u32)), v341);
														(v340, v341, v342) = (v405, v409, v404);
														continue 'l50;
													} else {
														v345 = v404;
														break 'b63;
													}
												} else {
													v345 = v342;
													break 'b63;
												}
											} else {
												v345 = v342;
												break 'b63;
											}
										}
										v346 = v282;
										v347 = and_r(v283, v346);
										v348 = any(&v347);
										if v348 {
											(v414, v415) = (v347, splat(16u32 as u32));
											'l81: loop {
												'b105: {
													v416 = any(&v414);
													if v416 {
														v431 = clt_r(v415, mul_r(splat(2u32 as u32), v345));
														v432 = and_r(v414, v431);
														v433 = any(&v432);
														if v433 {
															v437 = bsl_r(v432, mul_r(v415, splat(2u32 as u32)), v415);
															v438 = bic_r(v432, v249);
															(v414, v415) = (v438, v437);
															continue 'l81;
														} else {
															break 'b105;
														}
													} else {
														break 'b105;
													}
												}
												v418 = bic_r(v347, v249);
												v420 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v415));
												v421 = add_r(v420, splat(4u32 as u32));
												v422 = add_r(v421, splat(160u32 as u32));
												v424 = (((base_on(&v418, (v146.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												v426 = (((base_on(&v418, (v146.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
												v427 = v424.wrapping_add(v426);
												(v441, v442, v443, v444) = (v418, splat(0u32 as u32), splat(0u32 as u32), v422);
												'l117: loop {
													'b137: {
														v445 = any(&v441);
														if v445 {
															v452 = clt_r(v442, splat(v427 as u32));
															v453 = and_r(v441, v452);
															v454 = any(&v453);
															if v454 {
																v457 = (words1(v442)[first(&v453)] as u32);
																v458 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v453, v146, v457);
																v460 = (((v146.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v465 = (((v146.wrapping_add(((v460.wrapping_add(4u32.wrapping_mul(v458)) as u64))) as u64)) as *const u32).read_unaligned();
																v469 = (((v146.wrapping_add(((v465.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v472, v473, v474, v475) = (v453, splat(1u32 as u32), v443, v444);
																'l143: loop {
																	'b162: {
																		v476 = any(&v472);
																		if v476 {
																			v484 = clt_r(v473, splat(v469 as u32));
																			v485 = and_r(v472, v484);
																			v486 = any(&v485);
																			if v486 {
																				'b185: {
																					v489 = (words1(v442)[first(&v485)] as u32);
																					v490 = (words1(v473)[first(&v485)] as u32);
																					v491 = i33698f5b171fa9b5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v146, v155, v164, v489, v490);
																					if ((v491 == 0u32)) {
																						(v501, v502) = (v474, v475);
																						break 'b185;
																					} else {
																						v496 = i43614e6605d7157c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v146, v155, v164, v489, v490, v491);
																						if ((!v496)) {
																							(v501, v502) = (v474, v475);
																							break 'b185;
																						} else {
																							if v486 {
																								v512 = (((v99.wrapping_add((((5u32.wrapping_add(((v491.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																								v513 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v85, v512);
																								v515 = (((v513.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																								v517 = splat(if ((v515 == 810440018u32)) { u32::MAX } else { 0 });
																								v518 = and_r(v485, v517);
																								v519 = bic_r(v485, v517);
																								v521 = (((base_on(&v518, (v513.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																								v522 = bsl_r(v519, splat(0u32 as u32), splat(v521 as u32));
																								(v525, v526) = (v485, splat(16u32 as u32));
																								'l200: loop {
																									'b213: {
																										v527 = any(&v525);
																										if v527 {
																											v539 = clt_r(v526, mul_r(splat(2u32 as u32), v522));
																											v540 = and_r(v525, v539);
																											v541 = any(&v540);
																											if v541 {
																												v545 = bsl_r(v540, mul_r(v526, splat(2u32 as u32)), v526);
																												v546 = bic_r(v540, v249);
																												(v525, v526) = (v546, v545);
																												continue 'l200;
																											} else {
																												break 'b213;
																											}
																										} else {
																											break 'b213;
																										}
																									}
																									v529 = bic_r(v485, v249);
																									v531 = bsl_r(v529, add_r(v474, splat(1u32 as u32)), v474);
																									v535 = bsl_r(v529, add_r(v475, mul_r(splat(4u32 as u32), add_r(v526, v522))), v475);
																									(v501, v502) = (v531, v535);
																									break 'b185;
																								}
																							} else {
																								(v501, v502) = (v474, v475);
																								break 'b185;
																							}
																						}
																					}
																				}
																				v503 = bic_r(v485, v249);
																				v504 = any(&v503);
																				if v504 {
																					v550 = bsl_r(v503, add_r(v473, splat(1u32 as u32)), v473);
																					(v472, v473, v474, v475) = (v503, v550, v501, v502);
																					continue 'l143;
																				} else {
																					(v478, v479) = (v501, v502);
																					break 'b162;
																				}
																			} else {
																				(v478, v479) = (v474, v475);
																				break 'b162;
																			}
																		} else {
																			(v478, v479) = (v474, v475);
																			break 'b162;
																		}
																	}
																	v480 = bic_r(v453, v249);
																	v481 = any(&v480);
																	if v481 {
																		v554 = bsl_r(v480, add_r(v442, splat(1u32 as u32)), v442);
																		(v441, v442, v443, v444) = (v480, v554, v478, v479);
																		continue 'l117;
																	} else {
																		(v447, v448) = (v478, v479);
																		break 'b137;
																	}
																}
															} else {
																(v447, v448) = (v443, v444);
																break 'b137;
															}
														} else {
															(v447, v448) = (v443, v444);
															break 'b137;
														}
													}
													v449 = any(&v418);
													if v449 {
														'b163: {
															v558 = cgt_r(v447, splat(8u32 as u32));
															v559 = and_r(v418, v558);
															v560 = any(&v559);
															if v560 {
																{ let a = [(v254.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v559); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v565 = v110.wrapping_add(360u64);
																(((v565 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v568 = orr_r(v249, v559);
																v571 = v568;
																break 'b163;
															} else {
																v571 = v249;
																break 'b163;
															}
														}
														v572 = bic_r(v418, v571);
														v573 = any(&v572);
														if v573 {
															v576 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v572, v110, 15u32, cat_w(v448, R([vdupq_n_u32(0); 1])));
															v578 = ceq_r(v576, R([vdupq_n_u32(0); 1]));
															v579 = and_r(v572, v578);
															v580 = orr_r(v571, v579);
															v581 = bic_r(v572, v580);
															v582 = any(&v581);
															if v582 {
																v585 = (((v171 as u64)) as *const u32).read_unaligned();
																v586 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v581, v85, v585);
																(v589, v590) = (v581, splat(0u32 as u32));
																'l198: loop {
																	'b209: {
																		v591 = any(&v589);
																		if v591 {
																			v600 = clt_r(v590, v415);
																			v601 = and_r(v589, v600);
																			v602 = any(&v601);
																			if v602 {
																				v606 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v590));
																				{ let i = words1(v606); stj_u32(v601, splat(0u32 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v610 = bic_r(v601, v580);
																				v611 = any(&v610);
																				if v611 {
																					v615 = bsl_r(v610, add_r(v590, splat(1u32 as u32)), v590);
																					(v589, v590) = (v610, v615);
																					continue 'l198;
																				} else {
																					break 'b209;
																				}
																			} else {
																				break 'b209;
																			}
																		} else {
																			break 'b209;
																		}
																	}
																	(((v586.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v581)] as u32));
																	{ let i = words1(v420); stj_u32(v581, v447, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v618, v619, v620, v621) = (v581, splat(0u32 as u32), splat(0u32 as u32), v422);
																	'l216: loop {
																		'b223: {
																			v622 = any(&v618);
																			if v622 {
																				v626 = clt_r(v619, splat(v427 as u32));
																				v627 = and_r(v618, v626);
																				v628 = any(&v627);
																				if v628 {
																					v631 = (words1(v619)[first(&v627)] as u32);
																					v632 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v627, v146, v631);
																					v634 = (((v146.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																					v639 = (((v146.wrapping_add(((v634.wrapping_add(4u32.wrapping_mul(v632)) as u64))) as u64)) as *const u32).read_unaligned();
																					v643 = (((v146.wrapping_add(((v639.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					(v646, v647, v648, v649) = (v627, splat(1u32 as u32), v620, v621);
																					'l224: loop {
																						'b231: {
																							v650 = any(&v646);
																							if v650 {
																								v658 = clt_r(v647, splat(v643 as u32));
																								v659 = and_r(v646, v658);
																								v660 = any(&v659);
																								if v660 {
																									'b236: {
																										v663 = (words1(v619)[first(&v659)] as u32);
																										v664 = (words1(v647)[first(&v659)] as u32);
																										v665 = i33698f5b171fa9b5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v146, v155, v164, v663, v664);
																										if ((v665 == 0u32)) {
																											(v675, v676) = (v648, v649);
																											break 'b236;
																										} else {
																											v670 = i43614e6605d7157c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v146, v155, v164, v663, v664, v665);
																											if ((!v670)) {
																												(v675, v676) = (v648, v649);
																												break 'b236;
																											} else {
																												if v660 {
																													v680 = v665.wrapping_sub(1u32);
																													v681 = (v680 & 255u32);
																													v683 = add_r(v421, mul_r(splat(20u32 as u32), v648));
																													v688 = (((v99.wrapping_add((((5u32.wrapping_add(v681) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																													v689 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v85, v688);
																													v691 = (((v689.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																													v693 = splat(if ((v691 == 810440018u32)) { u32::MAX } else { 0 });
																													v694 = and_r(v659, v693);
																													v695 = bic_r(v659, v693);
																													v697 = (((base_on(&v694, (v689.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																													v698 = bsl_r(v695, splat(0u32 as u32), splat(v697 as u32));
																													(v701, v702) = (v659, splat(16u32 as u32));
																													'l243: loop {
																														'b248: {
																															v703 = any(&v701);
																															if v703 {
																																v732 = clt_r(v702, mul_r(splat(2u32 as u32), v698));
																																v733 = and_r(v701, v732);
																																v734 = any(&v733);
																																if v734 {
																																	v738 = bsl_r(v733, mul_r(v702, splat(2u32 as u32)), v702);
																																	v739 = bic_r(v733, v580);
																																	(v701, v702) = (v739, v738);
																																	continue 'l243;
																																} else {
																																	break 'b248;
																																}
																															} else {
																																break 'b248;
																															}
																														}
																														v705 = bic_r(v659, v580);
																														v706 = add_r(v683, splat(0u32 as u32));
																														{ let i = words1(v706); stj_u32(v705, splat(v681 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v710 = add_r(v683, splat(4u32 as u32));
																														v712 = add64(splat64(v586 as u64), cat_w(v710, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v710); stj_u32(v705, splat(v680.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v715 = add_r(v683, splat(8u32 as u32));
																														{ let i = words1(v715); stj_u32(v705, v702, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v719 = add_r(v683, splat(12u32 as u32));
																														{ let i = words1(v719); stj_u32(v705, v649, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v723 = add_r(v683, splat(16u32 as u32));
																														v725 = add64(splat64(v586 as u64), cat_w(v723, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v723); stj_u32(v705, add_r(v649, mul_r(splat(4u32 as u32), v702)), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														(v742, v743) = (v705, splat(0u32 as u32));
																														'l249: loop {
																															'b254: {
																																v744 = any(&v742);
																																if v744 {
																																	v754 = clt_r(v743, v702);
																																	v755 = and_r(v742, v754);
																																	v756 = any(&v755);
																																	if v756 {
																																		v760 = add_r(v649, mul_r(splat(4u32 as u32), v743));
																																		{ let i = words1(v760); stj_u32(v755, splat(0u32 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																		v764 = bic_r(v755, v580);
																																		v765 = any(&v764);
																																		if v765 {
																																			v769 = bsl_r(v764, add_r(v743, splat(1u32 as u32)), v743);
																																			(v742, v743) = (v764, v769);
																																			continue 'l249;
																																		} else {
																																			break 'b254;
																																		}
																																	} else {
																																		break 'b254;
																																	}
																																} else {
																																	break 'b254;
																																}
																															}
																															v749 = bsl_r(v705, add_r(v649, mul_r(splat(4u32 as u32), add_r(v702, v698))), v649);
																															v751 = bsl_r(v705, add_r(v648, splat(1u32 as u32)), v648);
																															(v675, v676) = (v751, v749);
																															break 'b236;
																														}
																													}
																												} else {
																													(v675, v676) = (v648, v649);
																													break 'b236;
																												}
																											}
																										}
																									}
																									v677 = bic_r(v659, v580);
																									v678 = any(&v677);
																									if v678 {
																										v773 = bsl_r(v677, add_r(v647, splat(1u32 as u32)), v647);
																										(v646, v647, v648, v649) = (v677, v773, v675, v676);
																										continue 'l224;
																									} else {
																										(v652, v653) = (v675, v676);
																										break 'b231;
																									}
																								} else {
																									(v652, v653) = (v648, v649);
																									break 'b231;
																								}
																							} else {
																								(v652, v653) = (v648, v649);
																								break 'b231;
																							}
																						}
																						v654 = bic_r(v627, v580);
																						v655 = any(&v654);
																						if v655 {
																							v777 = bsl_r(v654, add_r(v619, splat(1u32 as u32)), v619);
																							(v618, v619, v620, v621) = (v654, v777, v652, v653);
																							continue 'l216;
																						} else {
																							break 'b223;
																						}
																					}
																				} else {
																					break 'b223;
																				}
																			} else {
																				break 'b223;
																			}
																		}
																		if v582 {
																			(((v260 as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v581)] as u32));
																			v271 = v580;
																			break 'b33;
																		} else {
																			v271 = v580;
																			break 'b33;
																		}
																	}
																}
															} else {
																v271 = v580;
																break 'b33;
															}
														} else {
															v271 = v571;
															break 'b33;
														}
													} else {
														v271 = v249;
														break 'b33;
													}
												}
											}
										} else {
											v271 = v249;
											break 'b33;
										}
									}
								} else {
									v271 = v249;
									break 'b33;
								}
							}
						} else {
							v271 = v249;
							break 'b33;
						}
					}
					v272 = bic_r(v250, v271);
					v273 = any(&v272);
					if v273 {
						'b48: {
							if v273 {
								(v785, v786) = (0u32, splat64(0u64 as u64));
								'l47: loop {
									(v792, v793, v794) = (v272, splat(0u32 as u32), splat(0u32 as u32));
									'l51: loop {
										'b66: {
											v795 = any(&v792);
											if v795 {
												v806 = clt_r(v793, splat(v166 as u32));
												v807 = and_r(v792, v806);
												v808 = any(&v807);
												if v808 {
													'b82: {
														v811 = ie1cc82d63d6e4a31(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v807, splat64(v85 as u64), splat64(v146 as u64), splat64(v149 as u64), splat64(v152 as u64), splat64(v155 as u64), v167, splat64(v158 as u64), splat64(v161 as u64), v793, v162, v164);
														v812 = cne_r(v811, splat(4294967295u32 as u32));
														v813 = v812;
														v814 = and_r(v807, v813);
														v815 = any(&v814);
														if v815 {
															v818 = ibaf8291a6c1f4d9e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v814, splat64(v146 as u64), splat64(v155 as u64), splat64(v158 as u64), v793, v162);
															v822 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v818), splat(4u32 as u32))));
															v825 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v814, v822), 1);
															v828 = bsl_r(v814, ceq_r(and_r(v825, splat(7)), splat(v785 as u32)), v812);
															v831 = v828;
															break 'b82;
														} else {
															v831 = v812;
															break 'b82;
														}
													}
													'b106: {
														v832 = v831;
														v833 = and_r(v807, v832);
														v834 = any(&v833);
														if v834 {
															v836 = (words1(v811)[first(&v833)] as u32);
															v837 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v833, v161, v836);
															v839 = bsl_r(v833, add_r(v794, splat(v837 as u32)), v794);
															v842 = v839;
															break 'b106;
														} else {
															v842 = v794;
															break 'b106;
														}
													}
													v843 = bic_r(v807, v271);
													v844 = any(&v843);
													if v844 {
														v847 = bsl_r(v843, add_r(v793, splat(1u32 as u32)), v793);
														(v792, v793, v794) = (v843, v847, v842);
														continue 'l51;
													} else {
														v797 = v842;
														break 'b66;
													}
												} else {
													v797 = v794;
													break 'b66;
												}
											} else {
												v797 = v794;
												break 'b66;
											}
										}
										'b84: {
											v799 = ceq_r(v797, splat(0u32 as u32));
											v800 = and_r(v272, v799);
											v801 = bic_r(v272, v800);
											v802 = bic_r(v801, v271);
											v803 = any(&v802);
											if v803 {
												v854 = (((v99.wrapping_add((((5u32.wrapping_add(v785) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v855 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v802, v85, v854);
												v856 = (words1(v797)[first(&v802)] as u32);
												v857 = ic2ce3421db5bdc38(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v802, splat64(v855 as u64), v856);
												v859 = ceq_r(v857, splat(4294967295u32 as u32));
												v860 = bic_r(v802, v859);
												v861 = bsl_r(v860, v857, splat(268435455u32 as u32));
												(v866, v867, v868, v869) = (v802, splat(0u32 as u32), v861, v786);
												'l83: loop {
													v870 = any(&v866);
													if v870 {
														v873 = clt_r(v867, splat(v166 as u32));
														v874 = and_r(v866, v873);
														v875 = any(&v874);
														if v875 {
															'b130: {
																v878 = ie1cc82d63d6e4a31(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, splat64(v85 as u64), splat64(v146 as u64), splat64(v149 as u64), splat64(v152 as u64), splat64(v155 as u64), v167, splat64(v158 as u64), splat64(v161 as u64), v867, v162, v164);
																v879 = ceq_r(v878, splat(4294967295u32 as u32));
																v880 = v879;
																v881 = bic_r(v874, v880);
																v882 = any(&v881);
																if v882 {
																	v885 = ibaf8291a6c1f4d9e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v881, splat64(v146 as u64), splat64(v155 as u64), splat64(v158 as u64), v867, v162);
																	v889 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v885), splat(4u32 as u32))));
																	v892 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v881, v889), 1);
																	v895 = bsl_r(v881, cne_r(and_r(v892, splat(7)), splat(v785 as u32)), v879);
																	v898 = v895;
																	break 'b130;
																} else {
																	v898 = v879;
																	break 'b130;
																}
															}
															'b146: {
																v899 = v898;
																v900 = bic_r(v874, v899);
																v901 = any(&v900);
																if v901 {
																	v903 = (words1(v878)[first(&v900)] as u32);
																	v904 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v900, v161, v903);
																	v906 = bsl_r(v900, splat(if ((v904 == 0u32)) { u32::MAX } else { 0 }), v898);
																	v909 = v906;
																	break 'b146;
																} else {
																	v909 = v898;
																	break 'b146;
																}
															}
															'b166: {
																v910 = v909;
																v911 = and_r(v874, v910);
																v912 = bic_r(v874, v911);
																v913 = bic_r(v912, v271);
																v914 = any(&v913);
																if v914 {
																	v919 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v878), splat(3u32 as u32))));
																	{ let i = words1(v919); stj_u32(v913, v868, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v924 = cne_r(v868, splat(268435455u32 as u32));
																	v925 = and_r(v913, v924);
																	v926 = any(&v925);
																	if v926 {
																		v934 = (words1(v878)[first(&v925)] as u32);
																		v935 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v925, v161, v934);
																		v937 = bsl_r(v925, add_r(v868, splat(v935 as u32)), v868);
																		v938 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v925, v161, v934);
																		v941 = bsl_w(v925, add64(v869, splat64(((v938 as u64)) as u64)), v869);
																		(v929, v930) = (v937, v941);
																		break 'b166;
																	} else {
																		(v929, v930) = (v868, v869);
																		break 'b166;
																	}
																} else {
																	(v929, v930) = (v868, v869);
																	break 'b166;
																}
															}
															v931 = bic_r(v874, v271);
															v932 = any(&v931);
															if v932 {
																v945 = bsl_r(v931, add_r(v867, splat(1u32 as u32)), v867);
																(v866, v867, v868, v869) = (v931, v945, v929, v930);
																continue 'l83;
															} else {
																v864 = v930;
																break 'b84;
															}
														} else {
															v864 = v869;
															break 'b84;
														}
													} else {
														v864 = v869;
														break 'b84;
													}
												}
											} else {
												v864 = v786;
												break 'b84;
											}
										}
										if v273 {
											v948 = v785.wrapping_add(1u32);
											if v273 {
												if ((v948 < 8u32)) {
													(v785, v786) = (v948, v864);
													continue 'l47;
												} else {
													v788 = v864;
													break 'b48;
												}
											} else {
												v788 = v864;
												break 'b48;
											}
										} else {
											v788 = v864;
											break 'b48;
										}
									}
								}
							} else {
								v788 = splat64(0u64 as u64);
								break 'b48;
							}
						}
						if v273 {
							(v958, v959, v960) = (v272, splat(0u32 as u32), splat(v204 as u32));
							'l60: loop {
								'b79: {
									v961 = any(&v958);
									if v961 {
										v966 = clt_r(v959, splat(v166 as u32));
										v967 = and_r(v958, v966);
										v968 = any(&v967);
										if v968 {
											'b99: {
												v971 = (words1(v959)[first(&v967)] as u32);
												v972 = ib02072d8d0c267db(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v146, v155, v158, v971, v162, v164);
												v973 = (v972 == 4294967295u32);
												if v973 {
													v981 = splat(if v973 { u32::MAX } else { 0 });
													break 'b99;
												} else {
													v977 = id4dec56bae7fb6f1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v146, v155, v158, v971, v162);
													v979 = bsl_r(v967, ceq_r(v977, R([vdupq_n_u32(0); 1])), splat(if v973 { u32::MAX } else { 0 }));
													v981 = v979;
													break 'b99;
												}
											}
											'b124: {
												v982 = v981;
												v983 = and_r(v967, v982);
												v984 = bic_r(v967, v983);
												v985 = bic_r(v984, v271);
												v986 = any(&v985);
												if v986 {
													v989 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v993 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v989 as u32), v959), splat(3u32 as u32))));
													v995 = add64(splat64(v158 as u64), cat_w(v993, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v993); stj_u32(v985, orr_r(splat(1610612736u32 as u32), v960), |j| ((0u64.wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v999 = bsl_r(v985, add_r(v960, splat(1u32 as u32)), v960);
													v1002 = v999;
													break 'b124;
												} else {
													v1002 = v960;
													break 'b124;
												}
											}
											v1003 = bic_r(v967, v271);
											v1004 = any(&v1003);
											if v1004 {
												v1007 = bsl_r(v1003, add_r(v959, splat(1u32 as u32)), v959);
												(v958, v959, v960) = (v1003, v1007, v1002);
												continue 'l60;
											} else {
												v963 = v1002;
												break 'b79;
											}
										} else {
											v963 = v960;
											break 'b79;
										}
									} else {
										v963 = v960;
										break 'b79;
									}
								}
								if v273 {
									'b114: {
										(((v254.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v963)[last(&v272)] as u32));
										if v273 {
											(v1014, v1015) = (0u32, v788);
											'l113: loop {
												(v1021, v1022, v1023) = (v272, splat(0u32 as u32), splat(0u32 as u32));
												'l125: loop {
													'b142: {
														v1024 = any(&v1021);
														if v1024 {
															v1035 = clt_r(v1022, splat(v166 as u32));
															v1036 = and_r(v1021, v1035);
															v1037 = any(&v1036);
															if v1037 {
																'b157: {
																	v1040 = (words1(v1022)[first(&v1036)] as u32);
																	v1041 = ib02072d8d0c267db(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1036, v146, v155, v158, v1040, v162, v164);
																	v1042 = (v1041 == v1014);
																	if v1042 {
																		v1045 = id4dec56bae7fb6f1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1036, v146, v155, v158, v1040, v162);
																		v1047 = bsl_r(v1036, ceq_r(v1045, R([vdupq_n_u32(0); 1])), splat(if v1042 { u32::MAX } else { 0 }));
																		v1050 = v1047;
																		break 'b157;
																	} else {
																		v1050 = splat(if v1042 { u32::MAX } else { 0 });
																		break 'b157;
																	}
																}
																v1051 = v1050;
																v1052 = and_r(v1036, v1051);
																v1054 = bsl_r(v1052, add_r(v1023, splat(1u32 as u32)), v1023);
																v1055 = bic_r(v1036, v271);
																v1056 = any(&v1055);
																if v1056 {
																	v1059 = bsl_r(v1055, add_r(v1022, splat(1u32 as u32)), v1022);
																	(v1021, v1022, v1023) = (v1055, v1059, v1054);
																	continue 'l125;
																} else {
																	v1026 = v1054;
																	break 'b142;
																}
															} else {
																v1026 = v1023;
																break 'b142;
															}
														} else {
															v1026 = v1023;
															break 'b142;
														}
													}
													'b159: {
														v1028 = ceq_r(v1026, splat(0u32 as u32));
														v1029 = and_r(v272, v1028);
														v1030 = bic_r(v272, v1029);
														v1031 = bic_r(v1030, v271);
														v1032 = any(&v1031);
														if v1032 {
															v1066 = (((v99.wrapping_add((((5u32.wrapping_add(v1014) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1067 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1031, v85, v1066);
															v1068 = (words1(v1026)[first(&v1031)] as u32);
															v1069 = ic2ce3421db5bdc38(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1031, splat64(v1067 as u64), v1068);
															v1071 = ceq_r(v1069, splat(4294967295u32 as u32));
															v1072 = bic_r(v1031, v1071);
															v1073 = bsl_r(v1072, v1069, splat(268435455u32 as u32));
															(v1078, v1079, v1080, v1081) = (v1031, splat(0u32 as u32), v1073, v1015);
															'l158: loop {
																v1082 = any(&v1078);
																if v1082 {
																	v1085 = clt_r(v1079, splat(v166 as u32));
																	v1086 = and_r(v1078, v1085);
																	v1087 = any(&v1086);
																	if v1087 {
																		'b199: {
																			v1090 = (words1(v1079)[first(&v1086)] as u32);
																			v1091 = ib02072d8d0c267db(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1086, v146, v155, v158, v1090, v162, v164);
																			v1092 = (v1091 != v1014);
																			if v1092 {
																				v1099 = splat(if v1092 { u32::MAX } else { 0 });
																				break 'b199;
																			} else {
																				v1096 = id4dec56bae7fb6f1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1086, v146, v155, v158, v1090, v162);
																				v1097 = bsl_r(v1086, v1096, splat(if v1092 { u32::MAX } else { 0 }));
																				v1099 = v1097;
																				break 'b199;
																			}
																		}
																		'b210: {
																			v1100 = v1099;
																			v1101 = and_r(v1086, v1100);
																			v1102 = bic_r(v1086, v1101);
																			v1103 = bic_r(v1102, v271);
																			v1104 = any(&v1103);
																			if v1104 {
																				v1107 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1107 as u32), v1079), splat(3u32 as u32))));
																				v1113 = add64(splat64(v158 as u64), cat_w(v1111, R([vdupq_n_u32(0); 1])));
																				{ let i = words1(v1111); stj_u32(v1103, orr_r(splat(1610612736u32 as u32), v1080), |j| ((0u64.wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1117 = cne_r(v1080, splat(268435455u32 as u32));
																				v1118 = and_r(v1103, v1117);
																				v1120 = bsl_r(v1118, add_r(v1080, splat(1u32 as u32)), v1080);
																				v1122 = bsl_w(v1118, add64(v1081, splat64(1u64 as u64)), v1081);
																				(v1125, v1126) = (v1120, v1122);
																				break 'b210;
																			} else {
																				(v1125, v1126) = (v1080, v1081);
																				break 'b210;
																			}
																		}
																		v1127 = bic_r(v1086, v271);
																		v1128 = any(&v1127);
																		if v1128 {
																			v1131 = bsl_r(v1127, add_r(v1079, splat(1u32 as u32)), v1079);
																			(v1078, v1079, v1080, v1081) = (v1127, v1131, v1125, v1126);
																			continue 'l158;
																		} else {
																			v1076 = v1126;
																			break 'b159;
																		}
																	} else {
																		v1076 = v1081;
																		break 'b159;
																	}
																} else {
																	v1076 = v1081;
																	break 'b159;
																}
															}
														} else {
															v1076 = v1015;
															break 'b159;
														}
													}
													if v273 {
														v1134 = v1014.wrapping_add(1u32);
														if v273 {
															if ((v1134 < 8u32)) {
																(v1014, v1015) = (v1134, v1076);
																continue 'l113;
															} else {
																v1017 = v1076;
																break 'b114;
															}
														} else {
															v1017 = v1076;
															break 'b114;
														}
													} else {
														v1017 = v1076;
														break 'b114;
													}
												}
											}
										} else {
											v1017 = v788;
											break 'b114;
										}
									}
									if v273 {
										v1142 = v254.wrapping_add(344u64);
										v1143 = (((v1142 as u64)) as *const u64).read_unaligned();
										(((v1142 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1143 as u64), v1017))[last(&v272)] as u64));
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

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f465683495234c2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i76b8245ca0572265(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i00c90430342d542b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f49801edc04e3f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i61d32e50d472d2f1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

