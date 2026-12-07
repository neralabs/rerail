//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98d1ae0e8a5ac53c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v98: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]);
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v87 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v89 = cge_r(v87, splat(64u32 as u32));
				v90 = bic_r(v73, v89);
				v91 = v80;
				v93 = shlv64(v91, and_r(lo::<1, 2>(cat_w(v87, R([vdupq_n_u32(0); 1]))), splat(63)));
				v98 = bsl_w(v73, bsl_w(v90, orr_r(v93, v85), v80), v72);
				v63 = v98;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i496eb23b1c14ddc7(cx, fp.wrapping_add(0), v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98dce3a726846cee(cx: Cx) {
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
	ia20e587318893a49(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_given`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98f3cef94e7e4892(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: u32;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: u32;
	'b3: {
		v4 = k;
		v27 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v32 = add_r(a3, splat(4u32 as u32));
		v35 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v32), 1);
		v36 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(12288), v4, v27, v35);
		v37 = ceq_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = bic_r(v4, v38);
		v40 = any(&v39);
		if v40 {
			v43 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v43 as u32), a1), splat(1u32 as u32))));
			v50 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v39, v47), 1);
			v54 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(0u32 as u32))));
			v57 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v39, v54), 1);
			v59 = bsl_r(v39, cne_r(v57, v36), v37);
			v62 = v59;
			break 'b3;
		} else {
			v62 = v37;
			break 'b3;
		}
	}
	'b6: {
		v63 = v62;
		v64 = bic_r(v4, v63);
		v65 = any(&v64);
		if v65 {
			v67 = a0.wrapping_add(200u64);
			v69 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v73 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v69 as u32), a1), splat(1u32 as u32))));
			v76 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v64, v73), 1);
			v77 = if61fdc86e1abcf1a(cx, fp.wrapping_add(12288), v64, v67, v76);
			v79 = bsl_r(v64, ceq_r(v77, R([vdupq_n_u32(0); 1])), v62);
			v82 = v79;
			break 'b6;
		} else {
			v82 = v62;
			break 'b6;
		}
	}
	'b11: {
		v83 = v82;
		v84 = and_r(v4, v83);
		v85 = bic_r(v4, v84);
		v86 = any(&v85);
		if v86 {
			v91 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v36), splat(2u32 as u32))));
			v94 = ldg_u32_o((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v85, v91), 1);
			v96 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v100 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v96 as u32), a1), splat(4u32 as u32))));
			v103 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v85, v100), 1);
			v105 = ceq_r(v94, splat(4294967295u32 as u32));
			v106 = and_r(v85, v105);
			v107 = orr_r(v84, v106);
			v108 = bic_r(v85, v107);
			v109 = any(&v108);
			if v109 {
				(v116, v117, v118, v119) = (v108, 0u32, splat(if false { u32::MAX } else { 0 }), v107);
				'l12: loop {
					'b17: {
						v120 = any(&v116);
						if v120 {
							v127 = add_r(a3, splat(8u32 as u32));
							v130 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v116, v127), 1);
							v132 = clt_r(splat(v117 as u32), v130);
							v133 = and_r(v116, v132);
							v134 = any(&v133);
							if v134 {
								'b20: {
									v139 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v117)));
									v140 = add_r(a3, splat(v139 as u32));
									v143 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v133, v140), 1);
									v144 = ceq_r(v143, splat(3u32 as u32));
									v145 = v144;
									v146 = and_r(v133, v145);
									v147 = any(&v146);
									if v147 {
										v150 = i7c394c3a49423126(cx, fp.wrapping_add(12288), v146, a0, v27, v36, v94, v103, v117);
										v151 = add_r(v140, splat(4u32 as u32));
										v154 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v146, v151), 1);
										v157 = ide8d86897436bd34(cx, fp.wrapping_add(12288), v146, a0, v27, v36, v94, v103, and_r(R([{ let r = 0usize; vshlq_u32(v154.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
										v159 = bsl_r(v146, ne64(v150, v157), v144);
										v162 = v159;
										break 'b20;
									} else {
										v162 = v144;
										break 'b20;
									}
								}
								'b25: {
									v163 = v162;
									v164 = and_r(v133, v163);
									v165 = bsl_r(v164, splat(if false { u32::MAX } else { 0 }), v118);
									v166 = orr_r(v119, v164);
									v167 = bic_r(v133, v166);
									v168 = any(&v167);
									if v168 {
										'b26: {
											v170 = ceq_r(v143, splat(4u32 as u32));
											v172 = orr_r(v170, ceq_r(v143, splat(5u32 as u32)));
											v173 = v172;
											v174 = and_r(v167, v173);
											v175 = any(&v174);
											if v175 {
												v183 = i7c394c3a49423126(cx, fp.wrapping_add(12288), v174, a0, v27, v36, v94, v103, v117);
												v184 = add_r(v140, splat(8u32 as u32));
												v187 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v174, v184), 1);
												v188 = cat_w(v187, R([vdupq_n_u32(0); 1]));
												v189 = add_r(v140, splat(12u32 as u32));
												v192 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v174, v189), 1);
												v198 = bsl_r(v174, ne64(v183, orr_r(v188, shl64(cat_w(v192, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v172);
												v201 = v198;
												break 'b26;
											} else {
												v201 = v172;
												break 'b26;
											}
										}
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v165);
										v205 = orr_r(v166, v203);
										(v178, v179) = (v205, v204);
										break 'b25;
									} else {
										(v178, v179) = (v166, v165);
										break 'b25;
									}
								}
								v180 = bic_r(v133, v178);
								v181 = any(&v180);
								if v181 {
									v207 = v117.wrapping_add(1u32);
									(v116, v117, v118, v119) = (v180, v207, v179, v178);
									continue 'l12;
								} else {
									(v122, v123) = (v178, v179);
									break 'b17;
								}
							} else {
								(v122, v123) = (v119, v118);
								break 'b17;
							}
						} else {
							(v122, v123) = (v119, v118);
							break 'b17;
						}
					}
					v124 = bic_r(v108, v122);
					v125 = bsl_r(v124, splat(if true { u32::MAX } else { 0 }), v123);
					v112 = v125;
					break 'b11;
				}
			} else {
				v112 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v112 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v112;
}

/// `cache_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98fce94cebe98142(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v137: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v137 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v137 != 4294967295u32)) {
								i3c6752f1ef32de47(cx, fp.wrapping_add(2048), v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					v147 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v151 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
					v152 = v126.wrapping_add(32u32);
					v154 = 4u32.wrapping_mul(v147).wrapping_add(7u32);
					v157 = v152.wrapping_add(((v154 & ((!7u32)))));
					v159 = v157.wrapping_add(8u32.wrapping_mul(v151));
					if ((v159 <= v126)) {
						return ;
					} else {
						if v77 {
							if ((v159 < v57)) {
								v126 = v159;
								continue 'l30;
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
		}
	}
}

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99112f167dfcdd08(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32, a6: bool) -> R<1> {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v304: u64;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v312: u64;
	let mut v314: u64;
	let mut v315: u64;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v337: u64;
	let mut v339: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v355: bool;
	let mut v411: u64;
	let mut v413: u64;
	let mut v414: u32;
	let mut v415: bool;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v167: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v423: bool;
	let mut v419: u64;
	let mut v420: u32;
	let mut v421: bool;
	let mut v175: u32;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v370: u64;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v375: R<1>;
	let mut v426: R<1>;
	let mut v204: bool;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v387: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v448: R<2>;
	let mut v449: u64;
	let mut v450: u64;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v459: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v408: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: u64;
	let mut v496: u64;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v508: bool;
	let mut v565: u64;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v576: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v286: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v579: R<2>;
	let mut v580: u64;
	let mut v581: u64;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v577: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v594: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v612: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v680: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: bool;
	let mut v631: R<1>;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v695: R<2>;
	let mut v696: u64;
	let mut v697: u64;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v706: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v721: bool;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v837: R<1>;
	let mut v838: u32;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: u64;
	let mut v736: u64;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: u32;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v842: bool;
	let mut v751: bool;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v860: R<1>;
	let mut v769: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v873: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v785: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v795: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v888: R<1>;
	let mut v890: R<1>;
	let mut v893: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v920: u32;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v832: u32;
	'b3: {
		v3 = k;
		v18 = 0u32;
		v35 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v40 = add_r(a2, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(39424), v3, v35, v43);
		if a6 {
			v46 = add_r(a2, splat(8u32 as u32));
			v49 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v3, v46), 1);
			v50 = sub_r(v49, splat(1u32 as u32));
			v53 = v50;
			break 'b3;
		} else {
			v53 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v55 = ceq_r(v44, splat(4294967295u32 as u32));
		v56 = and_r(v3, v55);
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			'b11: {
				v60 = add_r(a2, splat(12u32 as u32));
				v62 = add64(splat64(v37 as u64), cat_w(v60, R([vdupq_n_u32(0); 1])));
				v63 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v57, v60), 1);
				v67 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					'b14: {
						v74 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v68, v60), 1);
						v76 = and_r(R([{ let r = 0usize; vshlq_u32(v74.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
						v77 = v39.wrapping_add(324u64);
						v78 = (((v77 as u64)) as *const u32).read_unaligned();
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v78 as u32), a1), splat(2u32 as u32))));
						v85 = ldg_u32_o((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v68, v82), 1);
						v87 = i6ecc327aca2e85f6(cx, fp.wrapping_add(39424), v68, a0, a1, v44, v76, v85);
						v88 = a0.wrapping_add(200u64);
						v89 = id7f0179b6aeeb19b(cx, fp.wrapping_add(39424), v68, v35, v88, v44);
						v91 = ceq_r(v87, splat(4294967295u32 as u32));
						v92 = and_r(v68, v91);
						v93 = any(&v92);
						if v93 {
							'b17: {
								v103 = cne_r(v89, splat(4294967295u32 as u32));
								v104 = and_r(v92, v103);
								v105 = bic_r(v92, v103);
								v106 = any(&v104);
								if v106 {
									v114 = idc22e5aa377c0b1e(cx, fp.wrapping_add(39424), v104, a0, a1, a2, v89, a3, a4, a5, 0u32);
									v117 = v114;
									break 'b17;
								} else {
									v117 = splat(v18 as u32);
									break 'b17;
								}
							}
							v119 = bsl_r(v92, bsl_r(v105, splat(0u32 as u32), v117), splat(0u32 as u32));
							v120 = orr_r(v56, v92);
							(v109, v110) = (v120, v119);
							break 'b14;
						} else {
							(v109, v110) = (v56, splat(0u32 as u32));
							break 'b14;
						}
					}
					v111 = bic_r(v68, v109);
					v112 = any(&v111);
					if v112 {
						v122 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v111, v60), 1);
						v125 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v122.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
						v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v132 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v111, v129), 1);
						v133 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v125, v133);
						v136 = and_r(v111, v135);
						v137 = bsl_r(v136, splat(0u32 as u32), v110);
						v138 = orr_r(v109, v136);
						v139 = bic_r(v111, v138);
						v140 = any(&v139);
						if v140 {
							'b34: {
								v143 = v125;
								v144 = and_r(v139, v143);
								v145 = bic_r(v139, v143);
								v146 = any(&v144);
								if v146 {
									v149 = v133;
									v150 = bic_r(v144, v149);
									v151 = any(&v150);
									if v151 {
										v165 = fla((fp as u64).wrapping_add(45312), 80);
										v166 = (fp as u64).wrapping_add(45312);
										v167 = (fp as u64).wrapping_add(57344);
										i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v150, a0, v132, v166.wrapping_sub(v167));
										v171 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v172 = bsl_r(v150, v171, splat(0u32 as u32));
										v154 = v172;
										break 'b34;
									} else {
										v154 = splat(0u32 as u32);
										break 'b34;
									}
								} else {
									v154 = splat(v18 as u32);
									break 'b34;
								}
							}
							'b45: {
								v155 = bsl_r(v145, splat(0u32 as u32), v154);
								v156 = id7f0179b6aeeb19b(cx, fp.wrapping_add(39424), v139, v35, v88, v44);
								v157 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v139, v60), 1);
								v160 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v139, v161);
								v163 = any(&v162);
								if v163 {
									v175 = (((v77 as u64)) as *const u32).read_unaligned();
									v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v175 as u32), a1), splat(2u32 as u32))));
									v182 = ldg_u32_o((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v162, v179), 1);
									v185 = bsl_r(v162, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v182.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v160);
									v188 = v185;
									break 'b45;
								} else {
									v188 = v160;
									break 'b45;
								}
							}
							v189 = fla((fp as u64).wrapping_add(13568), 384);
							v190 = fla((fp as u64).wrapping_add(25856), 384);
							v191 = (fp as u64).wrapping_add(25856);
							v192 = (fp as u64).wrapping_add(75776);
							i5d8799be08efec6f(cx, fp.wrapping_add(39424), v139, a0, a1, a2, v44, v87, v191.wrapping_sub(v192));
							cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v139, 384);
							i835011a9901a8c30(cx, fp.wrapping_add(39424), v139, splat64(a0 as u64), a1, v189, a2, v44, v156);
							v197 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v139, v189);
							(v199, v200, v201, v202, v203) = (v139, v197, v138, splat(0u32 as u32), v137);
							'l50: loop {
								'b62: {
									v204 = any(&v199);
									if v204 {
										v213 = cne_r(v200, splat(4294967295u32 as u32));
										v214 = and_r(v199, v213);
										v215 = any(&v214);
										if v215 {
											'b77: {
												v218 = and_r(v214, v143);
												v219 = any(&v218);
												if v219 {
													'b83: {
														v222 = cge_r(v200, v155);
														v223 = v222;
														v224 = bic_r(v218, v223);
														v225 = any(&v224);
														if v225 {
															v235 = ifa56e1817c612e5b(cx, fp.wrapping_add(39424), v224, a0, v132, v200);
															v237 = bsl_r(v224, ceq_r(v235, R([vdupq_n_u32(0); 1])), v222);
															v240 = v237;
															break 'b83;
														} else {
															v240 = v222;
															break 'b83;
														}
													}
													v241 = bsl_r(v218, v240, v125);
													v228 = v241;
													break 'b77;
												} else {
													v228 = v125;
													break 'b77;
												}
											}
											'b92: {
												v229 = v228;
												v230 = and_r(v214, v229);
												v231 = bic_r(v214, v230);
												v232 = bic_r(v231, v201);
												v233 = any(&v232);
												if v233 {
													v243 = i20bb5158e64a766a(cx, fp.wrapping_add(50688), v232, a0, a1, a2, v44, v87, v200, splat(4294967295u32 as u32));
													v245 = ceq_r(v243, R([vdupq_n_u32(0); 1]));
													v246 = and_r(v232, v245);
													v247 = orr_r(v230, v246);
													v248 = bic_r(v232, v247);
													v249 = bic_r(v248, v201);
													v250 = any(&v249);
													if v250 {
														'b107: {
															v259 = cne_r(v156, splat(4294967295u32 as u32));
															v260 = v259;
															v261 = and_r(v249, v260);
															v262 = any(&v261);
															if v262 {
																v265 = i020ede79e880d72f(cx, fp.wrapping_add(39424), v261, a0, v35, v88, v44, v156, v87, v200, v188);
																v267 = bsl_r(v261, ceq_r(v265, R([vdupq_n_u32(0); 1])), v259);
																v270 = v267;
																break 'b107;
															} else {
																v270 = v259;
																break 'b107;
															}
														}
														v271 = v270;
														v272 = and_r(v249, v271);
														v273 = orr_r(v247, v272);
														v274 = bic_r(v249, v273);
														v275 = bic_r(v274, v201);
														v276 = any(&v275);
														if v276 {
															v278 = i3ca1c6117788290d(cx, fp.wrapping_add(39424), v275, a0, a1, a2, v200, splat((1i64 as i32) as u32), a4, a5, v202);
															v279 = bsl_r(v275, v278, v202);
															if a3 {
																v282 = bsl_r(v275, v278, v203);
																v283 = orr_r(v201, v275);
																(v253, v254, v255) = (v283, v279, v282);
																break 'b92;
															} else {
																(v253, v254, v255) = (v201, v279, v203);
																break 'b92;
															}
														} else {
															(v253, v254, v255) = (v201, v202, v203);
															break 'b92;
														}
													} else {
														(v253, v254, v255) = (v201, v202, v203);
														break 'b92;
													}
												} else {
													(v253, v254, v255) = (v201, v202, v203);
													break 'b92;
												}
											}
											v256 = bic_r(v214, v253);
											v257 = any(&v256);
											if v257 {
												v286 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v256, v189);
												(v199, v200, v201, v202, v203) = (v256, v286, v253, v254, v255);
												continue 'l50;
											} else {
												(v206, v207, v208) = (v253, v254, v255);
												break 'b62;
											}
										} else {
											(v206, v207, v208) = (v201, v202, v203);
											break 'b62;
										}
									} else {
										(v206, v207, v208) = (v201, v202, v203);
										break 'b62;
									}
								}
								v209 = bic_r(v139, v206);
								v210 = any(&v209);
								if v210 {
									'b86: {
										v290 = cne_r(v156, splat(4294967295u32 as u32));
										v291 = and_r(v209, v290);
										v292 = bic_r(v209, v290);
										v293 = any(&v291);
										if v293 {
											v296 = i2046fb21546e69bf(cx, fp.wrapping_add(39424), v291, a0, a1, a2, v156, a3, a4, a5, v207);
											v299 = v296;
											break 'b86;
										} else {
											v299 = splat(v18 as u32);
											break 'b86;
										}
									}
									v301 = bsl_r(v209, bsl_r(v292, v207, v299), v208);
									v302 = orr_r(v206, v209);
									(v96, v97, v98) = (v302, v301, v207);
									break 'b11;
								} else {
									(v96, v97, v98) = (v206, v208, v207);
									break 'b11;
								}
							}
						} else {
							(v96, v97, v98) = (v138, v137, splat(0u32 as u32));
							break 'b11;
						}
					} else {
						(v96, v97, v98) = (v109, v110, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v96, v97, v98) = (v56, splat(0u32 as u32), splat(0u32 as u32));
					break 'b11;
				}
			}
			v99 = bic_r(v57, v96);
			v100 = any(&v99);
			if v100 {
				'b26: {
					v304 = a0.wrapping_add(200u64);
					v305 = ie625f28ae00be32c(cx, fp.wrapping_add(39424), v99, v35, v304, v44);
					v307 = cne_r(v305, splat(4294967295u32 as u32));
					v308 = and_r(v99, v307);
					v309 = any(&v308);
					if v309 {
						v312 = (fp as u64).wrapping_add(39424);
						core::ptr::copy((v304 as u64) as *const u8, (v312 as u64) as *mut u8, 56);
						v314 = (fp as u64).wrapping_add(39432);
						v315 = (((v314 as u64)) as *const u64).read_unaligned();
						v317 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v305));
						v320 = ldg_u32_o((0u64.wrapping_add((v315 as u64))) as *const u8, ix_on(v308, v317), 1);
						v321 = i3ef6c1b953b7e901(cx, fp.wrapping_add(39424), v308, v304, v305);
						v323 = cge_r(v320, v321);
						v324 = and_r(v308, v323);
						v325 = bsl_r(v324, splat(0u32 as u32), v97);
						v326 = orr_r(v96, v324);
						v327 = bic_r(v308, v326);
						v328 = any(&v327);
						if v328 {
							v337 = (fp as u64).wrapping_add(45056);
							core::ptr::copy((v304 as u64) as *const u8, (v337 as u64) as *mut u8, 56);
							v339 = (((v337 as u64)) as *const u64).read_unaligned();
							v340 = (fp as u64).wrapping_add(45088);
							v341 = (((v340 as u64)) as *const u32).read_unaligned();
							v342 = add_r(splat(v341 as u32), v305);
							v346 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v339 as u64))) as *const u32, v342.0[r], v327.0[r]) }]);
							v347 = i7a377461558249a5(cx, fp.wrapping_add(47616), v327, a0, v346);
							(v350, v351, v352, v353, v354) = (v327, v320, v326, v98, v325);
							'l29: loop {
								'b43: {
									v355 = any(&v350);
									if v355 {
										v365 = clt_r(v351, v321);
										v366 = and_r(v350, v365);
										v367 = any(&v366);
										if v367 {
											'b51: {
												v370 = i87057725da760e23(cx, fp.wrapping_add(39424), v366, a0);
												if ((v370 != 0u64)) {
													{ let b = bits(&v366); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v370.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b51;
												} else {
													break 'b51;
												}
											}
											'b65: {
												v378 = ibc8bc5270656860a(cx, fp.wrapping_add(39424), v366, splat64(a0 as u64), a1, a2, v347, v351);
												v380 = ceq_r(v378, R([vdupq_n_u32(0); 1]));
												v381 = and_r(v366, v380);
												v382 = bic_r(v366, v381);
												v383 = bic_r(v382, v352);
												v384 = any(&v383);
												if v384 {
													v387 = lda_u64(add64(v347, splat64(600u64 as u64)), v383);
													v393 = lda_u32(add64(v347, add64(v387, mul64(splat64(4u64 as u64), cat_w(v351, R([vdupq_n_u32(0); 1]))))), v383);
													v394 = i3ca1c6117788290d(cx, fp.wrapping_add(39424), v383, a0, a1, a2, v351, v393, a4, a5, v353);
													v395 = bsl_r(v383, v394, v353);
													if a3 {
														v404 = bsl_r(v383, v394, v354);
														v405 = orr_r(v352, v383);
														(v398, v399, v400) = (v405, v395, v404);
														break 'b65;
													} else {
														(v398, v399, v400) = (v352, v395, v354);
														break 'b65;
													}
												} else {
													(v398, v399, v400) = (v352, v353, v354);
													break 'b65;
												}
											}
											v401 = bic_r(v366, v398);
											v402 = any(&v401);
											if v402 {
												v408 = add_r(v351, splat(1u32 as u32));
												(v350, v351, v352, v353, v354) = (v401, v408, v398, v399, v400);
												continue 'l29;
											} else {
												(v357, v358, v359) = (v398, v399, v400);
												break 'b43;
											}
										} else {
											(v357, v358, v359) = (v352, v353, v354);
											break 'b43;
										}
									} else {
										(v357, v358, v359) = (v352, v353, v354);
										break 'b43;
									}
								}
								v360 = bic_r(v327, v357);
								v361 = bsl_r(v360, v358, v359);
								v362 = orr_r(v357, v360);
								(v331, v332, v333) = (v362, v361, v358);
								break 'b26;
							}
						} else {
							(v331, v332, v333) = (v326, v325, v98);
							break 'b26;
						}
					} else {
						(v331, v332, v333) = (v96, v97, v98);
						break 'b26;
					}
				}
				v334 = bic_r(v99, v331);
				v335 = any(&v334);
				if v335 {
					'b44: {
						v411 = (fp as u64).wrapping_add(39424);
						core::ptr::copy((v304 as u64) as *const u8, (v411 as u64) as *mut u8, 56);
						v413 = (fp as u64).wrapping_add(39464);
						v414 = (((v413 as u64)) as *const u32).read_unaligned();
						v415 = (v414 <= 1u32);
						if v415 {
							v423 = v415;
							break 'b44;
						} else {
							v419 = (fp as u64).wrapping_add(39468);
							v420 = (((v419 as u64)) as *const u32).read_unaligned();
							v421 = (v420 == 2u32);
							v423 = v421;
							break 'b44;
						}
					}
					if ((!v423)) {
						v426 = bsl_r(v334, splat(0u32 as u32), v332);
						v72 = v426;
						break 'b8;
					} else {
						if v335 {
							'b66: {
								v429 = mul_r(splat(8u32 as u32), v44);
								v432 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
								v435 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v334, v432), 1);
								v438 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
								v441 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v334, v438), 1);
								v442 = ceq_r(v435, splat(4294967295u32 as u32));
								v443 = v442;
								v444 = bic_r(v334, v443);
								v445 = any(&v444);
								if v445 {
									v448 = fla((fp as u64).wrapping_add(45312), 80);
									v449 = (fp as u64).wrapping_add(45312);
									v450 = (fp as u64).wrapping_add(57344);
									i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v444, a0, v435, v449.wrapping_sub(v450));
									v454 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v455 = bsl_r(v444, v454, splat(0u32 as u32));
									v458 = v455;
									break 'b66;
								} else {
									v458 = splat(0u32 as u32);
									break 'b66;
								}
							}
							'b82: {
								v459 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v334, v60), 1);
								v463 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v459.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v464 = bic_r(v334, v463);
								v466 = bsl_r(v464, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v467 = ie824508dc89db98c(cx, fp.wrapping_add(39424), v334, a0, a1);
								v468 = v466;
								v469 = i5f9de38883d99901(cx, fp.wrapping_add(39424), v334, v304, v468, v467);
								v470 = sub_r(R([vdupq_n_u32(0); 1]), v468);
								v471 = i5f9de38883d99901(cx, fp.wrapping_add(39424), v334, v304, v470, v467);
								v473 = ceq_r(v441, splat(4294967295u32 as u32));
								v474 = and_r(v334, v473);
								v475 = any(&v474);
								if v475 {
									v479 = orr_r(v442, ceq_r(v471, R([vdupq_n_u32(0); 1])));
									v480 = and_r(v474, v479);
									v481 = bsl_r(v480, splat(0u32 as u32), v332);
									v482 = orr_r(v331, v480);
									v483 = bic_r(v474, v482);
									v484 = any(&v483);
									if v484 {
										v493 = fla((fp as u64).wrapping_add(13824), 384);
										v494 = fla((fp as u64).wrapping_add(26112), 384);
										v495 = (fp as u64).wrapping_add(26112);
										v496 = (fp as u64).wrapping_add(57856);
										ica855d72ba1e090d(cx, fp.wrapping_add(39424), v483, a0, v435, v495.wrapping_sub(v496));
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v483, 384);
										v500 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v483, v493);
										(v503, v504, v505, v506, v507) = (v483, v500, v482, v333, v481);
										'l87: loop {
											'b103: {
												v508 = any(&v503);
												if v508 {
													v518 = cne_r(v504, splat(4294967295u32 as u32));
													v519 = and_r(v503, v518);
													v520 = any(&v519);
													if v520 {
														'b113: {
															v523 = i20bb5158e64a766a(cx, fp.wrapping_add(39424), v519, a0, a1, a2, v44, v435, v504, v53);
															v524 = ceq_r(v523, R([vdupq_n_u32(0); 1]));
															v525 = v524;
															v526 = bic_r(v519, v525);
															v527 = any(&v526);
															if v527 {
																v530 = i2cc750bbcba85c69(cx, fp.wrapping_add(39424), v526, a0, a1, a2, v44, v504, (-1i64 as i32));
																v532 = bsl_r(v526, ceq_r(v530, R([vdupq_n_u32(0); 1])), v524);
																v535 = v532;
																break 'b113;
															} else {
																v535 = v524;
																break 'b113;
															}
														}
														'b125: {
															v536 = v535;
															v537 = and_r(v519, v536);
															v538 = bic_r(v519, v537);
															v539 = bic_r(v538, v505);
															v540 = any(&v539);
															if v540 {
																'b130: {
																	v542 = ifb50e823b299497a(cx, fp.wrapping_add(39424), v539, a0, a1, a2, v44, a6, v504, v470, v435, a4, a5, v506);
																	v543 = bsl_r(v539, v542, v506);
																	if a3 {
																		v553 = bsl_r(v539, cgt_r(v543, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																		v556 = v553;
																		break 'b130;
																	} else {
																		v556 = splat(if a3 { u32::MAX } else { 0 });
																		break 'b130;
																	}
																}
																v557 = v556;
																v558 = and_r(v539, v557);
																v559 = bsl_r(v558, v543, v507);
																v560 = orr_r(v505, v558);
																(v546, v547, v548) = (v560, v543, v559);
																break 'b125;
															} else {
																(v546, v547, v548) = (v505, v506, v507);
																break 'b125;
															}
														}
														v549 = bic_r(v519, v546);
														v550 = any(&v549);
														if v550 {
															v562 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v549, v493);
															(v503, v504, v505, v506, v507) = (v549, v562, v546, v547, v548);
															continue 'l87;
														} else {
															(v510, v511, v512) = (v546, v547, v548);
															break 'b103;
														}
													} else {
														(v510, v511, v512) = (v505, v506, v507);
														break 'b103;
													}
												} else {
													(v510, v511, v512) = (v505, v506, v507);
													break 'b103;
												}
											}
											v513 = bic_r(v483, v510);
											v514 = bsl_r(v513, v511, v512);
											v515 = orr_r(v510, v513);
											(v487, v488, v489) = (v515, v511, v514);
											break 'b82;
										}
									} else {
										(v487, v488, v489) = (v482, v333, v481);
										break 'b82;
									}
								} else {
									(v487, v488, v489) = (v331, v333, v332);
									break 'b82;
								}
							}
							v490 = bic_r(v334, v487);
							v491 = any(&v490);
							if v491 {
								'b106: {
									v565 = i87057725da760e23(cx, fp.wrapping_add(39424), v490, a0);
									v566 = v469;
									v567 = and_r(v490, v566);
									v568 = bic_r(v490, v566);
									v569 = any(&v567);
									if v569 {
										v572 = bic_r(v567, v473);
										v573 = any(&v572);
										if v573 {
											v579 = fla((fp as u64).wrapping_add(45312), 80);
											v580 = (fp as u64).wrapping_add(45312);
											v581 = (fp as u64).wrapping_add(57344);
											i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v572, a0, v441, v580.wrapping_sub(v581));
											v585 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v586 = bsl_r(v572, v585, splat(0u32 as u32));
											v576 = v586;
											break 'b106;
										} else {
											v576 = splat(0u32 as u32);
											break 'b106;
										}
									} else {
										v576 = splat(v18 as u32);
										break 'b106;
									}
								}
								v577 = bsl_r(v568, v458, v576);
								(v589, v590, v591, v592, v593) = (v490, v458, v487, v488, v489);
								'l110: loop {
									'b122: {
										v594 = any(&v589);
										if v594 {
											v603 = clt_r(v590, v577);
											v604 = and_r(v589, v603);
											v605 = any(&v604);
											if v605 {
												'b133: {
													if ((v565 != 0u64)) {
														{ let b = bits(&v604); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b133;
													} else {
														break 'b133;
													}
												}
												'b139: {
													v615 = ifa56e1817c612e5b(cx, fp.wrapping_add(39424), v604, a0, v441, v590);
													v616 = ceq_r(v615, R([vdupq_n_u32(0); 1]));
													v617 = v616;
													v618 = bic_r(v604, v617);
													v619 = any(&v618);
													if v619 {
														v621 = i20bb5158e64a766a(cx, fp.wrapping_add(39424), v618, a0, a1, a2, v44, v441, v590, v53);
														v623 = bsl_r(v618, ceq_r(v621, R([vdupq_n_u32(0); 1])), v616);
														v626 = v623;
														break 'b139;
													} else {
														v626 = v616;
														break 'b139;
													}
												}
												'b147: {
													v627 = v626;
													v628 = bic_r(v604, v627);
													v629 = any(&v628);
													if v629 {
														v631 = i2cc750bbcba85c69(cx, fp.wrapping_add(39424), v628, a0, a1, a2, v44, v590, (1i64 as i32));
														v633 = bsl_r(v628, ceq_r(v631, R([vdupq_n_u32(0); 1])), v626);
														v636 = v633;
														break 'b147;
													} else {
														v636 = v626;
														break 'b147;
													}
												}
												'b156: {
													v637 = v636;
													v638 = and_r(v604, v637);
													v639 = bic_r(v604, v638);
													v640 = bic_r(v639, v591);
													v641 = any(&v640);
													if v641 {
														'b161: {
															v643 = ifb50e823b299497a(cx, fp.wrapping_add(39424), v640, a0, a1, a2, v44, a6, v590, v468, v441, a4, a5, v592);
															v644 = bsl_r(v640, v643, v592);
															if a3 {
																v654 = bsl_r(v640, cgt_r(v644, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																v657 = v654;
																break 'b161;
															} else {
																v657 = splat(if a3 { u32::MAX } else { 0 });
																break 'b161;
															}
														}
														v658 = v657;
														v659 = and_r(v640, v658);
														v660 = bsl_r(v659, v644, v593);
														v661 = orr_r(v591, v659);
														(v647, v648, v649) = (v661, v644, v660);
														break 'b156;
													} else {
														(v647, v648, v649) = (v591, v592, v593);
														break 'b156;
													}
												}
												v650 = bic_r(v604, v647);
												v651 = any(&v650);
												if v651 {
													v663 = add_r(v590, splat(1u32 as u32));
													(v589, v590, v591, v592, v593) = (v650, v663, v647, v648, v649);
													continue 'l110;
												} else {
													(v596, v597, v598) = (v647, v648, v649);
													break 'b122;
												}
											} else {
												(v596, v597, v598) = (v591, v592, v593);
												break 'b122;
											}
										} else {
											(v596, v597, v598) = (v591, v592, v593);
											break 'b122;
										}
									}
									v599 = bic_r(v490, v596);
									v600 = any(&v599);
									if v600 {
										v668 = orr_r(v442, ceq_r(v471, R([vdupq_n_u32(0); 1])));
										v669 = and_r(v599, v668);
										v670 = bsl_r(v669, v597, v598);
										v671 = orr_r(v596, v669);
										v672 = bic_r(v599, v671);
										v673 = any(&v672);
										if v673 {
											(v678, v679) = (v672, v441);
											'l138: loop {
												'b146: {
													v680 = any(&v678);
													if v680 {
														v687 = cne_r(v679, splat(4294967295u32 as u32));
														v690 = and_r(v687, cne_r(v679, v435));
														v691 = and_r(v678, v690);
														v692 = any(&v691);
														if v692 {
															v695 = fla((fp as u64).wrapping_add(14336), 80);
															v696 = (fp as u64).wrapping_add(14336);
															v697 = (fp as u64).wrapping_add(48128);
															i66d9b3ba0075fbd4(cx, fp.wrapping_add(39424), v691, a0, v679, v696.wrapping_sub(v697));
															v701 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v702 = bsl_r(v691, v701, v679);
															v703 = bic_r(v691, v671);
															(v678, v679) = (v703, v702);
															continue 'l138;
														} else {
															break 'b146;
														}
													} else {
														break 'b146;
													}
												}
												'b153: {
													v683 = ceq_r(v679, v435);
													v684 = and_r(v672, v683);
													v685 = any(&v684);
													if v685 {
														v706 = bsl_r(v684, v441, v679);
														(v715, v716, v717, v718, v719, v720) = (v684, v706, splat(v18 as u32), v671, v597, v670);
														'l152: loop {
															'b166: {
																v721 = any(&v715);
																if v721 {
																	v728 = cne_r(v716, v435);
																	v729 = and_r(v715, v728);
																	v730 = any(&v729);
																	if v730 {
																		v733 = fla((fp as u64).wrapping_add(14336), 80);
																		v734 = fla((fp as u64).wrapping_add(16896), 80);
																		v735 = (fp as u64).wrapping_add(16896);
																		v736 = (fp as u64).wrapping_add(48128);
																		i66d9b3ba0075fbd4(cx, fp.wrapping_add(39424), v729, a0, v716, v735.wrapping_sub(v736));
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v729, 80);
																		v741 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v742 = bsl_r(v729, v741, v717);
																		v743 = i317a612b8e3ead77(cx, fp.wrapping_add(39424), v729, v733);
																		(v746, v747, v748, v749, v750) = (v729, 0u32, v718, v719, v720);
																		'l168: loop {
																			'b178: {
																				v751 = any(&v746);
																				if v751 {
																					v760 = clt_r(splat(v747 as u32), v743);
																					v761 = and_r(v746, v760);
																					v762 = any(&v761);
																					if v762 {
																						'b184: {
																							if ((v565 != 0u64)) {
																								{ let b = bits(&v761); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v772 = i5f8d55f0c75e63bf(cx, fp.wrapping_add(39424), v761, splat64(a0 as u64), v733, splat(v747 as u32));
																							v773 = ceq_r(v772, splat(4294967295u32 as u32));
																							v775 = orr_r(v773, cge_r(v772, v458));
																							v776 = v775;
																							v777 = bic_r(v761, v776);
																							v778 = any(&v777);
																							if v778 {
																								v780 = ifa56e1817c612e5b(cx, fp.wrapping_add(39424), v777, a0, v742, v772);
																								v782 = bsl_r(v777, ceq_r(v780, R([vdupq_n_u32(0); 1])), v775);
																								v785 = v782;
																								break 'b190;
																							} else {
																								v785 = v775;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v786 = v785;
																							v787 = bic_r(v761, v786);
																							v788 = any(&v787);
																							if v788 {
																								v790 = i20bb5158e64a766a(cx, fp.wrapping_add(39424), v787, a0, a1, a2, v44, v435, v772, v53);
																								v792 = bsl_r(v787, ceq_r(v790, R([vdupq_n_u32(0); 1])), v785);
																								v795 = v792;
																								break 'b196;
																							} else {
																								v795 = v785;
																								break 'b196;
																							}
																						}
																						'b202: {
																							v796 = v795;
																							v797 = bic_r(v761, v796);
																							v798 = any(&v797);
																							if v798 {
																								v800 = i2cc750bbcba85c69(cx, fp.wrapping_add(39424), v797, a0, a1, a2, v44, v772, (-1i64 as i32));
																								v802 = bsl_r(v797, ceq_r(v800, R([vdupq_n_u32(0); 1])), v795);
																								v805 = v802;
																								break 'b202;
																							} else {
																								v805 = v795;
																								break 'b202;
																							}
																						}
																						'b212: {
																							v806 = v805;
																							v807 = and_r(v761, v806);
																							v808 = bic_r(v761, v807);
																							v809 = bic_r(v808, v748);
																							v810 = any(&v809);
																							if v810 {
																								'b216: {
																									v812 = ifb50e823b299497a(cx, fp.wrapping_add(39424), v809, a0, a1, a2, v44, a6, v772, v470, v435, a4, a5, v749);
																									v813 = bsl_r(v809, v812, v749);
																									if a3 {
																										v823 = bsl_r(v809, cgt_r(v813, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																										v826 = v823;
																										break 'b216;
																									} else {
																										v826 = splat(if a3 { u32::MAX } else { 0 });
																										break 'b216;
																									}
																								}
																								v827 = v826;
																								v828 = and_r(v809, v827);
																								v829 = bsl_r(v828, v813, v750);
																								v830 = orr_r(v748, v828);
																								(v816, v817, v818) = (v830, v813, v829);
																								break 'b212;
																							} else {
																								(v816, v817, v818) = (v748, v749, v750);
																								break 'b212;
																							}
																						}
																						v819 = bic_r(v761, v816);
																						v820 = any(&v819);
																						if v820 {
																							v832 = v747.wrapping_add(1u32);
																							(v746, v747, v748, v749, v750) = (v819, v832, v816, v817, v818);
																							continue 'l168;
																						} else {
																							(v753, v754, v755) = (v816, v817, v818);
																							break 'b178;
																						}
																					} else {
																						(v753, v754, v755) = (v748, v749, v750);
																						break 'b178;
																					}
																				} else {
																					(v753, v754, v755) = (v748, v749, v750);
																					break 'b178;
																				}
																			}
																			v756 = bic_r(v729, v753);
																			v757 = bsl_r(v756, v742, v716);
																			(v715, v716, v717, v718, v719, v720) = (v756, v757, v742, v753, v754, v755);
																			continue 'l152;
																		}
																	} else {
																		break 'b166;
																	}
																} else {
																	break 'b166;
																}
															}
															v723 = bic_r(v684, v718);
															v724 = bsl_r(v723, v719, v720);
															v725 = orr_r(v718, v723);
															(v709, v710, v711) = (v725, v719, v724);
															break 'b153;
														}
													} else {
														(v709, v710, v711) = (v671, v597, v670);
														break 'b153;
													}
												}
												v712 = bic_r(v672, v709);
												v713 = any(&v712);
												if v713 {
													(v837, v838, v839, v840, v841) = (v712, 0u32, v709, v710, v711);
													'l167: loop {
														'b175: {
															v842 = any(&v837);
															if v842 {
																v851 = clt_r(splat(v838 as u32), v458);
																v852 = and_r(v837, v851);
																v853 = any(&v852);
																if v853 {
																	'b183: {
																		if ((v565 != 0u64)) {
																			{ let b = bits(&v852); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b183;
																		} else {
																			break 'b183;
																		}
																	}
																	'b189: {
																		v863 = id526f1d95f8931f3(cx, fp.wrapping_add(39424), v852, a0, v435, v838);
																		v864 = ceq_r(v863, R([vdupq_n_u32(0); 1]));
																		v865 = v864;
																		v866 = bic_r(v852, v865);
																		v867 = any(&v866);
																		if v867 {
																			v869 = id526f1d95f8931f3(cx, fp.wrapping_add(39424), v866, a0, v441, v838);
																			v870 = bsl_r(v866, v869, v864);
																			v873 = v870;
																			break 'b189;
																		} else {
																			v873 = v864;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v874 = v873;
																		v875 = bic_r(v852, v874);
																		v876 = any(&v875);
																		if v876 {
																			v878 = if3d31707a8c11c1d(cx, fp.wrapping_add(39424), v875, a0, a1, a2, v44, v435, v838, v53);
																			v880 = bsl_r(v875, ceq_r(v878, R([vdupq_n_u32(0); 1])), v873);
																			v883 = v880;
																			break 'b195;
																		} else {
																			v883 = v873;
																			break 'b195;
																		}
																	}
																	'b201: {
																		v884 = v883;
																		v885 = bic_r(v852, v884);
																		v886 = any(&v885);
																		if v886 {
																			v888 = i94c945c994dda46d(cx, fp.wrapping_add(39424), v885, a0, a1, a2, v44, v838, (-1i64 as i32));
																			v890 = bsl_r(v885, ceq_r(v888, R([vdupq_n_u32(0); 1])), v883);
																			v893 = v890;
																			break 'b201;
																		} else {
																			v893 = v883;
																			break 'b201;
																		}
																	}
																	'b209: {
																		v894 = v893;
																		v895 = and_r(v852, v894);
																		v896 = bic_r(v852, v895);
																		v897 = bic_r(v896, v839);
																		v898 = any(&v897);
																		if v898 {
																			'b213: {
																				v900 = if9f0a44a9fa6b661(cx, fp.wrapping_add(39424), v897, a0, a1, a2, v44, a6, v838, v470, v435, a4, a5, v840);
																				v901 = bsl_r(v897, v900, v840);
																				if a3 {
																					v911 = bsl_r(v897, cgt_r(v901, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																					v914 = v911;
																					break 'b213;
																				} else {
																					v914 = splat(if a3 { u32::MAX } else { 0 });
																					break 'b213;
																				}
																			}
																			v915 = v914;
																			v916 = and_r(v897, v915);
																			v917 = bsl_r(v916, v901, v841);
																			v918 = orr_r(v839, v916);
																			(v904, v905, v906) = (v918, v901, v917);
																			break 'b209;
																		} else {
																			(v904, v905, v906) = (v839, v840, v841);
																			break 'b209;
																		}
																	}
																	v907 = bic_r(v852, v904);
																	v908 = any(&v907);
																	if v908 {
																		v920 = v838.wrapping_add(1u32);
																		(v837, v838, v839, v840, v841) = (v907, v920, v904, v905, v906);
																		continue 'l167;
																	} else {
																		(v844, v845, v846) = (v904, v905, v906);
																		break 'b175;
																	}
																} else {
																	(v844, v845, v846) = (v839, v840, v841);
																	break 'b175;
																}
															} else {
																(v844, v845, v846) = (v839, v840, v841);
																break 'b175;
															}
														}
														v847 = bic_r(v712, v844);
														v848 = bsl_r(v847, v845, v846);
														v72 = v848;
														break 'b8;
													}
												} else {
													v72 = v711;
													break 'b8;
												}
											}
										} else {
											v72 = v670;
											break 'b8;
										}
									} else {
										v72 = v598;
										break 'b8;
									}
								}
							} else {
								v72 = v489;
								break 'b8;
							}
						} else {
							v72 = v332;
							break 'b8;
						}
					}
				} else {
					v72 = v332;
					break 'b8;
				}
			} else {
				v72 = v97;
				break 'b8;
			}
		} else {
			v72 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v72;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9914cfe14806b803(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1 as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a2 as u64)) as *const u32).read_unaligned();
		v18 = { let w0 = words1(a3); let w1 = words1(splat(v13 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v1); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
		v20 = add_r(splat(v16 as u32), mul_r(splat(8u32 as u32), a3));
		v22 = add64(splat64(v14 as u64), cat_w(v20, R([vdupq_n_u32(0); 1])));
		v23 = cge_r(v18, splat(v17 as u32));
		v24 = v23;
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i244b0ee4585f53ed(cx, fp.wrapping_add(24064), v25, a0, a2, v18);
			v29 = add_r(v28, splat(4u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v29), 1);
			v34 = bsl_r(v25, cne_r(v32, splat(0u32 as u32)), v23);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v23;
			break 'b3;
		}
	}
	'b6: {
		v38 = v37;
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = a2.wrapping_add(40u64);
			v43 = { let w0 = words1(a3); let w1 = words1(splat(v13 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v39); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
			v44 = i244b0ee4585f53ed(cx, fp.wrapping_add(13824), v39, a0, a2, v18);
			v45 = ib6523f26aca91cf5(cx, fp.wrapping_add(13824), v39, v42, v43, a0, v44);
			v46 = bsl_w(v39, v45, splat64(0u64 as u64));
			v49 = v46;
			break 'b6;
		} else {
			v49 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	stg_u64_o((0u64.wrapping_add((v14 as u64))) as *mut u8, v20, 1, v1, v49);
	return ;
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9922e01e8bee6a69(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<1>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v110: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 15] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v95, v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = i5925967a8d6fae3a(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = i15715ffd5befcfa2(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v112, v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v61 {
			i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v60);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `k0_args`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i998726c941c27d16(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	v0 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(40u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i4ab5a0bbcef8f100(cx, fp.wrapping_add(4096), v0, v18, v19, v20, a5);
	(v23, v24, v25, v26, v27) = (v0, v21, v9, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = ia250fc46d90e3a1e(cx, fp.wrapping_add(3072), v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = sx64(a4);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							ibcd4f1543501c4d9(cx, fp.wrapping_add(3072), v46, a1, 2u32, splat64(v51 as u64), v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = i96c98d111db23429(cx, fp.wrapping_add(3072), v46, a0, a1, v24, a6);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = i0aea88eb0c6bfd8e(cx, fp.wrapping_add(3072), v71, a0, a5, v24);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `k0_agg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99912543d1aa7d3f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: i64;
	let mut v102: i64;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: i64;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: i64;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: i64;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v222: R<2>;
	let mut v261: u64;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v258: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	'b3: {
		v1 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v35 = i4c3e44d2b0badfd5(cx, fp.wrapping_add(5632), v1, a0, a4, 34u32);
		v36 = i4c3e44d2b0badfd5(cx, fp.wrapping_add(5632), v1, a0, a4, 36u32);
		v37 = cne_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = ieadc42facabe0f04(cx, fp.wrapping_add(6656), v39, a0, v36);
			v45 = bsl_r(v39, ceq_r(and_r(v42, splat(65535u32 as u32)), splat(35u32 as u32)), v37);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v37;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = bic_r(v1, v49);
		v51 = bsl_r(v50, v35, v36);
		v52 = bsl_r(v50, v36, v35);
		v54 = ceq_r(v52, splat(4294967295u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			(((a5 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v55)] as u32));
			(v61, v62) = (v55, 12u32);
			break 'b6;
		} else {
			(v61, v62) = (v11, v13);
			break 'b6;
		}
	}
	'b11: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b12: {
				v66 = i4c3e44d2b0badfd5(cx, fp.wrapping_add(5632), v63, a0, v51, 41u32);
				v67 = cne_r(v66, splat(4294967295u32 as u32));
				v68 = v67;
				v69 = bic_r(v63, v68);
				v70 = any(&v69);
				if v70 {
					v75 = i4c3e44d2b0badfd5(cx, fp.wrapping_add(5632), v69, a0, v51, 42u32);
					v77 = bsl_r(v69, cne_r(v75, splat(4294967295u32 as u32)), v67);
					v80 = v77;
					break 'b12;
				} else {
					v80 = v67;
					break 'b12;
				}
			}
			'b15: {
				v81 = v80;
				v82 = and_r(v63, v81);
				v83 = any(&v82);
				if v83 {
					(((a5 as u64)) as *mut u32).write_unaligned((words1(v51)[last(&v82)] as u32));
					v86 = bsl_r(v82, splat(21u32 as u32), splat(v62 as u32));
					v87 = orr_r(v61, v82);
					(v90, v91) = (v87, v86);
					break 'b15;
				} else {
					(v90, v91) = (v61, splat(v62 as u32));
					break 'b15;
				}
			}
			v92 = bic_r(v63, v90);
			v93 = any(&v92);
			if v93 {
				'b20: {
					v95 = i4c3e44d2b0badfd5(cx, fp.wrapping_add(5632), v92, a0, v51, 35u32);
					v96 = a0.wrapping_add(184u64);
					v97 = (((v96 as u64)) as *const i64).read_unaligned();
					v98 = cat_w(a2, R([vdupq_n_u32(0); 1]));
					v99 = sx64(a3);
					v100 = ((-1i64 as i32) as i64);
					v102 = (((a0.wrapping_add(256u64) as u64)) as *const i64).read_unaligned();
					v104 = ceq_r(v95, splat(4294967295u32 as u32));
					v105 = and_r(v92, v104);
					v106 = bic_r(v92, v104);
					v108 = (((base_on(&v105, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
					v109 = any(&v106);
					if v109 {
						v112 = i98b1fc010bdbb855(cx, fp.wrapping_add(5632), v106, a0, v95);
						v113 = bsl_w(v106, v112, splat64(v108 as u64));
						v116 = v113;
						break 'b20;
					} else {
						v116 = splat64(v108 as u64);
						break 'b20;
					}
				}
				'b23: {
					ibcd4f1543501c4d9(cx, fp.wrapping_add(5632), v92, a1, 1u32, splat64(v97 as u64), v98, v99, splat64(v100 as u64), splat64(v102 as u64), v116);
					v118 = i4c3e44d2b0badfd5(cx, fp.wrapping_add(5632), v92, a0, v51, 11u32);
					v120 = cne_r(v118, splat(4294967295u32 as u32));
					v121 = and_r(v92, v120);
					v122 = any(&v121);
					if v122 {
						v124 = (((v96 as u64)) as *const i64).read_unaligned();
						ibcd4f1543501c4d9(cx, fp.wrapping_add(5632), v121, a1, 2u32, splat64(v124 as u64), v98, v99, splat64(v100 as u64), splat64((0i64 as i64) as u64), cat_w(v118, R([vdupq_n_u32(0); 1])));
						v127 = i96c98d111db23429(cx, fp.wrapping_add(5632), v121, a0, a1, v118, a5);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v121, v129);
						v131 = bsl_r(v130, v127, v91);
						v132 = orr_r(v90, v130);
						(v135, v136) = (v132, v131);
						break 'b23;
					} else {
						(v135, v136) = (v90, v91);
						break 'b23;
					}
				}
				v137 = bic_r(v92, v135);
				v138 = any(&v137);
				if v138 {
					v140 = (((v96 as u64)) as *const i64).read_unaligned();
					ibcd4f1543501c4d9(cx, fp.wrapping_add(5632), v137, a1, 2u32, splat64(v140 as u64), v98, v99, splat64(v100 as u64), splat64(v100 as u64), cat_w(v52, R([vdupq_n_u32(0); 1])));
					v143 = i96c98d111db23429(cx, fp.wrapping_add(5632), v137, a0, a1, v52, a5);
					v145 = cne_r(v143, splat(4294967295u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bsl_r(v146, v143, v136);
					v148 = orr_r(v135, v146);
					v149 = bic_r(v137, v148);
					v150 = any(&v149);
					if v150 {
						'b30: {
							v153 = i4c3e44d2b0badfd5(cx, fp.wrapping_add(5632), v149, a0, v51, 27u32);
							v155 = ceq_r(v153, splat(4294967295u32 as u32));
							v156 = and_r(v149, v155);
							v157 = any(&v156);
							if v157 {
								(((a5 as u64)) as *mut u32).write_unaligned((words1(v51)[last(&v156)] as u32));
								v161 = bsl_r(v156, splat(22u32 as u32), v147);
								v162 = orr_r(v148, v156);
								(v165, v166) = (v162, v161);
								break 'b30;
							} else {
								(v165, v166) = (v148, v147);
								break 'b30;
							}
						}
						v167 = bic_r(v149, v165);
						v168 = any(&v167);
						if v168 {
							'b35: {
								v170 = ieadc42facabe0f04(cx, fp.wrapping_add(6656), v167, a0, v153);
								v173 = cne_r(and_r(v170, splat(65535u32 as u32)), splat(23u32 as u32));
								v174 = and_r(v167, v173);
								v175 = any(&v174);
								if v175 {
									(((a5 as u64)) as *mut u32).write_unaligned((words1(v153)[last(&v174)] as u32));
									v179 = bsl_r(v174, splat(8u32 as u32), v166);
									v180 = orr_r(v165, v174);
									(v183, v184) = (v180, v179);
									break 'b35;
								} else {
									(v183, v184) = (v165, v166);
									break 'b35;
								}
							}
							v185 = bic_r(v167, v183);
							v186 = any(&v185);
							if v186 {
								v188 = a0.wrapping_add(8u64);
								v189 = (((v188 as u64)) as *const u64).read_unaligned();
								v190 = a0.wrapping_add(40u64);
								v191 = (((v188 as u64)) as *const u64).read_unaligned();
								v192 = i4ab5a0bbcef8f100(cx, fp.wrapping_add(6656), v185, v189, v190, v191, v153);
								(v195, v196, v197, v198, v199) = (v185, v192, v183, splat((0i64 as i32) as u32), v184);
								'l38: loop {
									'b43: {
										v200 = any(&v195);
										if v200 {
											v208 = cne_r(v196, splat(4294967295u32 as u32));
											v209 = and_r(v195, v208);
											v210 = any(&v209);
											if v210 {
												'b48: {
													v213 = ia250fc46d90e3a1e(cx, fp.wrapping_add(5632), v209, a0, v196);
													v215 = ceq_r(v213, R([vdupq_n_u32(0); 1]));
													v216 = and_r(v209, v215);
													v217 = bic_r(v209, v216);
													v218 = bic_r(v217, v197);
													v219 = any(&v218);
													if v219 {
														v222 = fla((fp as u64).wrapping_add(4352), 4);
														v261 = (fp as u64).wrapping_add(4352);
														v223 = if6008cc6d2ea9e71(cx, fp.wrapping_add(5632), v218, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v198, v196, v261, splat64(a5 as u64));
														v225 = cne_r(v223, splat(4294967295u32 as u32));
														v226 = and_r(v218, v225);
														v227 = bsl_r(v226, v223, v199);
														v228 = orr_r(v197, v226);
														v229 = bic_r(v218, v228);
														v230 = any(&v229);
														if v230 {
															'b53: {
																v239 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																v241 = cne_r(v239, splat(4294967295u32 as u32));
																v242 = and_r(v229, v241);
																v243 = any(&v242);
																if v243 {
																	(((a5 as u64)) as *mut u32).write_unaligned((words1(v196)[last(&v242)] as u32));
																	v247 = bsl_r(v242, splat(19u32 as u32), v227);
																	v248 = orr_r(v228, v242);
																	(v251, v252) = (v248, v247);
																	break 'b53;
																} else {
																	(v251, v252) = (v228, v227);
																	break 'b53;
																}
															}
															v253 = bic_r(v229, v216);
															v254 = bic_r(v253, v251);
															v256 = bsl_r(v254, add_r(v198, splat((1i64 as i32) as u32)), v198);
															(v233, v234, v235) = (v251, v256, v252);
															break 'b48;
														} else {
															(v233, v234, v235) = (v228, v198, v227);
															break 'b48;
														}
													} else {
														(v233, v234, v235) = (v197, v198, v199);
														break 'b48;
													}
												}
												v236 = bic_r(v209, v233);
												v237 = any(&v236);
												if v237 {
													v258 = i0aea88eb0c6bfd8e(cx, fp.wrapping_add(5632), v236, a0, v153, v196);
													(v195, v196, v197, v198, v199) = (v236, v258, v233, v234, v235);
													continue 'l38;
												} else {
													(v202, v203) = (v233, v235);
													break 'b43;
												}
											} else {
												(v202, v203) = (v197, v199);
												break 'b43;
											}
										} else {
											(v202, v203) = (v197, v199);
											break 'b43;
										}
									}
									v204 = bic_r(v185, v202);
									v205 = bsl_r(v204, splat(4294967295u32 as u32), v203);
									v73 = v205;
									break 'b11;
								}
							} else {
								v73 = v184;
								break 'b11;
							}
						} else {
							v73 = v166;
							break 'b11;
						}
					} else {
						v73 = v147;
						break 'b11;
					}
				} else {
					v73 = v136;
					break 'b11;
				}
			} else {
				v73 = v91;
				break 'b11;
			}
		} else {
			v73 = splat(v62 as u32);
			break 'b11;
		}
	}
	return v73;
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99a8e231ee4987d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99afaf710531e788(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v33: R<1>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v152: u64;
	let mut v153: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v109: bool;
	let mut v140: u32;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v180: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v182: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v183: R<1>;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v201: R<1>;
	let mut v208: bool;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v210: R<1>;
	let mut v317: R<1>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v251: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v271: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v287: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v297: bool;
	let mut v314: u32;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a6, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = i3130ba343f345636(cx, fp.wrapping_add(38912), v60, v65, a3, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 1]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = ic698424aa157fd1d(cx, fp.wrapping_add(38912), v91, a0, v104, a3, a4, a5, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 1]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(12288), 384);
						v144 = fla((fp as u64).wrapping_add(24576), 384);
						v145 = (l64(a0)[first(&v28) & 15] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							v152 = (fp as u64).wrapping_add(24576);
							v153 = (fp as u64).wrapping_add(57344);
							i9cc6d374311d81e8(cx, fp.wrapping_add(38912), v28, a0, a6, v152.wrapping_sub(v153));
							break 'b22;
						} else {
							v157 = (fp as u64).wrapping_add(24576);
							v158 = (fp as u64).wrapping_add(57344);
							ica855d72ba1e090d(cx, fp.wrapping_add(38912), v28, v145, a6, v157.wrapping_sub(v158));
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v28, 384);
					v163 = fla((fp as u64).wrapping_add(12592), 384);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12592)).wrapping_add(j as u64 * 384)) as *mut u8);
					v165 = fla((fp as u64).wrapping_add(12568), 384);
					v166 = cat_w(v45, R([vdupq_n_u32(0); 1]));
					stj_u64(v28, orr_r(v166, shl64(cat_w(v46, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12568)).wrapping_add(j as u64 * 384)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12552), 384);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12552)).wrapping_add(j as u64 * 384)) as *mut u8);
					v173 = fla((fp as u64).wrapping_add(12560), 384);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12560)).wrapping_add(j as u64 * 384)) as *mut u8);
					v175 = id8de6f534f9a2dfd(cx, fp.wrapping_add(38912), v28, v143);
					(v177, v178, v179) = (v28, v175, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v180 = any(&v177);
							if v180 {
								v186 = cne_r(v178, splat(4294967295u32 as u32));
								v187 = and_r(v177, v186);
								v188 = any(&v187);
								if v188 {
									'b35: {
										v192 = cge_r(v178, v179);
										v193 = and_r(v187, v192);
										v194 = bic_r(v187, v193);
										v195 = bic_r(v194, v27);
										v196 = any(&v195);
										if v196 {
											(v205, v206, v207) = (v195, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v208 = any(&v205);
													if v208 {
														v215 = add64(a0, splat64(176u64 as u64));
														v216 = lda_u64(v215, v205);
														v220 = lda_u32(add64(v216, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
														v223 = and_r(clt_r(splat(v206 as u32), v220), v207);
														v224 = and_r(v205, v223);
														v225 = any(&v224);
														if v225 {
															'b45: {
																v231 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v206))) as u32));
																v232 = lda_u64(v215, v224);
																v235 = lda_u32(add64(v232, cat_w(v231, R([vdupq_n_u32(0); 1]))), v224);
																v237 = ceq_r(v235, splat(3u32 as u32));
																v238 = and_r(v224, v237);
																v239 = bic_r(v224, v237);
																v240 = any(&v238);
																if v240 {
																	v243 = add64(a0, splat64(184u64 as u64));
																	v244 = lda_u64(v243, v238);
																	v245 = ic698424aa157fd1d(cx, fp.wrapping_add(38912), v238, a0, v244, a3, a6, v178, splat(v206 as u32));
																	v246 = lda_u64(v243, v238);
																	v247 = lda_u64(v215, v238);
																	v251 = lda_u32(add64(v247, cat_w(add_r(v231, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v238);
																	v254 = ic698424aa157fd1d(cx, fp.wrapping_add(38912), v238, a0, v246, a3, a6, v178, and_r(R([{ let r = 0usize; vshlq_u32(v251.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
																	v256 = bsl_r(v238, eq64(v245, v254), v207);
																	v259 = v256;
																	break 'b45;
																} else {
																	v259 = v207;
																	break 'b45;
																}
															}
															'b50: {
																v260 = any(&v239);
																if v260 {
																	'b51: {
																		v262 = ceq_r(v235, splat(4u32 as u32));
																		v265 = orr_r(v262, ceq_r(v235, splat(5u32 as u32)));
																		v266 = and_r(v239, v265);
																		v267 = bic_r(v239, v265);
																		v268 = any(&v266);
																		if v268 {
																			v276 = lda_u64(add64(a0, splat64(184u64 as u64)), v266);
																			v277 = ic698424aa157fd1d(cx, fp.wrapping_add(38912), v266, a0, v276, a3, a6, v178, splat(v206 as u32));
																			v278 = lda_u64(v215, v266);
																			v282 = lda_u32(add64(v278, cat_w(add_r(v231, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
																			v283 = cat_w(v282, R([vdupq_n_u32(0); 1]));
																			v287 = lda_u32(add64(v278, cat_w(add_r(v231, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
																			v293 = bsl_r(v266, eq64(v277, orr_r(v283, shl64(cat_w(v287, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v259);
																			v296 = v293;
																			break 'b51;
																		} else {
																			v296 = v259;
																			break 'b51;
																		}
																	}
																	v297 = any(&v267);
																	if v297 {
																		v300 = ceq_r(v235, splat(1u32 as u32));
																		v301 = and_r(v267, v300);
																		v302 = any(&v301);
																		if v302 {
																			v305 = add64(a0, splat64(184u64 as u64));
																			v306 = lda_u64(v305, v301);
																			v307 = ic698424aa157fd1d(cx, fp.wrapping_add(38912), v301, a0, v306, a3, a6, v178, splat(v206 as u32));
																			v308 = lda_u64(v305, v301);
																			v309 = ic698424aa157fd1d(cx, fp.wrapping_add(38912), v301, a0, v308, a3, a4, a5, splat(v206 as u32));
																			v311 = bsl_r(v301, eq64(v307, v309), v296);
																			v271 = v311;
																			break 'b50;
																		} else {
																			v271 = v296;
																			break 'b50;
																		}
																	} else {
																		v271 = v296;
																		break 'b50;
																	}
																} else {
																	v271 = v259;
																	break 'b50;
																}
															}
															v272 = bic_r(v224, v27);
															v273 = any(&v272);
															if v273 {
																v314 = v206.wrapping_add(1u32);
																(v205, v206, v207) = (v272, v314, v271);
																continue 'l34;
															} else {
																v210 = v271;
																break 'b42;
															}
														} else {
															v210 = v207;
															break 'b42;
														}
													} else {
														v210 = v207;
														break 'b42;
													}
												}
												v211 = v210;
												v212 = and_r(v195, v211);
												v213 = bsl_r(v212, v178, v179);
												v201 = v213;
												break 'b35;
											}
										} else {
											v201 = v179;
											break 'b35;
										}
									}
									v202 = bic_r(v187, v27);
									v203 = any(&v202);
									if v203 {
										v317 = id8de6f534f9a2dfd(cx, fp.wrapping_add(38912), v202, v143);
										(v177, v178, v179) = (v202, v317, v201);
										continue 'l25;
									} else {
										v182 = v201;
										break 'b31;
									}
								} else {
									v182 = v179;
									break 'b31;
								}
							} else {
								v182 = v179;
								break 'b31;
							}
						}
						v183 = bsl_r(v28, v182, splat(4294967295u32 as u32));
						v33 = v183;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99caa22c78f640d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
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
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v25: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = idca7797f968beed8(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = ieadc42facabe0f04(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i0aea88eb0c6bfd8e(cx, fp.wrapping_add(1536), v43, a0, splat(a1 as u32), v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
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
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

