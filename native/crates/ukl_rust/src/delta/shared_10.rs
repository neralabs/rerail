//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `scan_item`, called.
pub(super) unsafe fn i1d36c943297b8a84(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v194: R<4>;
	let mut v198: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words2(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v36 = fla(cx.fp as u64 + 2304, 24);
			i30b7d711c1d566ff(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v35, a4);
			v38 = fla(cx.fp as u64 + 11264, 24);
			cpy(at((cx.fp as u64 + 2304), iota(0), 24), at((cx.fp as u64 + 11264), iota(0), 24), &v30, 24);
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
			v50 = bsl_r(v46, sub_r(a4, a3), a4);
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
				{ let i = words2(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words2(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla(cx.fp as u64 + 10240, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				v74 = fla(cx.fp as u64 + 2816, 24);
				cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v57, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v57, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
					{ let i = words2(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words2(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla(cx.fp as u64 + 10240, 24);
					cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					v107 = fla(cx.fp as u64 + 2816, 24);
					cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v89, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v89, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
					{ let i = words2(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words2(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 2]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla(cx.fp as u64 + 1280, 32);
						v152 = fla(cx.fp as u64 + 9472, 24);
						zro(at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						{ let i = words2(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words2(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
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
					icbdbeef7269320f5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
					v178 = fla(cx.fp as u64 + 12288, 56);
					cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v172, 56);
					cpy(at((cx.fp as u64 + 3840), iota(0), 56), at((cx.fp as u64 + 5632), iota(0), 56), &v172, 56);
					v181 = and_r(v172, v131);
					v182 = bic_r(v172, v131);
					v183 = fla(cx.fp as u64 + 3890, 56);
					v184 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v185 = and_r(v184, splat(1));
					v186 = fla(cx.fp as u64 + 3888, 56);
					v187 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v182, and_r(v187, splat(1)), v185), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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

/// `rows_init`, called.
pub(super) unsafe fn i1d65110c87c5c07d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v16: i32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v70: u32;
	v0 = k;
	v16 = 0i32;
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		'b6: {
			if ((0u32 < a4)) {
				(v30, v31) = (0u32, splat(v16 as u32));
				'l5: loop {
					v32 = v30.wrapping_mul(776u32);
					v33 = add_r(a2, splat(v32 as u32));
					v34 = add_r(v33, splat(0u32 as u32));
					v36 = add64(splat64(a0 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
					v39 = add64(a3, splat64((((v30 as u64)).wrapping_mul(4u64)) as u64));
					v40 = lda_u32(v39, v0);
					{ let i = words2(v34); stj_u32(v0, and_r(v40, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v43 = add_r(v33, splat(4u32 as u32));
					v45 = add64(splat64(a0 as u64), cat_w(v43, R([vdupq_n_u32(0); 2])));
					v46 = lda_u32(v39, v0);
					v48 = ceq_r(v46, splat(65540u32 as u32));
					v49 = and_r(v0, v48);
					v50 = bic_r(v0, v48);
					v53 = bsl_r(v50, splat((0i64 as i32) as u32), bsl_r(v49, splat(((2147483648u32 as i32)) as u32), v31));
					{ let i = words2(v43); stj_u32(v0, v53, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v55 = any(&v0);
					if v55 {
						v70 = v30.wrapping_add(1u32);
						if v55 {
							if ((v70 < a4)) {
								(v30, v31) = (v70, v53);
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v57 = add_r(a1, splat(8u32 as u32));
		{ let i = words2(v57); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v61 = add_r(a1, splat(20u32 as u32));
		{ let i = words2(v61); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, splat(a4 as u32), 8u32);
		return ;
	} else {
		idc2c0a5ce8b25404(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, a0, a1, a2, v20, a4, a5);
		return ;
	}
}

/// `sw_of`, called.
pub(super) unsafe fn i1d6e6aca1fe97a2f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v9: R<2>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v56: u32;
	let mut v57: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v72: u32;
	let mut v73: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: u32;
	let mut v96: R<4>;
	let mut v98: u32;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	v9 = k;
	v29 = (((a1.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v32 = fla(cx.fp as u64 + 7168, 104);
	{ let i = words2(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10496, 216);
	v35 = fla(cx.fp as u64 + 17408, 216);
	i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
	v37 = fla(cx.fp as u64 + 44544, 216);
	cpy(at((cx.fp as u64 + 17408), iota(0), 216), at((cx.fp as u64 + 44544), iota(0), 216), &v9, 216);
	cpy(at((cx.fp as u64 + 10496), iota(0), 216), at((cx.fp as u64 + 17408), iota(0), 216), &v9, 216);
	v40 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	v41 = fla(cx.fp as u64 + 10504, 216);
	v42 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	v44 = mul_r(add_r(v40, v42), a2);
	v45 = (!63u32);
	v47 = ((383u32 & v45)).wrapping_add(4194304u32);
	v50 = v29.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v51 = fla(cx.fp as u64 + 7176, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v47 as u32), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v56 = (v47.wrapping_add(8u32.wrapping_mul(v29)).wrapping_add(63u32) & v45);
	v57 = fla(cx.fp as u64 + 7180, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v63 = (v56.wrapping_add(8u32.wrapping_mul(v50.wrapping_add(1u32))).wrapping_add(63u32) & v45);
	v64 = fla(cx.fp as u64 + 7184, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v63 as u32), |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = (v63.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v29.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v45);
	v73 = fla(cx.fp as u64 + 7188, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v72 as u32), |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v78 = and_r(add_r(add_r(splat(v72 as u32), mul_r(splat(8u32 as u32), v44)), splat(63u32 as u32)), splat(v45 as u32));
	v79 = fla(cx.fp as u64 + 7192, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v78, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = mul_r(splat(4u32 as u32), v44);
	v84 = and_r(add_r(add_r(v78, v81), splat(63u32 as u32)), splat(v45 as u32));
	v85 = fla(cx.fp as u64 + 7196, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v84, |j| (((cx.fp as u64 + 7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v89 = and_r(add_r(add_r(v84, v81), splat(63u32 as u32)), splat(v45 as u32));
	v90 = fla(cx.fp as u64 + 7232, 104);
	{ let i = words2(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v92 = fla(cx.fp as u64 + 7236, 104);
	v94 = (((v31.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v94 as u32), |j| (((cx.fp as u64 + 7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v96 = fla(cx.fp as u64 + 7240, 104);
	v98 = (((v31.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v98 as u32), |j| (((cx.fp as u64 + 7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v100 = fla(cx.fp as u64 + 7244, 104);
	v101 = fla(cx.fp as u64 + 10508, 216);
	v102 = ld_u32(((cx.fp as u64 + 10508)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v102, |j| (((cx.fp as u64 + 7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v104 = fla(cx.fp as u64 + 7248, 104);
	v105 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7252, 104);
	v108 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v108, |j| (((cx.fp as u64 + 7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v110 = fla(cx.fp as u64 + 7256, 104);
	v111 = add_r(a2, splat(128u32 as u32));
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v111, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 7260, 104);
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v118 = fla(cx.fp as u64 + 7264, 104);
	v119 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v121 = ceq_r(v119, splat(2u32 as u32));
	v122 = bic_r(v9, v121);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v128 = fla(cx.fp as u64 + 7268, 104);
	v129 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v131 = ceq_r(v129, splat(0u32 as u32));
	v132 = bic_r(v9, v131);
	v133 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v134 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v132, add_r(v133, mul_r(splat(2u32 as u32), v134)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v139 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v141 = ceq_r(v139, splat(2u32 as u32));
	v142 = and_r(v9, v141);
	v143 = bic_r(v9, v141);
	v144 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v145 = mul_r(splat(2u32 as u32), v144);
	v146 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v147 = mul_r(v145, v146);
	v148 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v149 = mul_r(splat(4u32 as u32), v148);
	v150 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v153 = bsl_r(v143, add_r(v149, mul_r(splat(6u32 as u32), v150)), v147);
	v154 = fla(cx.fp as u64 + 7204, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v89, |j| (((cx.fp as u64 + 7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v156 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(384u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7256)) as *const u8, iota(0), 104);
	v162 = and_r(add_r(add_r(v89, mul_r(v157, v158)), splat(63u32 as u32)), splat(v45 as u32));
	v163 = fla(cx.fp as u64 + 7208, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v162, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v165 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v166 = mul_r(splat(768u32 as u32), v165);
	v167 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v171 = and_r(add_r(add_r(v162, mul_r(v166, v167)), splat(63u32 as u32)), splat(v45 as u32));
	v172 = fla(cx.fp as u64 + 7212, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v171, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v174 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v175 = mul_r(splat(128u32 as u32), v174);
	v176 = ld_u32(((cx.fp as u64 + 7260)) as *const u8, iota(0), 104);
	v180 = and_r(add_r(add_r(v171, mul_r(v175, v176)), splat(63u32 as u32)), splat(v45 as u32));
	v181 = fla(cx.fp as u64 + 7216, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v180, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v183 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v187 = and_r(add_r(add_r(v180, mul_r(splat(256u32 as u32), v183)), splat(63u32 as u32)), splat(v45 as u32));
	v188 = fla(cx.fp as u64 + 7220, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v187, |j| (((cx.fp as u64 + 7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v190 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v191 = mul_r(splat(4u32 as u32), v190);
	v196 = and_r(add_r(add_r(v187, mul_r(v191, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v45 as u32));
	v197 = fla(cx.fp as u64 + 7224, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v196, |j| (((cx.fp as u64 + 7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v199 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v204 = and_r(add_r(add_r(v196, mul_r(mul_r(splat(8u32 as u32), v199), a2)), splat(63u32 as u32)), splat(v45 as u32));
	v205 = fla(cx.fp as u64 + 7228, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v204, |j| (((cx.fp as u64 + 7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v207 = add_r(v204, splat(64u32 as u32));
	v211 = and_r(add_r(add_r(v207, mul_r(splat(32u32 as u32), v153)), splat(63u32 as u32)), splat(v45 as u32));
	v212 = fla(cx.fp as u64 + 7200, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v211, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v214 = fla(cx.fp as u64 + 25600, 104);
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 7168), iota(0), 104), &v9, 104);
	return ;
}

/// `ord_of`, called.
pub(super) unsafe fn i1d7af85dd9a50f7e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v43: R<4>;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v56: u32;
	let mut v58: bool;
	let mut v121: u32;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v118: R<4>;
	v2 = k;
	v8 = 0u32;
	v20 = (cx.fp as u64 + 6144);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v20 as u64) as *mut u8, 16); }
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v23 as u32));
	v25 = fla(cx.fp as u64 + 6912, 144);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = fla(cx.fp as u64 + 11520, 80);
	ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v27 as u32));
	v30 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v33 = fla(cx.fp as u64 + 7008, 144);
	v34 = (cx.fp as u64 + 6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v2, splat(v35 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	(v38, v39) = (0u32, v8);
	'l1: loop {
		'b6: {
			v40 = add64(v25, splat64(80u64 as u64));
			v42 = ((v38 as u64)).wrapping_mul(4u64);
			v43 = add64(v40, splat64(v42 as u64));
			v44 = (((v34 as u64)) as *const u32).read_unaligned();
			v46 = splat(if ((v38 < v44)) { u32::MAX } else { 0 });
			v47 = and_r(v2, v46);
			v48 = bic_r(v2, v46);
			v49 = (((base_on(&v47, (v20 as u64)) as u64)) as *const u64).read_unaligned();
			v56 = if any(&v48) { 0u32 } else { (if any(&v47) { ((((v49.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32)) } else { v39 }) };
			{ let i = words2(iota(0)); stj_u32(v2, splat(v56 as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v58 = any(&v2);
			if v58 {
				v121 = v38.wrapping_add(1u32);
				if v58 {
					if ((v121 < 4u32)) {
						(v38, v39) = (v121, v56);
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
		v60 = fla(cx.fp as u64 + 7016, 144);
		v61 = (cx.fp as u64 + 6156);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v2, splat(v62 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 7048, 144);
		v65 = (((v61 as u64)) as *const u32).read_unaligned();
		v66 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v68 = fla(cx.fp as u64 + 19552, 104);
		v69 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v70 = add64(v66, splat64(80u64 as u64));
		v71 = (l64(v24)[first(&v2)] as u64);
		v72 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v73 = iebbf5e867a242f9d(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v71, splat(v65 as u32), v72, v70);
		{ let i = words2(iota(0)); stj_u8(v2, and_r(cne_r(v73, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v76 = fla(cx.fp as u64 + 7020, 144);
		v77 = fla(cx.fp as u64 + 6960, 144);
		v78 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v79 = fla(cx.fp as u64 + 6956, 144);
		v80 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, sub_r(v78, v80), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v83 = fla(cx.fp as u64 + 7024, 144);
		v84 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v84, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v89 = fla(cx.fp as u64 + 7028, 144);
		v91 = lda_u64(add64(v24, splat64(352u64 as u64)), v2);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(splat(384u32 as u32), (lo::<2, 4>(v91))), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v95 = fla(cx.fp as u64 + 7032, 144);
		v96 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v96, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 7036, 144);
		v100 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v101 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v103 = add_r(mul_r(splat(4u32 as u32), v101), splat(7u32 as u32));
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v100, and_r(v103, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v108 = fla(cx.fp as u64 + 7040, 144);
		v109 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v110 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v109, mul_r(splat(8u32 as u32), v110)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v114 = fla(cx.fp as u64 + 7044, 144);
		v115 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v115, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v118 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

/// `wave_head_count_inner`, called.
pub(super) unsafe fn i1d803806ae55c3a3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: R<4>;
	let mut v126: u32;
	let mut v127: R<4>;
	let mut v129: u32;
	let mut v130: R<4>;
	let mut v132: u32;
	let mut v133: R<4>;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v166: u32;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v184: R<4>;
	let mut v188: u64;
	let mut v181: bool;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v234: R<2>;
	let mut v235: u64;
	v11 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 42496);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			'b15: {
				v123 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v124 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, splat(v123 as u32));
				v126 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v127 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, splat(v126 as u32));
				v129 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, splat(v129 as u32));
				v132 = (((v77.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, splat(v132 as u32));
				v135 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v80 as u64)) as *const u32).read_unaligned();
				v137 = i0d79973af54f4a04(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v130, v133, v124, v91, v136, v135);
				v138 = add64(v124, splat64(324u64 as u64));
				v139 = lda_u32(v138, v110);
				v145 = add64(v124, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v139, v91), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
				v146 = cne_r(v137, splat(4294967295u32 as u32));
				v148 = and_r(v146, cne_r(v137, splat(4294967294u32 as u32)));
				v150 = and_r(v148, cne_r(v137, splat(4294967293u32 as u32)));
				v153 = and_r(v150, cne_r(v137, splat(4294967292u32 as u32)));
				v154 = bic_r(v110, v153);
				sta_u32(v145, v110, bsl_r(v154, splat(0u32 as u32), splat(1610612737u32 as u32)));
				v158 = ceq_r(v137, splat(4294967294u32 as u32));
				v159 = and_r(v110, v158);
				v160 = bic_r(v110, v158);
				v161 = any(&v159);
				if v161 {
					'b16: {
						v164 = fla(cx.fp as u64 + 21504, 48);
						v166 = (((v77.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, splat(v166 as u32));
						v168 = fla(cx.fp as u64 + 23040, 48);
						v169 = (l64(v127)[first(&v159)] as u64);
						v171 = eq64(v127, splat64(v169 as u64));
						v172 = bic_r(v159, v171);
						v173 = (l64(v167)[first(&v159)] as u64);
						v175 = eq64(v167, splat64(v173 as u64));
						v176 = bic_r(v159, v175);
						v177 = orr_r(v172, v176);
						v178 = any(&v177);
						if v178 {
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v77, v127, v167, 5u32, v135, 2u32);
							v184 = fla(cx.fp as u64 + 28672, 48);
							cpy(at((cx.fp as u64 + 23040), iota(0), 48), at((cx.fp as u64 + 28672), iota(0), 48), &v159, 48);
							break 'b16;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v77, v169, v173, 5u32, v135, 2u32);
							v188 = (cx.fp as u64 + 28672);
							cpy(at((cx.fp as u64 + 23040), iota(0), 48), [(v188 as u64); 8], &v159, 48);
							break 'b16;
						}
					}
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), at((cx.fp as u64 + 23040), iota(0), 48), &v159, 48);
					v192 = add64(v127, splat64(448u64 as u64));
					v193 = lda_u32(v138, v159);
					v200 = lda_u32(add64(v124, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v193, v91), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v159);
					v205 = add64(v192, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v200), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])));
					v206 = i5f6ea726782a1f48(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, splat64(v63 as u64), v130, v133, v164, v124, v91);
					{ let a = l64(v205); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v206)))); let ys = [0; 8]; let b = bits(&v159); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v181 = any(&v160);
			if v181 {
				'b21: {
					v212 = ceq_r(v137, splat(4294967293u32 as u32));
					v213 = and_r(v160, v212);
					v214 = bic_r(v160, v212);
					v215 = any(&v213);
					if v215 {
						{ let a = l64(add64(v127, splat64(324u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v213); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v220 = v88.wrapping_add(360u64);
						(((v220 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v225 = any(&v214);
				if v225 {
					v228 = ceq_r(v137, splat(4294967292u32 as u32));
					v229 = and_r(v214, v228);
					v230 = any(&v229);
					if v230 {
						{ let a = l64(add64(v127, splat64(324u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v229); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v235 = v88.wrapping_add(360u64);
						(((v235 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
}

/// `phase_encwords`, called.
pub(super) unsafe fn i1dafefead564d346(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v2: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v172: R<4>;
	let mut v176: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<4>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	v2 = k;
	v21 = (l64(a0)[first(&v2)] as u64);
	v23 = eq64(a0, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = (l64(a1)[first(&v2)] as u64);
	v27 = eq64(a1, splat64(v25 as u64));
	v28 = bic_r(v2, v27);
	v29 = orr_r(v24, v28);
	v30 = any(&v29);
	if v30 {
		v32 = add64(a0, splat64(240u64 as u64));
		v33 = lda_u64(v32, v2);
		v34 = add64(a0, splat64(300u64 as u64));
		v35 = lda_u32(v34, v2);
		v38 = lda_u32(add64(v33, cat_w(v35, R([vdupq_n_u32(0); 2]))), v2);
		(v42, v43, v44) = (v2, v38, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v42);
				if v45 {
					v104 = cgt_r(sub_r(v43, v44), splat(1u32 as u32));
					v105 = and_r(v42, v104);
					v106 = any(&v105);
					if v106 {
						v110 = R(core::array::from_fn(|r| vshlq_u32(add_r(v44, v43).0[r], vdupq_n_s32(-1))));
						v111 = lda_u64(v32, v105);
						v112 = lda_u32(v34, v105);
						v113 = add_r(v112, splat(64u32 as u32));
						v119 = lda_u32(add64(v111, cat_w(add_r(add_r(v113, mul_r(v110, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v105);
						v121 = cle_r(v119, a2);
						v122 = and_r(v105, v121);
						v123 = bic_r(v105, v121);
						v124 = bsl_r(v122, v110, v44);
						v125 = bsl_r(v123, v110, v43);
						(v42, v43, v44) = (v105, v125, v124);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v47 = lda_u32(v34, v2);
				v48 = add_r(v47, splat(64u32 as u32));
				v50 = add_r(v48, mul_r(v44, splat(32u32 as u32)));
				v51 = lda_u64(v32, v2);
				v54 = lda_u32(add64(v51, cat_w(v50, R([vdupq_n_u32(0); 2]))), v2);
				v55 = lda_u64(v32, v2);
				v59 = lda_u32(add64(v55, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v60 = lda_u64(v32, v2);
				v64 = lda_u32(add64(v60, cat_w(add_r(v50, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v65 = lda_u64(v32, v2);
				v69 = lda_u32(add64(v65, cat_w(add_r(v50, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v70 = lda_u64(v32, v2);
				v74 = lda_u32(add64(v70, cat_w(add_r(v50, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v75 = lda_u64(v32, v2);
				v79 = lda_u32(add64(v75, cat_w(add_r(v50, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v80 = lda_u64(v32, v2);
				v84 = lda_u32(add64(v80, cat_w(add_r(v50, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v85 = sub_r(a2, v84);
				v86 = fla(cx.fp as u64 + 14336, 32);
				v88 = ceq_r(v64, splat(1u32 as u32));
				v89 = bic_r(v2, v88);
				v90 = bsl_r(v89, v69, splat(0u32 as u32));
				v92 = ceq_r(v64, splat(2u32 as u32));
				v93 = bic_r(v2, v92);
				v94 = bsl_r(v93, v74, splat(0u32 as u32));
				v95 = fla(cx.fp as u64 + 15360, 32);
				v96 = (l64(v32)[first(&v2)] as u64);
				v98 = eq64(v32, splat64(v96 as u64));
				v99 = bic_r(v2, v98);
				v100 = any(&v99);
				if v100 {
					idfd494c3d0492fde(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v32, v90, v94, v79);
					v129 = fla(cx.fp as u64 + 23552, 32);
					cpy(at((cx.fp as u64 + 15360), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v2, 32);
					break 'b11;
				} else {
					ifb796ac78ab0e6c0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v96, v90, v94, v79);
					v133 = fla(cx.fp as u64 + 23552, 32);
					cpy(at((cx.fp as u64 + 15360), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v2, 32);
					break 'b11;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 14336), iota(0), 32), at((cx.fp as u64 + 15360), iota(0), 32), &v2, 32);
				v137 = and_r(v2, v88);
				v138 = any(&v137);
				if v138 {
					'b17: {
						v140 = fla(cx.fp as u64 + 16384, 32);
						v141 = (l64(v32)[first(&v137)] as u64);
						v143 = eq64(v32, splat64(v141 as u64));
						v144 = bic_r(v137, v143);
						v145 = any(&v144);
						if v145 {
							i113d3a281cae4cc5(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v137, v32, v69, v74);
							v172 = fla(cx.fp as u64 + 23552, 32);
							cpy(at((cx.fp as u64 + 16384), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v137, 32);
							break 'b17;
						} else {
							i269698b193afce7e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v137, v141, v69, v74);
							v176 = fla(cx.fp as u64 + 23552, 32);
							cpy(at((cx.fp as u64 + 16384), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v137, 32);
							break 'b17;
						}
					}
					cpy(at((cx.fp as u64 + 14336), iota(0), 32), at((cx.fp as u64 + 16384), iota(0), 32), &v137, 32);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v149 = ceq_r(v59, splat(0u32 as u32));
			v150 = bic_r(v2, v149);
			v152 = add_r(v54, bsl_r(v150, splat(56u32 as u32), splat(48u32 as u32)));
			v155 = cat_w(and_r(v152, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v158 = lda_u32(add64(a1, cat_w(v152, R([vdupq_n_u32(0); 2]))), v2);
			v162 = lo::<2, 4>(add64(v155, mul64(sx64(v158), splat64((8i64 as i64) as u64))));
			v166 = add64(a1, cat_w(add_r(v162, mul_r(splat(8u32 as u32), v85)), R([vdupq_n_u32(0); 2])));
			v168 = ie8cde7ff7cb50756(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v54, v86, v59, bsl_r(v93, splat(0u32 as u32), v74), v85);
			sta_u64(v166, v2, v168);
			return ;
		}
	} else {
		ifaf00b815581b9a8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2);
		return ;
	}
}

/// `wave_filter_write_items`'s chunk of every lane.
pub(super) unsafe fn i1e57fe6d3a85530b(cx: Cx) {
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
	i5a36319924cc7fb6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_join_count_inner`, called.
pub(super) unsafe fn i1e700126e95b5f9f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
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
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: R<4>;
	let mut v120: u32;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: R<4>;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: R<4>;
	let mut v140: u32;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: R<4>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v160: R<4>;
	let mut v164: u64;
	let mut v169: u32;
	let mut v170: R<4>;
	let mut v172: u32;
	let mut v173: R<4>;
	let mut v174: u32;
	let mut v175: R<4>;
	let mut v176: u32;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v186: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 41472);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v117 as u32));
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v120 as u32));
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v123 as u32));
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ib9b03858e4665080(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 2u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				'b15: {
					v135 = fla(cx.fp as u64 + 20736, 48);
					v136 = v71.wrapping_add(24u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					v138 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v137 as u32));
					v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v141 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v140 as u32));
					v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = fla(cx.fp as u64 + 22272, 48);
					v147 = (l64(v138)[first(&v131)] as u64);
					v149 = eq64(v138, splat64(v147 as u64));
					v150 = bic_r(v131, v149);
					v151 = (l64(v141)[first(&v131)] as u64);
					v153 = eq64(v141, splat64(v151 as u64));
					v154 = bic_r(v131, v153);
					v155 = orr_r(v150, v154);
					v156 = any(&v155);
					if v156 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v160 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v131, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v147, v151, 8u32, v143, v145);
						v164 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v164 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v131, 48);
				v169 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v170 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v169 as u32));
				v172 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v173 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v172 as u32));
				v174 = (((v122 as u64)) as *const u32).read_unaligned();
				v175 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v174 as u32));
				v176 = (((v136 as u64)) as *const u32).read_unaligned();
				v177 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v176 as u32));
				v178 = id1d37746055df4e4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), v118, v170, v173, v175, v177, v135, v121, v85, v126, 2u32, splat64(0u64 as u64), splat(0u32 as u32));
				v180 = lda_u32(add64(v121, splat64(324u64 as u64)), v131);
				v186 = add64(v121, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v85), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
				sta_u32(v186, v131, orr_r(splat(536870912u32 as u32), v178));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `change_rows_change_items_inner`, called.
pub(super) unsafe fn i1e7cd6d11bfc4526(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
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
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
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
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i56be8494a0b19c33(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_semi_write_inner`, called.
pub(super) unsafe fn i1e8b790d86348d91(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v116: R<2>;
	let mut v119: u32;
	let mut v120: R<4>;
	let mut v122: u32;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: R<4>;
	let mut v160: u32;
	let mut v161: R<4>;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: R<4>;
	let mut v184: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v195: u32;
	let mut v196: R<4>;
	let mut v199: R<4>;
	let mut v200: bool;
	let mut v203: u32;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v210: u32;
	let mut v211: R<4>;
	let mut v213: u32;
	let mut v214: R<4>;
	let mut v215: u32;
	let mut v216: R<4>;
	let mut v217: u32;
	let mut v218: R<4>;
	let mut v220: R<2>;
	v10 = k;
	v49 = 0u64;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64 + 7936);
	v60 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64 + 41984);
	{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v60 as u64) as *mut u8, 176); }
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
	v65 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v87 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v92 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v87, splat(v92 as u32));
			v94 = v93;
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v99 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v100 = (v99 != 0u32);
					if v100 {
						v115 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v113 = bsl_r(v95, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
						v115 = v113;
						break 'b8;
					}
				}
				v116 = bsl_r(v95, v115, v93);
				v103 = v116;
				break 'b7;
			} else {
				v103 = v93;
				break 'b7;
			}
		}
		v104 = v103;
		v105 = and_r(v10, v104);
		v106 = bic_r(v10, v105);
		v107 = any(&v106);
		if v107 {
			v119 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, splat(v119 as u32));
			v122 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, splat(v122 as u32));
			v125 = lda_u32(add64(v123, splat64(324u64 as u64)), v106);
			v132 = lda_u32(add64(v123, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v125, v87), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v106);
			v133 = (((v76 as u64)) as *const u32).read_unaligned();
			v136 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v137 = and_r(v106, v136);
			v138 = orr_r(v105, v137);
			v139 = bic_r(v106, v138);
			v140 = any(&v139);
			if v140 {
				v143 = v73.wrapping_add(20u64);
				v144 = (((v143 as u64)) as *const u32).read_unaligned();
				v145 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v139, v59, splat(v144 as u32));
				v146 = ib9b03858e4665080(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v139, v120, v145, v123, v87, v133, 3u32);
				v148 = ceq_r(v146, splat(4294967295u32 as u32));
				v149 = and_r(v139, v148);
				v150 = orr_r(v138, v149);
				v151 = bic_r(v139, v150);
				v152 = any(&v151);
				if v152 {
					'b17: {
						v155 = fla(cx.fp as u64 + 21248, 48);
						v156 = v73.wrapping_add(24u64);
						v157 = (((v156 as u64)) as *const u32).read_unaligned();
						v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, splat(v157 as u32));
						v160 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, splat(v160 as u32));
						v163 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v165 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v166 = fla(cx.fp as u64 + 22784, 48);
						v167 = (l64(v158)[first(&v151)] as u64);
						v169 = eq64(v158, splat64(v167 as u64));
						v170 = bic_r(v151, v169);
						v171 = (l64(v161)[first(&v151)] as u64);
						v173 = eq64(v161, splat64(v171 as u64));
						v174 = bic_r(v151, v173);
						v175 = orr_r(v170, v174);
						v176 = any(&v175);
						if v176 {
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v73, v158, v161, 8u32, v163, v165);
							v180 = fla(cx.fp as u64 + 28160, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 28160), iota(0), 48), &v151, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v73, v167, v171, 8u32, v163, v165);
							v184 = (cx.fp as u64 + 28160);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v184 as u64); 8], &v151, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v151, 48);
						v188 = i8a4e6d2ef2dd2575(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v120, v123, v87, v133);
						v189 = v188;
						v190 = and_r(v151, v189);
						v191 = bic_r(v151, v189);
						v192 = any(&v190);
						if v192 {
							v195 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v196 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v190, v59, splat(v195 as u32));
							v199 = v196;
							break 'b20;
						} else {
							v199 = splat64(v49 as u64);
							break 'b20;
						}
					}
					'b23: {
						v200 = any(&v191);
						if v200 {
							v203 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v204 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v191, v59, splat(v203 as u32));
							v205 = bsl_w(v191, v204, v199);
							v208 = v205;
							break 'b23;
						} else {
							v208 = v199;
							break 'b23;
						}
					}
					v210 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v211 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, splat(v210 as u32));
					v213 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v214 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, splat(v213 as u32));
					v215 = (((v143 as u64)) as *const u32).read_unaligned();
					v216 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, splat(v215 as u32));
					v217 = (((v156 as u64)) as *const u32).read_unaligned();
					v218 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, splat(v217 as u32));
					v220 = id1d37746055df4e4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, splat64(v59 as u64), v120, v211, v214, v216, v218, v155, v123, v87, v146, 3u32, v208, and_r(v132, splat(268435455u32 as u32)));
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

/// `sk_group_add_own_rows`, called.
pub(super) unsafe fn i1ecc7d65353486c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: R<4>;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = if93ecc383b1090d0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, splat(v10 as u32), splat(a2 as u32));
			ib1d7451972483d94(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
						continue 'l3;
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

/// `wave_source_count_inner`, called.
pub(super) unsafe fn i1f0540f768d419f8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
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
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: R<4>;
	let mut v120: u32;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: R<4>;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: R<4>;
	let mut v140: u32;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: R<4>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v160: R<4>;
	let mut v164: u64;
	let mut v169: u32;
	let mut v170: R<4>;
	let mut v172: u32;
	let mut v173: R<4>;
	let mut v174: u32;
	let mut v175: R<4>;
	let mut v176: u32;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v186: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 41472);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v117 as u32));
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v120 as u32));
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v123 as u32));
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ib9b03858e4665080(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 1u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				'b15: {
					v135 = fla(cx.fp as u64 + 20736, 48);
					v136 = v71.wrapping_add(24u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					v138 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v137 as u32));
					v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v141 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v140 as u32));
					v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = fla(cx.fp as u64 + 22272, 48);
					v147 = (l64(v138)[first(&v131)] as u64);
					v149 = eq64(v138, splat64(v147 as u64));
					v150 = bic_r(v131, v149);
					v151 = (l64(v141)[first(&v131)] as u64);
					v153 = eq64(v141, splat64(v151 as u64));
					v154 = bic_r(v131, v153);
					v155 = orr_r(v150, v154);
					v156 = any(&v155);
					if v156 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v160 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v131, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v147, v151, 8u32, v143, v145);
						v164 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v164 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v131, 48);
				v169 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v170 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v169 as u32));
				v172 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v173 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v172 as u32));
				v174 = (((v122 as u64)) as *const u32).read_unaligned();
				v175 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v174 as u32));
				v176 = (((v136 as u64)) as *const u32).read_unaligned();
				v177 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v176 as u32));
				v178 = id1d37746055df4e4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), v118, v170, v173, v175, v177, v135, v121, v85, v126, 1u32, splat64(0u64 as u64), splat(0u32 as u32));
				v180 = lda_u32(add64(v121, splat64(324u64 as u64)), v131);
				v186 = add64(v121, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v85), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
				sta_u32(v186, v131, orr_r(splat(268435456u32 as u32), v178));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_filter_count_items`'s chunk of every lane.
pub(super) unsafe fn i1f2e45f30eb45abe(cx: Cx) {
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
	ibdb6c0ea936ca90e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_ranks_inner`, called.
pub(super) unsafe fn i1fdac92b6fa668f6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v81: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v240: R<4>;
	let mut v241: bool;
	let mut v244: R<4>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v259: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v279: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v292: R<4>;
	let mut v296: R<4>;
	let mut v299: R<4>;
	let mut v300: u64;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<4>;
	let mut v317: u64;
	let mut v320: R<4>;
	let mut v321: bool;
	let mut v324: R<4>;
	let mut v328: R<4>;
	let mut v331: R<2>;
	let mut v332: R<4>;
	let mut v335: R<4>;
	let mut v339: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 114176);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words2(v58)[first(&v62)] as u32);
				v68 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(8u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				'b12: {
					v126 = fla(cx.fp as u64 + 19968, 208);
					v127 = fla(cx.fp as u64 + 26624, 208);
					v128 = (l64(v75)[first(&v123)] as u64);
					v129 = (l64(v81)[first(&v123)] as u64);
					i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v128, v129, true);
					v131 = fla(cx.fp as u64 + 116736, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 116736), iota(0), 208), &v123, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v123, 208);
					v134 = fla(cx.fp as u64 + 33280, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20172, 208);
					v139 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v140 = fla(cx.fp as u64 + 35328, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 100352, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 100352), iota(0), 64), &v123, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 100352, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 100352), iota(0), 64), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 37632, 104);
					v161 = lda_u32(add64(v75, splat64(12u64 as u64)), v123);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 97280, 64);
					cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v167 = lda_u32(add64(v165, splat64(4u64 as u64)), v123);
					v168 = fla(cx.fp as u64 + 40960, 104);
					v169 = (l64(v162)[first(&v123)] as u64);
					v171 = eq64(v162, splat64(v169 as u64));
					v172 = bic_r(v123, v171);
					v173 = (l64(v126)[first(&v123)] as u64);
					v175 = eq64(v126, splat64(v173 as u64));
					v176 = bic_r(v123, v175);
					v177 = orr_r(v172, v176);
					v178 = any(&v177);
					if v178 {
						i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 122880, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 122880), iota(0), 104), &v123, 104);
						break 'b15;
					} else {
						i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 122880, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 122880), iota(0), 104), &v123, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v123, 104);
					v189 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(20u64 as u64)), v123);
					v193 = clt_r(v94, v191);
					v194 = and_r(v123, v193);
					v195 = any(&v194);
					if v195 {
						ie55414137b9c3822(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v194, v126, v134, v159, v158, v94);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
					v201 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v203 = lda_u32(add64(v201, splat64(0u64 as u64)), v123);
					v205 = clt_r(v94, v203);
					v206 = and_r(v123, v205);
					v207 = any(&v206);
					if v207 {
						v209 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v210 = fla(cx.fp as u64 + 33296, 64);
						v211 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v206, 64);
						v213 = fla(cx.fp as u64 + 99328, 16);
						v214 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u64(v206, v214, |j| (((cx.fp as u64 + 99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v216 = fla(cx.fp as u64 + 99336, 16);
						v217 = fla(cx.fp as u64 + 97304, 64);
						v218 = ld_u32(((cx.fp as u64 + 97304)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v218, |j| (((cx.fp as u64 + 99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v220 = fla(cx.fp as u64 + 99340, 16);
						v221 = fla(cx.fp as u64 + 97324, 64);
						v222 = ld_u32(((cx.fp as u64 + 97324)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v222, |j| (((cx.fp as u64 + 99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v224 = fla(cx.fp as u64 + 99840, 16);
						cpy(at((cx.fp as u64 + 99840), iota(0), 16), at((cx.fp as u64 + 99328), iota(0), 16), &v206, 16);
						v226 = fla(cx.fp as u64 + 44288, 16);
						cpy(at((cx.fp as u64 + 44288), iota(0), 16), at((cx.fp as u64 + 99840), iota(0), 16), &v206, 16);
						cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v206, 64);
						v229 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
						v231 = lda_u32(add64(v229, splat64(0u64 as u64)), v206);
						v232 = i1b1db187c8a11f70(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v206, v226, v231, v94);
						sta_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v232)), R([vdupq_n_u32(0); 2]))), v206, v94);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v240 = fla(cx.fp as u64 + 44800, 216);
					v241 = any(&v176);
					if v241 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v126);
						v244 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v123, 216);
						break 'b24;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v173);
						v248 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v251 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
					v252 = fla(cx.fp as u64 + 51712, 216);
					if v241 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v126);
						v255 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v123, 216);
						break 'b27;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v173);
						v259 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v123, 216);
						break 'b27;
					}
				}
				v263 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v264 = add_r(v251, v263);
				cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
				v266 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v268 = lda_u32(add64(v266, splat64(4u64 as u64)), v123);
				v271 = clt_r(v94, mul_r(v264, v268));
				v272 = and_r(v123, v271);
				v273 = any(&v272);
				if v273 {
					'b32: {
						v275 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v276 = fla(cx.fp as u64 + 37656, 104);
						v277 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v278 = fla(cx.fp as u64 + 67584, 472);
						v279 = (l64(v126)[first(&v272)] as u64);
						v281 = eq64(v126, splat64(v279 as u64));
						v282 = bic_r(v272, v281);
						v283 = (l64(v158)[first(&v272)] as u64);
						v285 = eq64(v158, splat64(v283 as u64));
						v286 = bic_r(v272, v285);
						v287 = orr_r(v282, v286);
						v288 = any(&v287);
						if v288 {
							if46ed5f0e2adeca3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126, v158);
							v292 = fla(cx.fp as u64 + 134144, 472);
							cpy(at((cx.fp as u64 + 67584), iota(0), 472), at((cx.fp as u64 + 134144), iota(0), 472), &v272, 472);
							break 'b32;
						} else {
							idd525446a970c8c7(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279, v283);
							v296 = fla(cx.fp as u64 + 134144, 472);
							cpy(at((cx.fp as u64 + 67584), iota(0), 472), at((cx.fp as u64 + 134144), iota(0), 472), &v272, 472);
							break 'b32;
						}
					}
					'b35: {
						v299 = fla(cx.fp as u64 + 58624, 280);
						v300 = (l64(v159)[first(&v272)] as u64);
						v302 = eq64(v159, splat64(v300 as u64));
						v303 = bic_r(v272, v302);
						v304 = (l64(v278)[first(&v272)] as u64);
						v306 = eq64(v278, splat64(v304 as u64));
						v307 = bic_r(v272, v306);
						v308 = orr_r(v303, v307);
						v309 = orr_r(v308, v286);
						v310 = any(&v309);
						if v310 {
							id50502d03de48862(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v159, v278, v158);
							v313 = fla(cx.fp as u64 + 124928, 280);
							cpy(at((cx.fp as u64 + 58624), iota(0), 280), at((cx.fp as u64 + 124928), iota(0), 280), &v272, 280);
							break 'b35;
						} else {
							i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v300, v304, v283);
							v317 = (cx.fp as u64 + 124928);
							cpy(at((cx.fp as u64 + 58624), iota(0), 280), [(v317 as u64); 8], &v272, 280);
							break 'b35;
						}
					}
					'b38: {
						v320 = fla(cx.fp as u64 + 82688, 216);
						v321 = any(&v282);
						if v321 {
							i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126);
							v324 = fla(cx.fp as u64 + 112640, 216);
							cpy(at((cx.fp as u64 + 82688), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v272, 216);
							break 'b38;
						} else {
							i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279);
							v328 = fla(cx.fp as u64 + 112640, 216);
							cpy(at((cx.fp as u64 + 82688), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v272, 216);
							break 'b38;
						}
					}
					'b41: {
						v331 = ld_u32(((cx.fp as u64 + 82688)) as *const u8, iota(0), 216);
						v332 = fla(cx.fp as u64 + 89600, 216);
						if v321 {
							i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126);
							v335 = fla(cx.fp as u64 + 112640, 216);
							cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v272, 216);
							break 'b41;
						} else {
							i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279);
							v339 = fla(cx.fp as u64 + 112640, 216);
							cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v272, 216);
							break 'b41;
						}
					}
					v343 = ld_u32(((cx.fp as u64 + 89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v344 = add_r(v331, v343);
					cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v272, 64);
					v346 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v348 = lda_u32(add64(v346, splat64(4u64 as u64)), v272);
					v350 = i76ca9a01f5ed3190(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v299, mul_r(v344, v348), v94);
					sta_u32(add64(v275, cat_w(add_r(v277, mul_r(splat(4u32 as u32), v350)), R([vdupq_n_u32(0); 2]))), v272, v94);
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
		ib25f7b18f37f4d54(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_t_hop`, called.
pub(super) unsafe fn i1ffcb449ebb69a85(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `wv_xemit`, called.
pub(super) unsafe fn i20201091fd284982(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1)] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					id224f8a7cf1374fe(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = ia3d263f35a38a04e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

