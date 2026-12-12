//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_pv_head_term`, called.
pub(super) unsafe extern "C" fn i0d34eda9061660dc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: i64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		sta_u64(a4, v2, splat64((0i64 as i64) as u64));
		v23 = add64(a2, splat64(28u64 as u64));
		v24 = lda_u32(v23, v2);
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a2, v27);
			v32 = lda_u64(add64(a2, splat64(8u64 as u64)), v27);
			v33 = ((-1i64 as i32) as i64);
			v35 = { let c0: R<4> = splat64(v33 as u64); let c1: R<4> = splat64(v33 as u64); let c2: R<4> = splat64(((a3 as i64)) as u64); icc6da9e946717fb8(cx, fp.wrapping_add(10240), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], v30[0], v30[1], v30[2], v30[3], v32[0], v32[1], v32[2], v32[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
			v37 = ceq_r(v35, splat(4294967295u32 as u32));
			v38 = bic_r(v27, v37);
			v39 = any(&v38);
			if v39 {
				v47 = lda_u64(a2, v38);
				v49 = { let c0: R<4> = cat_w(v35, R([vdupq_n_u32(0); 2])); if618431f8f56b4a1(cx, fp.wrapping_add(10240), v38[0], v38[1], a0[0], a0[1], a0[2], a0[3], v47[0], v47[1], v47[2], v47[3], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], a4[2], a4[3]) };
				v50 = bsl_r(v38, v49, splat(0u32 as u32));
				(v42, v43) = (v27, v50);
				break 'b5;
			} else {
				(v42, v43) = (v27, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v42, v43) = (v10, splat(v14 as u32));
			break 'b5;
		}
	}
	'b10: {
		v44 = bic_r(v2, v42);
		v45 = any(&v44);
		if v45 {
			'b11: {
				v53 = lda_u32(v23, v44);
				v55 = ceq_r(v53, splat(1u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					v63 = lda_u32(add64(a2, splat64(32u64 as u64)), v56);
					v64 = { let c0: R<2> = splat(a3 as u32); if545c6a0823f7789(cx, fp.wrapping_add(10240), v56[0], v56[1], a1[0], a1[1], a1[2], a1[3], v63[0], v63[1], c0[0], c0[1]) };
					sta_u64(a4, v56, v64);
					v66 = bsl_r(v56, splat(1u32 as u32), v43);
					v67 = orr_r(v42, v56);
					(v70, v71) = (v67, v66);
					break 'b11;
				} else {
					(v70, v71) = (v42, v43);
					break 'b11;
				}
			}
			v72 = bic_r(v44, v70);
			v73 = any(&v72);
			if v73 {
				'b16: {
					v75 = add64(a2, splat64(32u64 as u64));
					v76 = lda_u32(v75, v72);
					v80 = lda_u32_o(add64(a1, cat_w(add_r(v76, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
					v82 = clt_r(splat(a3 as u32), v80);
					v83 = and_r(v72, v82);
					v84 = any(&v83);
					if v84 {
						v87 = lda_u32(v75, v83);
						v88 = add_r(v87, splat(56u32 as u32));
						v93 = lda_u64_o(add64(a1, cat_w(add_r(v88, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 2]))), v83);
						sta_u64(a4, v83, v93);
						v95 = bsl_r(v83, splat(1u32 as u32), v71);
						v96 = orr_r(v70, v83);
						(v99, v100) = (v96, v95);
						break 'b16;
					} else {
						(v99, v100) = (v70, v71);
						break 'b16;
					}
				}
				v101 = bic_r(v72, v99);
				v102 = any(&v101);
				if v102 {
					'b21: {
						v104 = lda_u32(v75, v101);
						v108 = lda_u32_o(add64(a1, cat_w(add_r(v104, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v101);
						v110 = ceq_r(v108, splat(1u32 as u32));
						v111 = and_r(v101, v110);
						v112 = any(&v111);
						if v112 {
							sta_u64(a4, v111, splat64((1i64 as i64) as u64));
							v116 = bsl_r(v111, splat(5u32 as u32), v100);
							v117 = orr_r(v99, v111);
							(v120, v121) = (v117, v116);
							break 'b21;
						} else {
							(v120, v121) = (v99, v100);
							break 'b21;
						}
					}
					v122 = bic_r(v101, v120);
					v123 = any(&v122);
					if v123 {
						'b26: {
							v125 = lda_u64(a2, v122);
							v127 = lda_u64(add64(a2, splat64(8u64 as u64)), v122);
							v128 = lda_u32(v75, v122);
							v132 = lda_u32_o(add64(a1, cat_w(add_r(v128, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v122);
							v134 = sx64(v132);
							v136 = { let c0: R<4> = splat64((((-1i64 as i32) as i64)) as u64); let c1: R<4> = splat64((0i64 as i64) as u64); icc6da9e946717fb8(cx, fp.wrapping_add(10240), v122[0], v122[1], a0[0], a0[1], a0[2], a0[3], v125[0], v125[1], v125[2], v125[3], v127[0], v127[1], v127[2], v127[3], v134[0], v134[1], v134[2], v134[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3]) };
							v138 = ceq_r(v136, splat(4294967295u32 as u32));
							v139 = bic_r(v122, v138);
							v140 = any(&v139);
							if v140 {
								v143 = lda_u64(a2, v139);
								v145 = { let c0: R<4> = cat_w(v136, R([vdupq_n_u32(0); 2])); if618431f8f56b4a1(cx, fp.wrapping_add(10240), v139[0], v139[1], a0[0], a0[1], a0[2], a0[3], v143[0], v143[1], v143[2], v143[3], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], a4[2], a4[3]) };
								v146 = bsl_r(v139, v145, splat(0u32 as u32));
								v149 = v146;
								break 'b26;
							} else {
								v149 = splat(0u32 as u32);
								break 'b26;
							}
						}
						v150 = bsl_r(v122, v149, v121);
						v60 = v150;
						break 'b10;
					} else {
						v60 = v121;
						break 'b10;
					}
				} else {
					v60 = v100;
					break 'b10;
				}
			} else {
				v60 = v71;
				break 'b10;
			}
		} else {
			v60 = v43;
			break 'b10;
		}
	}
	return v60;
}

/// `merge_encruns_items`'s chunk of every lane.
pub(super) unsafe fn i0d936e54f732c7e1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	idbc6e733b04226c8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_given`, called.
pub(super) unsafe extern "C" fn i0df8508630037e62(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: u32;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: u32;
	'b3: {
		v4 = k;
		v27 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v32 = add_r(a3, splat(4u32 as u32));
		v35 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v32), 1);
		v36 = i05ad92b8f2721b41(cx, fp.wrapping_add(12288), v4[0], v4[1], v27, v35[0], v35[1]);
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
			v77 = i60b9d264e9ec330d(cx, fp.wrapping_add(12288), v64[0], v64[1], v67, v76[0], v76[1]);
			v79 = bsl_r(v64, ceq_r(v77, R([vdupq_n_u32(0); 2])), v62);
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
										v150 = i61dc86e3e28ed613(cx, fp.wrapping_add(12288), v146[0], v146[1], a0, v27, v36[0], v36[1], v94[0], v94[1], v103[0], v103[1], v117);
										v151 = add_r(v140, splat(4u32 as u32));
										v154 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v146, v151), 1);
										v157 = { let c0: R<2> = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v154.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)); i9176daa2b2179cbc(cx, fp.wrapping_add(12288), v146[0], v146[1], a0, v27, v36[0], v36[1], v94[0], v94[1], v103[0], v103[1], c0[0], c0[1]) };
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
												v183 = i61dc86e3e28ed613(cx, fp.wrapping_add(12288), v174[0], v174[1], a0, v27, v36[0], v36[1], v94[0], v94[1], v103[0], v103[1], v117);
												v184 = add_r(v140, splat(8u32 as u32));
												v187 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v174, v184), 1);
												v188 = cat_w(v187, R([vdupq_n_u32(0); 2]));
												v189 = add_r(v140, splat(12u32 as u32));
												v192 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v174, v189), 1);
												v198 = bsl_r(v174, ne64(v183, orr_r(v188, shl64(cat_w(v192, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v172);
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

/// `merge_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i0e0b3cef6921411c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	iefb5d28562b640c6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ch_next_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i0e15777938cd95f2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: i64, a3: bool, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 384);
			v20 = (fp as u64).wrapping_add(21248);
			v21 = (fp as u64).wrapping_add(66560);
			i648eb89deb4a7e5d(cx, fp.wrapping_add(34816), v1[0], v1[1], a0, v15, 0u32, a1, 1u32, a2, v20.wrapping_sub(v21));
			v24 = fla((fp as u64).wrapping_add(21248), 384);
			v25 = (l64(v24)[first(&v1) & 7] as u64);
			core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 384), [(v20 as u64); 8], &v1, 384);
			v28 = i287fc33d2de4e71c(cx, fp.wrapping_add(34816), v1[0], v1[1], v19[0], v19[1], v19[2], v19[3]);
			(v32, v33, v34, v35, v36) = (v1, v28, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v37 = any(&v32);
				if v37 {
					v40 = cne_r(v33, splat(4294967295u32 as u32));
					v41 = and_r(v32, v40);
					v42 = any(&v41);
					if v42 {
						'b11: {
							v45 = { let c0: R<2> = splat(v15 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(34816), v41[0], v41[1], a0, c0[0], c0[1], v33[0], v33[1], c1[0], c1[1]) };
							v46 = { let c0: R<2> = splat(v15 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(34816), v41[0], v41[1], a0, c0[0], c0[1], v33[0], v33[1], c1[0], c1[1]) };
							v47 = (!a3);
							if v47 {
								v50 = lt64s(a4, v45);
								v51 = eq64(a4, v45);
								v56 = bsl_r(v41, ceq_r(orr_r(v50, and_r(v51, lt64s(a5, v46))), R([vdupq_n_u32(0); 2])), splat(if v47 { u32::MAX } else { 0 }));
								v59 = v56;
								break 'b11;
							} else {
								v59 = splat(if v47 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v60 = v59;
							v61 = and_r(v41, v60);
							v62 = bic_r(v41, v61);
							v63 = any(&v62);
							if v63 {
								'b17: {
									v65 = ceq_r(v34, splat(4294967295u32 as u32));
									v66 = v65;
									v67 = bic_r(v62, v66);
									v68 = any(&v67);
									if v68 {
										v75 = lt64s(v45, v35);
										v76 = eq64(v45, v35);
										v80 = bsl_r(v67, orr_r(v75, and_r(v76, lt64s(v46, v36))), v65);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v65;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = bsl_r(v85, v33, v34);
								v87 = bsl_w(v85, v45, v35);
								v88 = bsl_w(v85, v46, v36);
								(v71, v72, v73) = (v86, v87, v88);
								break 'b16;
							} else {
								(v71, v72, v73) = (v34, v35, v36);
								break 'b16;
							}
						}
						if v42 {
							v90 = i287fc33d2de4e71c(cx, fp.wrapping_add(34816), v41[0], v41[1], v19[0], v19[1], v19[2], v19[3]);
							(v32, v33, v34, v35, v36) = (v41, v90, v71, v72, v73);
							continue 'l4;
						} else {
							v30 = v71;
							break 'b3;
						}
					} else {
						v30 = v34;
						break 'b3;
					}
				} else {
					v30 = v34;
					break 'b3;
				}
			}
		}
	}
	return v30;
}

/// `intern_scan_inner`, called.
pub(super) unsafe extern "C" fn i0e3ccdaba64ec9c4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v14: R<2>;
	let mut v58: bool;
	let mut v59: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v146: R<2>;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v163: u64;
	let mut v165: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v214: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v221: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v228: u32;
	let mut v231: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v147: R<2>;
	let mut v247: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: u64;
	let mut v258: u32;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: u64;
	let mut v281: u64;
	let mut v284: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v648: u64;
	let mut v649: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v339: u32;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v343: R<2>;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v372: u32;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v401: R<4>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v416: u64;
	let mut v417: u32;
	let mut v421: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v382: u32;
	let mut v383: R<4>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v460: u32;
	let mut v461: u32;
	let mut v464: i64;
	let mut v465: u64;
	let mut v468: i32;
	let mut v473: u32;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<4>;
	let mut v477: R<4>;
	let mut v478: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v500: bool;
	let mut v486: R<2>;
	let mut v488: u32;
	let mut v489: R<4>;
	let mut v491: u32;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v398: u32;
	let mut v553: R<4>;
	let mut v554: R<4>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v502: R<2>;
	let mut v592: R<2>;
	let mut v593: u32;
	let mut v567: R<2>;
	let mut v568: u32;
	let mut v569: R<2>;
	let mut v504: u32;
	let mut v505: u32;
	let mut v506: u32;
	let mut v508: i64;
	let mut v509: u64;
	let mut v512: i32;
	let mut v516: u32;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v529: u32;
	let mut v530: u32;
	let mut v532: i64;
	let mut v533: u64;
	let mut v536: i32;
	let mut v540: u32;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v548: u32;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v570: bool;
	let mut v604: R<4>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v614: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: u32;
	let mut v623: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v633: R<2>;
	let mut v579: R<2>;
	let mut v581: R<4>;
	let mut v582: R<2>;
	let mut v583: u32;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v641: R<2>;
	let mut v644: R<4>;
	let mut v645: R<2>;
	let mut v589: u32;
	v14 = k;
	v58 = false;
	v59 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(64000);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(47104), v14[0], v14[1], v80.wrapping_sub(v81));
	v84 = fla((fp as u64).wrapping_add(8704), 176);
	v85 = (l64(v84)[first(&v14) & 7] as u64);
	core::ptr::copy((v85 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v87 = i21caf6f2fed31640(cx, fp.wrapping_add(47104), v14[0], v14[1], a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = i7ae4700ab417ae6a(cx, fp.wrapping_add(47104), v14[0], v14[1], v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v78) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v107 = a29.wrapping_sub(v91);
			v109 = ceq_r(a30, splat(0u32 as u32));
			v110 = and_r(v14, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v113 = a27.wrapping_add(0u64);
					v118 = (((v105.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v119 = (v107 >= v118);
					if v119 {
						v133 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v130 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v131 = (v130 != 0u32);
							if v131 {
								v146 = splat(if v131 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v142 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v144 = bsl_r(v110, splat(if ((v142 != 0u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
								v146 = v144;
								break 'b13;
							}
						}
						v147 = bsl_r(v110, v146, splat(if v119 { u32::MAX } else { 0 }));
						v133 = v147;
						break 'b8;
					}
				}
				v134 = v133;
				v135 = bic_r(v110, v134);
				v137 = (words2(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 7] as u32);
				(((v113 as u64)) as *mut u32).write_unaligned(v137);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v124 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v125 = (v124 != 0u32);
		if v125 {
			return ;
		} else {
			v150 = fla((fp as u64).wrapping_add(20992), 184);
			v151 = fla((fp as u64).wrapping_add(26880), 184);
			v152 = (fp as u64).wrapping_add(26880);
			v153 = (fp as u64).wrapping_add(60416);
			i288cb12c7893724d(cx, fp.wrapping_add(47104), v14[0], v14[1], v80, v95, v98, v152.wrapping_sub(v153));
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26880), &v14, 184);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = ifb64803d849ff25c(cx, fp.wrapping_add(47104), v14[0], v14[1], v80, v158);
			v160 = (fp as u64).wrapping_add(32768);
			core::ptr::write_bytes((v160 as u64) as *mut u8, 0, 16);
			(((v160 as u64)) as *mut u64).write_unaligned(v159);
			v163 = (fp as u64).wrapping_add(32776);
			v165 = (((v159.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v163 as u64)) as *mut u32).write_unaligned(v165);
			v168 = (((v160.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v170 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v171 = ifb64803d849ff25c(cx, fp.wrapping_add(47104), v14[0], v14[1], v80, v170);
			v173 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v174 = ifb64803d849ff25c(cx, fp.wrapping_add(47104), v14[0], v14[1], v80, v173);
			v175 = fla((fp as u64).wrapping_add(21016), 184);
			v176 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 184);
			v178 = lda_u32_o(add64(v176, splat64(332u64 as u64)), v14);
			v181 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 184);
			v182 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 184);
			v183 = sub_r(v178, splat(1u32 as u32));
			v184 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 184)) as *const u64).read_unaligned();
			v185 = (fp as u64).wrapping_add(34816);
			v186 = (fp as u64).wrapping_add(49664);
			i84fd98f5330245fa(cx, fp.wrapping_add(47104), v14[0], v14[1], v184, v183[0], v183[1], v185.wrapping_sub(v186));
			v189 = fla((fp as u64).wrapping_add(34816), 24);
			v190 = if25ced9e22381f2a(cx, fp.wrapping_add(47104), v14[0], v14[1], v189[0], v189[1], v189[2], v189[3]);
			v191 = { let c0: R<4> = splat64(v160 as u64); iab63aa5106118ed5(cx, fp.wrapping_add(47104), v14[0], v14[1], c0[0], c0[1], c0[2], c0[3], v189[0], v189[1], v189[2], v189[3], v190[0], v190[1], v190[2], v190[3]) };
			v193 = ceq_r(v191, splat(4294967295u32 as u32));
			v194 = bic_r(v14, v193);
			v195 = bsl_r(v194, splat(0u32 as u32), v178);
			v196 = add_r(v195, splat(2u32 as u32));
			v198 = add_r(v196, mul_r(splat(2u32 as u32), v181));
			v199 = (fp as u64).wrapping_add(47104);
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v201 = (((v199 as u64)) as *const u64).read_unaligned();
			v202 = (fp as u64).wrapping_add(47112);
			v203 = (((v202 as u64)) as *const u32).read_unaligned();
			v207 = (((v201.wrapping_add(((v203.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v209 = (((v199 as u64)) as *const u64).read_unaligned();
			v210 = (((v202 as u64)) as *const u32).read_unaligned();
			v214 = (((v209.wrapping_add(((v210.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v216 = (((v199 as u64)) as *const u64).read_unaligned();
			v217 = (((v202 as u64)) as *const u32).read_unaligned();
			v221 = (((v216.wrapping_add(((v217.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v223 = (((v199 as u64)) as *const u64).read_unaligned();
			v224 = (((v202 as u64)) as *const u32).read_unaligned();
			v228 = (((v223.wrapping_add(((v224.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v231 = v228.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v235 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v239 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v241, v242, v243, v244, v245, v246) = (v14, 0u32, splat(if v58 { u32::MAX } else { 0 }), splat(if v58 { u32::MAX } else { 0 }), splat(v59 as u32), splat(v59 as u32));
			'l14: loop {
				'b19: {
					v247 = any(&v241);
					if v247 {
						v251 = clt_r(splat(v242 as u32), v198);
						v252 = and_r(v241, v251);
						v253 = any(&v252);
						if v253 {
							'b24: {
								v256 = i74d538b783bb1098(cx, fp.wrapping_add(47104), v252[0], v252[1], v150[0], v150[1], v150[2], v150[3], v171, v195[0], v195[1], v198[0], v198[1], v242, v239, a30[0], a30[1], a31, a27);
								v258 = (v256.wrapping_shr(32u64 as u32) as u32);
								v261 = clt_r(a30, splat(((v256 as u32)) as u32));
								v262 = and_r(v252, v261);
								v263 = bic_r(v252, v261);
								v265 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v267 = ld_u32(base_on(&v262, 0u64.wrapping_add((v239 as u64))), ix_on(v262, a30), 4);
								v268 = bsl_r(v263, splat(4294967295u32 as u32), v267);
								v269 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v243);
								v270 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v244);
								v271 = bsl_r(v252, splat(4294967295u32 as u32), v245);
								v273 = cne_r(v268, splat(4294967295u32 as u32));
								v274 = and_r(v252, v273);
								v275 = any(&v274);
								if v275 {
									v278 = fla((fp as u64).wrapping_add(39168), 32);
									v279 = fla((fp as u64).wrapping_add(40192), 32);
									v280 = (fp as u64).wrapping_add(40192);
									v281 = (fp as u64).wrapping_add(54784);
									i729df7d51188b3e2(cx, fp.wrapping_add(47104), v274[0], v274[1], v150[0], v150[1], v150[2], v150[3], v171, v174, v195[0], v195[1], v268[0], v268[1], v280.wrapping_sub(v281));
									v284 = add64(v278, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(39168).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(40192).wrapping_add(0u64), iota(0), 32), &v274, 24);
									v288 = cne_r(ld_u8(((fp as u64).wrapping_add(40192).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v290 = cne_r(ld_u8(((fp as u64).wrapping_add(40192).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v292 = ld_u32(((fp as u64).wrapping_add(40192).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v293 = bsl_r(v274, v288, v269);
									v294 = bsl_r(v274, v290, v270);
									v295 = bsl_r(v274, v292, v271);
									(v298, v299, v300) = (v293, v294, v295);
									break 'b24;
								} else {
									(v298, v299, v300) = (v269, v270, v271);
									break 'b24;
								}
							}
							'b27: {
								v301 = v298;
								v302 = and_r(v252, v301);
								v303 = bic_r(v252, v301);
								v304 = any(&v302);
								if v304 {
									v306 = fla((fp as u64).wrapping_add(39168), 32);
									v307 = if25ced9e22381f2a(cx, fp.wrapping_add(47104), v302[0], v302[1], v306[0], v306[1], v306[2], v306[3]);
									v310 = v307;
									break 'b27;
								} else {
									v310 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v311 = bsl_w(v303, splat64(0u64 as u64), v310);
								if v304 {
									v313 = fla((fp as u64).wrapping_add(39168), 32);
									v314 = { let c0: R<4> = splat64(v160 as u64); iab63aa5106118ed5(cx, fp.wrapping_add(47104), v302[0], v302[1], c0[0], c0[1], c0[2], c0[3], v313[0], v313[1], v313[2], v313[3], v311[0], v311[1], v311[2], v311[3]) };
									v317 = v314;
									break 'b30;
								} else {
									v317 = splat(v59 as u32);
									break 'b30;
								}
							}
							v318 = bsl_r(v303, splat(4294967295u32 as u32), v317);
							v319 = and_r(v298, v299);
							v320 = ceq_r(v318, splat(4294967295u32 as u32));
							v321 = and_r(v319, v320);
							v322 = mul_r(splat(2u32 as u32), a30);
							v325 = add64(splat64(a28 as u64), mul64(cat_w(v322, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v326 = v321;
							v327 = bic_r(v252, v326);
							{ let i = words2(v322); stj_u32(v252, bsl_r(v327, splat(4294967295u32 as u32), v268), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v330 = add_r(v322, splat(1u32 as u32));
							v333 = add64(splat64(a28 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v334 = lo::<2, 4>(v311);
							{ let i = words2(v330); stj_u32(v252, v334, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v338, v339, v340) = (v252, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v341 = any(&v338);
									if v341 {
										v352 = and_r(v321, clt_r(splat(v339 as u32), a30));
										v355 = and_r(v352, ceq_r(v340, splat(4294967295u32 as u32)));
										v356 = and_r(v338, v355);
										v357 = any(&v356);
										if v357 {
											'b41: {
												v360 = 2u32.wrapping_mul(v339);
												v363 = a28.wrapping_add((((v360 as u64)).wrapping_mul(4u64)));
												v364 = (((v363 as u64)) as *const u32).read_unaligned();
												v365 = (v364 != 4294967295u32);
												if v365 {
													v372 = (((a28.wrapping_add((((v360.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v374 = bsl_r(v356, ceq_r(splat(v372 as u32), v334), splat(if v365 { u32::MAX } else { 0 }));
													v377 = v374;
													break 'b41;
												} else {
													v377 = splat(if v365 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v378 = v377;
												v379 = and_r(v356, v378);
												v380 = any(&v379);
												if v380 {
													v382 = (((v363 as u64)) as *const u32).read_unaligned();
													v383 = fla((fp as u64).wrapping_add(42496), 32);
													v384 = (fp as u64).wrapping_add(42496);
													v385 = (fp as u64).wrapping_add(54784);
													{ let c0: R<2> = splat(v382 as u32); i729df7d51188b3e2(cx, fp.wrapping_add(47104), v379[0], v379[1], v150[0], v150[1], v150[2], v150[3], v171, v174, v195[0], v195[1], c0[0], c0[1], v384.wrapping_sub(v385)) };
													v388 = fla((fp as u64).wrapping_add(39168), 32);
													v389 = i2a905e29fe5f5c31(cx, fp.wrapping_add(47104), v379[0], v379[1], v383[0], v383[1], v383[2], v383[3], v388[0], v388[1], v388[2], v388[3]);
													v390 = bsl_r(v379, v389, v377);
													v393 = v390;
													break 'b47;
												} else {
													v393 = v377;
													break 'b47;
												}
											}
											v394 = v393;
											v395 = and_r(v356, v394);
											v396 = bsl_r(v395, splat(v339 as u32), v340);
											if v357 {
												v398 = v339.wrapping_add(1u32);
												(v338, v339, v340) = (v356, v398, v396);
												continue 'l31;
											} else {
												v343 = v396;
												break 'b36;
											}
										} else {
											v343 = v340;
											break 'b36;
										}
									} else {
										v343 = v340;
										break 'b36;
									}
								}
								'b42: {
									v345 = and_r(v321, ceq_r(v343, splat(4294967295u32 as u32)));
									v346 = v345;
									v347 = and_r(v252, v346);
									v348 = bic_r(v252, v346);
									v349 = any(&v347);
									if v349 {
										v401 = fla((fp as u64).wrapping_add(39168), 32);
										v402 = i1390b71a4eae2c16(cx, fp.wrapping_add(47104), v347[0], v347[1], v401[0], v401[1], v401[2], v401[3]);
										v405 = v402;
										break 'b42;
									} else {
										v405 = splat(v59 as u32);
										break 'b42;
									}
								}
								'b49: {
									v406 = bsl_r(v348, splat(0u32 as u32), v405);
									v407 = bsl_r(v348, splat(0u32 as u32), splat(1u32 as u32));
									v408 = (fp as u64).wrapping_add(42752);
									v409 = (fp as u64).wrapping_add(50176);
									i7f14204c8602f79f(cx, fp.wrapping_add(47104), v252[0], v252[1], v407[0], v407[1], a30[0], a30[1], a31, a27, v408.wrapping_sub(v409));
									v412 = (fp as u64).wrapping_add(43264);
									i7f14204c8602f79f(cx, fp.wrapping_add(47104), v252[0], v252[1], v406[0], v406[1], a30[0], a30[1], a31, a27, v412.wrapping_sub(v409));
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v416 = (((v199 as u64)) as *const u64).read_unaligned();
									v417 = (((v202 as u64)) as *const u32).read_unaligned();
									v421 = (((v416.wrapping_add(((v417.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v423 = (((v199 as u64)) as *const u64).read_unaligned();
									v424 = (((v202 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v430 = (((v199 as u64)) as *const u64).read_unaligned();
									v431 = (((v202 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v436 = fla((fp as u64).wrapping_add(42752), 8);
									v437 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v440 = and_r(v345, clt_r(add_r(splat(v421 as u32), v437), splat(v214 as u32)));
									v441 = v440;
									v442 = and_r(v252, v441);
									v443 = fla((fp as u64).wrapping_add(43264), 8);
									v444 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
									v448 = and_r(v440, cle_r(add_r(add_r(splat(v428 as u32), v444), v406), splat(v221 as u32)));
									v449 = v448;
									v450 = and_r(v252, v449);
									v451 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v455 = and_r(v448, clt_r(add_r(splat(v435 as u32), v451), splat(v231 as u32)));
									v456 = and_r(v252, v455);
									v457 = any(&v456);
									if v457 {
										core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
										v460 = (((v202 as u64)) as *const u32).read_unaligned();
										v461 = v460.wrapping_add(88u32);
										v464 = (((v461 & ((!0u32)))) as i64);
										v465 = (((v199 as u64)) as *const u64).read_unaligned();
										v468 = (((v465.wrapping_add(((v461 as u64))) as u64)) as *const i32).read_unaligned();
										v473 = ((v464.wrapping_add((((v468 as i64)).wrapping_mul((1i64 as i64)))) as u32)).wrapping_add(v428);
										v474 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
										v475 = add_r(splat(v473 as u32), v474);
										v476 = fla((fp as u64).wrapping_add(45312), 4);
										v477 = fla((fp as u64).wrapping_add(39176), 32);
										v478 = ld_u32(((fp as u64).wrapping_add(39176)) as *const u8, iota(0), 32);
										{ let p = ((fp as u64).wrapping_add(45312)) as *mut u32; let v: R<2> = v478; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v456.0[r], v.0[r], o)); } }
										(v497, v498, v499) = (v456, v246, v475);
										'l48: loop {
											'b58: {
												v500 = any(&v497);
												if v500 {
													v553 = fla((fp as u64).wrapping_add(39168), 32);
													v554 = fla((fp as u64).wrapping_add(45568), 4);
													v555 = i34d235c47eda73c5(cx, fp.wrapping_add(47104), v497[0], v497[1], v553[0], v553[1], v553[2], v553[3], v476[0], v476[1], v476[2], v476[3], v554[0], v554[1], v554[2], v554[3]);
													v556 = bsl_r(v497, v555, v498);
													v557 = cne_r(v555, splat(0u32 as u32));
													v560 = and_r(v557, cne_r(v556, splat(4294967295u32 as u32)));
													v561 = and_r(v497, v560);
													v562 = any(&v561);
													if v562 {
														(v567, v568, v569) = (v561, 0u32, v499);
														'l60: loop {
															v570 = any(&v567);
															if v570 {
																v573 = clt_r(splat(v568 as u32), v556);
																v574 = and_r(v567, v573);
																v575 = any(&v574);
																if v575 {
																	v579 = bsl_r(v574, add_r(v569, splat(1u32 as u32)), v569);
																	v581 = add64(splat64(v168 as u64), cat_w(v569, R([vdupq_n_u32(0); 2])));
																	v582 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(45568)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v583 = 8u32.wrapping_mul(v568);
																	{ let i = words2(v569); stj_u8(v574, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v582.0[r], vdupq_n_s32(-(((v583 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0xff)), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v575 {
																		v589 = v568.wrapping_add(1u32);
																		(v567, v568, v569) = (v574, v589, v579);
																		continue 'l60;
																	} else {
																		(v497, v498, v499) = (v561, v556, v579);
																		continue 'l48;
																	}
																} else {
																	(v497, v498, v499) = (v561, v556, v569);
																	continue 'l48;
																}
															} else {
																(v497, v498, v499) = (v561, v556, v569);
																continue 'l48;
															}
														}
													} else {
														v502 = v556;
														break 'b58;
													}
												} else {
													v502 = v498;
													break 'b58;
												}
											}
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v504 = (((v202 as u64)) as *const u32).read_unaligned();
											v505 = v504.wrapping_add(64u32);
											v506 = (!7u32);
											v508 = (((v505 & v506)) as i64);
											v509 = (((v199 as u64)) as *const u64).read_unaligned();
											v512 = (((v509.wrapping_add(((v505 as u64))) as u64)) as *const i32).read_unaligned();
											v516 = (v508.wrapping_add((((v512 as i64)).wrapping_mul((8i64 as i64)))) as u32);
											v517 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v520 = add_r(splat(v516 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v517)));
											v522 = add64(splat64(v168 as u64), cat_w(v520, R([vdupq_n_u32(0); 2])));
											v523 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
											{ let i = words2(v520); stj_u64(v456, cat_w(add_r(add_r(splat(v428 as u32), v523), v406), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v529 = (((v202 as u64)) as *const u32).read_unaligned();
											v530 = v529.wrapping_add(72u32);
											v532 = (((v530 & v506)) as i64);
											v533 = (((v199 as u64)) as *const u64).read_unaligned();
											v536 = (((v533.wrapping_add(((v530 as u64))) as u64)) as *const i32).read_unaligned();
											v540 = (v532.wrapping_add((((v536 as i64)).wrapping_mul((8i64 as i64)))) as u32);
											v541 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v544 = add_r(splat(v540 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v541)));
											{ let i = words2(v544); stj_u64(v456, v311, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v548 = v207.wrapping_add(v421);
											v549 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v551 = bsl_r(v456, add_r(splat(v548 as u32), v549), splat(4294967295u32 as u32));
											(v482, v483) = (v551, v502);
											break 'b49;
										}
									} else {
										(v482, v483) = (splat(4294967295u32 as u32), v246);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words2(a30); stj_u32(v252, v482, |j| ((0u64.wrapping_add((v235 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v486 = bic_r(v252, v455);
									v488 = { let c0: R<2> = bsl_r(v486, splat(0u32 as u32), splat(1u32 as u32)); ie37235c5b47f07a6(cx, fp.wrapping_add(47104), v252[0], v252[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
									v489 = fla((fp as u64).wrapping_add(45312), 4);
									v491 = { let c0: R<2> = bsl_r(v486, splat(0u32 as u32), v406); ie37235c5b47f07a6(cx, fp.wrapping_add(47104), v252[0], v252[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
									{ let p = ((fp as u64).wrapping_add(45312)) as *mut u32; let v: R<2> = splat(v491 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v252.0[r], v.0[r], o)); } }
									v494 = and_r(v252, v109);
									v495 = any(&v494);
									if v495 {
										v592 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(45312)) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v593 = (((fp as u64).wrapping_add(45312).wrapping_add(first(&v494) as u64 * 4)) as *const u32).read_unaligned();
										i0ef2725ff56449ab(cx, fp.wrapping_add(47104), v494[0], v494[1], v160, v207, v421, v488, v435, v428, v593);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v600 = and_r(v298, cne_r(v300, splat(4294967295u32 as u32)));
									v601 = and_r(v252, v600);
									v602 = any(&v601);
									if v602 {
										'b70: {
											v604 = fla((fp as u64).wrapping_add(45568), 4);
											{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<2> = v318; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v601.0[r], v.0[r], o)); } }
											v608 = and_r(ceq_r(v299, R([vdupq_n_u32(0); 2])), v320);
											v609 = and_r(v601, v608);
											v610 = bic_r(v601, v608);
											v611 = any(&v609);
											if v611 {
												v617 = fla((fp as u64).wrapping_add(39168), 32);
												v618 = { let c0: R<4> = splat64(v160 as u64); iab63aa5106118ed5(cx, fp.wrapping_add(47104), v609[0], v609[1], c0[0], c0[1], c0[2], c0[3], v617[0], v617[1], v617[2], v617[3], v311[0], v311[1], v311[2], v311[3]) };
												v619 = cne_r(v618, splat(4294967295u32 as u32));
												v620 = v619;
												v621 = and_r(v609, v620);
												v622 = v207.wrapping_add(v421);
												v623 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
												v627 = and_r(v619, clt_r(v618, add_r(splat(v622 as u32), v623)));
												v628 = bic_r(v609, v627);
												{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<2> = bsl_r(v628, splat(0u32 as u32), v618); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v609.0[r], v.0[r], o)); } }
												v633 = v618;
												break 'b70;
											} else {
												v633 = v483;
												break 'b70;
											}
										}
										v634 = and_r(v610, v346);
										v635 = bic_r(v610, v346);
										{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<2> = v482; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v634.0[r], v.0[r], o)); } }
										v637 = and_r(v635, v326);
										v641 = ld_u32(base_on(&v637, 0u64.wrapping_add((v235 as u64))), ix_on(v637, v343), 4);
										{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<2> = v641; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v637.0[r], v.0[r], o)); } }
										v644 = add64(splat64(v171 as u64), cat_w(v300, R([vdupq_n_u32(0); 2])));
										v645 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(45568)) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v300); stj_u32(v601, v645, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v614 = v633;
										break 'b67;
									} else {
										v614 = v483;
										break 'b67;
									}
								}
								(v241, v242, v243, v244, v245, v246) = (v252, v258, v298, v299, v300, v614);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v111 {
					v648 = v106.wrapping_add(380u64);
					v649 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v110) as u64 * 184)) as *const u32).read_unaligned();
					(((v648 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v649)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `wv_end`, called.
pub(super) unsafe extern "C" fn i0e41154ee14df17a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v20: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v46: bool;
	let mut v44: bool;
	let mut v53: u32;
	let mut v50: u32;
	let mut v56: bool;
	let mut v58: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v112: R<2>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v108: u32;
	let mut v109: u32;
	let mut v86: u32;
	let mut v116: bool;
	let mut v124: u64;
	let mut v125: u32;
	let mut v90: u32;
	let mut v129: u32;
	let mut v134: u32;
	let mut v148: u32;
	let mut v153: u32;
	let mut v154: bool;
	let mut v161: bool;
	let mut v159: bool;
	let mut v214: u32;
	let mut v167: bool;
	let mut v165: bool;
	let mut v173: bool;
	let mut v171: bool;
	let mut v179: bool;
	let mut v177: bool;
	let mut v188: u32;
	let mut v202: u32;
	let mut v200: u32;
	let mut v205: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v29 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v37 = ib7895ca422e7f5ad(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, v36, a4);
		v39 = a0.wrapping_add(((v37 as u64)));
		v40 = (((v39 as u64)) as *const u32).read_unaligned();
		v41 = (v40 == 6u32);
		if v41 {
			v46 = v41;
			break 'b3;
		} else {
			v44 = (v40 == 8u32);
			v46 = v44;
			break 'b3;
		}
	}
	'b6: {
		if ((!v46)) {
			v53 = 4294967295u32;
			break 'b6;
		} else {
			v50 = (((v39 as u64)) as *const u32).read_unaligned();
			if ((v50 == 8u32)) {
				v53 = 4294967294u32;
				break 'b6;
			} else {
				'b13: {
					v56 = i3687063f21585c01(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, v37);
					if v56 {
						v58 = ie7243c39e06cbb82(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, v36);
						if ((v58 != 0u32)) {
							v65 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = i493c5b8bad199850(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, v65.wrapping_sub(1u32).wrapping_add(0u32));
							if ((v68 == 4294967295u32)) {
								v53 = 4294967293u32;
								break 'b6;
							} else {
								v81 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v68).wrapping_add(4u32))) as u64)));
								v82 = (((v81 as u64)) as *const u32).read_unaligned();
								if ((v82 == 4294967295u32)) {
									v53 = 4294967293u32;
									break 'b6;
								} else {
									v86 = (((v81 as u64)) as *const u32).read_unaligned();
									if ((v86.checked_div(8u32).unwrap_or(0) == a5)) {
										v90 = v86.checked_rem(8u32).unwrap_or(0);
										v53 = v90;
										break 'b6;
									} else {
										v53 = 4294967295u32;
										break 'b6;
									}
								}
							}
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b20: {
					v72 = ie7243c39e06cbb82(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, v36);
					if ((v72 == 0u32)) {
						v94 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v99 = (((a0.wrapping_add(((v94.wrapping_add(4u32.wrapping_mul(v36)) as u64))) as u64)) as *const u32).read_unaligned();
						v103 = (((a0.wrapping_add(((v99.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v112, v113, v114, v115) = (v2, v103, v20, 4294967295u32);
						break 'b20;
					} else {
						v108 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v109 = i493c5b8bad199850(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, v108);
						if ((v109 == 4294967295u32)) {
							(v112, v113, v114, v115) = (v10, v20, 4294967293u32, v109);
							break 'b20;
						} else {
							v124 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v109).wrapping_add(4u32))) as u64)));
							v125 = (((v124 as u64)) as *const u32).read_unaligned();
							if ((v125 == 4294967295u32)) {
								(v112, v113, v114, v115) = (v10, v20, 4294967293u32, v109);
								break 'b20;
							} else {
								v129 = (((v124 as u64)) as *const u32).read_unaligned();
								(v112, v113, v114, v115) = (v2, v129, v20, v109);
								break 'b20;
							}
						}
					}
				}
				v116 = any(&v112);
				if v116 {
					'b31: {
						if ((v113 == 4294967295u32)) {
							break 'b31;
						} else {
							if ((v113.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b31;
							} else {
								if v116 {
									'b40: {
										if ((v115 != 4294967295u32)) {
											v148 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v148 & 16777216u32)) != 0u32)) {
												'b45: {
													v153 = ie7243c39e06cbb82(cx, fp.wrapping_add(5120), v112[0], v112[1], a0, v36);
													v154 = (v153 == 0u32);
													if v154 {
														v161 = v154;
														break 'b45;
													} else {
														v159 = if any(&v112) { ((v153 == 5u32)) } else { v154 };
														v161 = v159;
														break 'b45;
													}
												}
												'b48: {
													if v161 {
														v167 = v161;
														break 'b48;
													} else {
														v165 = if any(&v112) { ((v153 == 6u32)) } else { v161 };
														v167 = v165;
														break 'b48;
													}
												}
												'b51: {
													if v167 {
														v173 = v167;
														break 'b51;
													} else {
														v171 = if any(&v112) { ((v153 == 10u32)) } else { v167 };
														v173 = v171;
														break 'b51;
													}
												}
												'b54: {
													if v173 {
														v179 = v173;
														break 'b54;
													} else {
														v177 = if any(&v112) { ((v153 == 11u32)) } else { v173 };
														v179 = v177;
														break 'b54;
													}
												}
												if ((!v179)) {
													'b59: {
														v188 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v115).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v188 == 4294967295u32)) {
															v202 = 4294967295u32;
															break 'b59;
														} else {
															v200 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v188).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v202 = v200;
															break 'b59;
														}
													}
													'b62: {
														if ((v202 == 4294967295u32)) {
															break 'b62;
														} else {
															if ((v202.checked_div(8u32).unwrap_or(0) != a5)) {
																break 'b62;
															} else {
																break 'b40;
															}
														}
													}
													v205 = if any(&v112) { 4294967292u32 } else { v114 };
													v53 = v205;
													break 'b6;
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
									if v116 {
										v214 = if any(&v112) { v113.checked_rem(8u32).unwrap_or(0) } else { v114 };
										v53 = v214;
										break 'b6;
									} else {
										v53 = v114;
										break 'b6;
									}
								} else {
									v53 = v114;
									break 'b6;
								}
							}
						}
					}
					v134 = if any(&v112) { 4294967295u32 } else { v114 };
					v53 = v134;
					break 'b6;
				} else {
					v53 = v114;
					break 'b6;
				}
			}
		}
	}
	return v53;
}

/// `wave_join_scan`'s chunk of every lane.
pub(super) unsafe fn i0e50774f46a909ab(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i5c2fcb3f80c4026d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_tape_end`, called.
pub(super) unsafe extern "C" fn i0e553a89d39284fd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ia81da459059f0adf(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i827337bdaedebf39(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_rowsout_items`'s chunk of every lane.
pub(super) unsafe fn i0e5a45a4f23372f4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib1b849a993b2fb61(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `state_live`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i0e7466be105546bd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v5 = i7e59da1584ab7949(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			v9 = (fp as u64).wrapping_add(18432);
			i10cec5a8fecb85f6(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, v5, v8.wrapping_sub(v9));
			v12 = fla((fp as u64).wrapping_add(6400), 80);
			v13 = (l64(v12)[first(&v0) & 7] as u64);
			core::ptr::copy((v13 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v15 = idf6c337de784f07c(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1, v5, v8, a2);
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `clif_f17_cell`, called.
pub(super) unsafe extern "C" fn i0e819a34cf4958a1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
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
	'b6: {
		v29 = ia8e0026196548ce1(cx, fp.wrapping_add(5120), v0[0], v0[1], a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v25)).wrapping_add(a4), 1u32);
		v30 = (v29 as u32);
		if ((v30 != 255u32)) {
			v35 = splat(v30 as u32);
			break 'b6;
		} else {
			(v37, v38, v39) = (v0, v0, splat(v15 as u32));
			'l7: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = i340dd3e6559016d7(cx, fp.wrapping_add(3072), v46[0], v46[1], a0, a1, a2, a6, a7);
					v48 = bsl_r(v46, splat(v47 as u32), v39);
					v49 = bic_r(v37, v46);
					(v37, v38, v39) = (v49, v46, v48);
					continue 'l7;
				} else {
					v35 = v39;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `ch_record_of`, called.
pub(super) unsafe extern "C" fn i0eec086c9feba51b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v20: R<2>;
	let mut v46: u32;
	v0 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v12, v13, v14, v15) = (v0, 0u32, splat(v9 as u32), v6);
	'l1: loop {
		'b6: {
			v16 = any(&v12);
			if v16 {
				v24 = clt_r(splat(v13 as u32), a2);
				v25 = and_r(v12, v24);
				v26 = any(&v25);
				if v26 {
					v29 = 184u32.wrapping_mul(v13);
					v30 = add_r(a1, splat(v29 as u32));
					v31 = add_r(v30, splat(0u32 as u32));
					v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v31), 1);
					v38 = eq64(sx64(v34), a3);
					v39 = and_r(v25, v38);
					v40 = bsl_r(v39, v30, v14);
					v41 = orr_r(v15, v39);
					v42 = bic_r(v25, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v13.wrapping_add(1u32);
						(v12, v13, v14, v15) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v18, v19) = (v41, v40);
						break 'b6;
					}
				} else {
					(v18, v19) = (v15, v14);
					break 'b6;
				}
			} else {
				(v18, v19) = (v15, v14);
				break 'b6;
			}
		}
		v20 = bic_r(v0, v18);
		return bsl_r(v20, splat(4294967295u32 as u32), v19);
	}
}

/// `intern_place`, called.
pub(super) unsafe extern "C" fn i0ef2725ff56449ab(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i64;
	let mut v35: i32;
	let mut v39: u32;
	let mut v44: u64;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u64;
	let mut v54: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v68: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i64);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v39 = (v32.wrapping_add((((v35 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					v44 = (((v18.wrapping_add(((v39.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					ieef9513ed49e73e1(cx, fp.wrapping_add(3072), v2[0], v2[1], a0, v28, v44);
					v46 = any(&v2);
					if v46 {
						v68 = v27.wrapping_add(1u32);
						if v46 {
							if ((v68 < v24)) {
								v27 = v68;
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
		v48 = a4.wrapping_add(a3);
		v51 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v51 as u64)) as *mut u64).write_unaligned(((v48 as u64)));
		v54 = a5.wrapping_add(a6);
		v57 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v57 as u64)) as *mut u64).write_unaligned(((v54 as u64)));
		v62 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v62 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `po_choose_forms`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i0f7265cc2be84e35(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v5: R<2>;
	let mut v33: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v51: u32;
	let mut v62: u32;
	let mut v56: bool;
	let mut v191: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v83: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v98: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v106: u32;
	let mut v107: bool;
	let mut v112: bool;
	let mut v110: bool;
	let mut v117: bool;
	let mut v115: bool;
	let mut v122: u32;
	let mut v126: u32;
	let mut v127: bool;
	let mut v132: bool;
	let mut v130: bool;
	let mut v137: bool;
	let mut v135: bool;
	let mut v144: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v153: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v180: u64;
	let mut v183: u64;
	let mut v188: u32;
	v5 = k;
	v33 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v33)) {
		v36 = 0u32;
		'l3: loop {
			'b6: {
				v38 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
				v43 = (((a0.wrapping_add(((v38.wrapping_add(4u32.wrapping_mul(v36)) as u64))) as u64)) as *const u32).read_unaligned();
				v47 = (((a0.wrapping_add(((v43.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v51 = (((a0.wrapping_add(((v43.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v51 != 4u32)) {
					break 'b6;
				} else {
					v62 = (((a0.wrapping_add(((v43.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v62 != 4294967295u32)) {
						break 'b6;
					} else {
						if ((((v47 & 2147483648u32)) == 0u32)) {
							break 'b6;
						} else {
							v73 = (((a0.wrapping_add(((v43.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
							v75 = ((v47 & 255u32)).checked_div(4u32).unwrap_or(0);
							v77 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
							v83 = (((a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(v73)).wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
							v86 = v77.wrapping_add(184u32.wrapping_mul(v83.wrapping_add(v75)));
							v90 = (((a0.wrapping_add(((v86.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v90 & 7u32)) == 0u32)) {
								break 'b6;
							} else {
								'b21: {
									v98 = (((a0.wrapping_add(((v86.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
									v100 = v36.wrapping_add(v98).wrapping_sub(2u32);
									v102 = 336u32.wrapping_add(4488u32.wrapping_mul(v36));
									v106 = (((a1.wrapping_add(((v102.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
									v107 = (v106 == 1u32);
									if v107 {
										v112 = v107;
										break 'b21;
									} else {
										v110 = (v106 == 2u32);
										v112 = v110;
										break 'b21;
									}
								}
								'b24: {
									if v112 {
										v117 = v112;
										break 'b24;
									} else {
										v115 = (v106 == 5u32);
										v117 = v115;
										break 'b24;
									}
								}
								if ((!v117)) {
									break 'b6;
								} else {
									'b29: {
										v122 = 336u32.wrapping_add(4488u32.wrapping_mul(v100));
										v126 = (((a1.wrapping_add(((v122.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
										v127 = (v126 == 1u32);
										if v127 {
											v132 = v127;
											break 'b29;
										} else {
											v130 = (v126 == 2u32);
											v132 = v130;
											break 'b29;
										}
									}
									'b32: {
										if v132 {
											v137 = v132;
											break 'b32;
										} else {
											v135 = (v126 == 5u32);
											v137 = v135;
											break 'b32;
										}
									}
									if ((!v137)) {
										break 'b6;
									} else {
										'b37: {
											v144 = (((a1.wrapping_add(((v102.wrapping_add(0u32) as u64))) as u64)) as *const u64).read_unaligned();
											v148 = (((a1.wrapping_add(((v102.wrapping_add(152u32) as u64))) as u64)) as *const u32).read_unaligned();
											v149 = (v148 as u64);
											v153 = (((a1.wrapping_add(((v122.wrapping_add(1704u32) as u64))) as u64)) as *const u64).read_unaligned();
											if ((v153 == 0u64)) {
												v158 = 1u64;
												break 'b37;
											} else {
												v158 = v153;
												break 'b37;
											}
										}
										'b40: {
											v159 = (v158.leading_zeros() as u64);
											v162 = (64u32.wrapping_sub(((v159 as u32))) as u64);
											v166 = (((a1.wrapping_add(((v122.wrapping_add(0u32) as u64))) as u64)) as *const u64).read_unaligned();
											v167 = i16646ffee51eed46(cx, fp.wrapping_add(5120), v5[0], v5[1], v158, v162);
											v168 = v166.wrapping_add(v167);
											if ((v168 < v166)) {
												v173 = 18446744073709551615u64;
												break 'b40;
											} else {
												v173 = v168;
												break 'b40;
											}
										}
										'b43: {
											v174 = i16646ffee51eed46(cx, fp.wrapping_add(5120), v5[0], v5[1], v149, v162);
											v175 = v173.wrapping_add(v174);
											if ((v175 < v173)) {
												v180 = 18446744073709551615u64;
												break 'b43;
											} else {
												v180 = v175;
												break 'b43;
											}
										}
										'b46: {
											v183 = a0.wrapping_add(((v86.wrapping_add(48u32) as u64)));
											if ((v180 < v144)) {
												v188 = 1u32;
												break 'b46;
											} else {
												v188 = 0u32;
												break 'b46;
											}
										}
										(((v183 as u64)) as *mut u32).write_unaligned(v188);
										break 'b6;
									}
								}
							}
						}
					}
				}
			}
			v56 = any(&v5);
			if v56 {
				v191 = v36.wrapping_add(1u32);
				if v56 {
					if ((v191 < v33)) {
						v36 = v191;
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

/// `clif_rows_at`, called.
pub(super) unsafe extern "C" fn i0f9bb4759789fb19(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = { let c0: R<2> = add_r(v22, splat(a3.wrapping_mul(776u32) as u32)); i5932b3610e6af81a(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, c0[0], c0[1], v12[0], v12[1], a2[0], a2[1]) };
	return v25;
}

/// `merge_sketch_items_n`, called.
pub(super) unsafe extern "C" fn i0fb97b450f34e99e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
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
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v40: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(46080);
		i5e64a34832f4e649(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i155a4e818b410361(cx, fp.wrapping_add(26112), v3[0], v3[1], v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v40 = 0u32;
			break 'b3;
		} else {
			v33 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v33 as u64) as *mut u8, 216);
			v35 = (fp as u64).wrapping_add(26296);
			v36 = (((v35 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `probe_none`, called.
pub(super) unsafe extern "C" fn i0ffc06e7adfb7bb8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	v2 = k;
	v33 = fla((fp as u64).wrapping_add(5888), 384);
	cpy(at((fp as u64).wrapping_add(5888), iota(0), 384), l64(a0), &v2, 176);
	v35 = fla((fp as u64).wrapping_add(18432), 384);
	v36 = add64(splat64(a2 as u64), v35);
	v37 = add64(v36, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 384), at((fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 384), &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(65u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(368u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(376u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	return ;
}

/// `merge_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i106d40363593a08c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i435ac9da832701ff(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `delta_group_scan`, called.
pub(super) unsafe extern "C" fn i10a177d4254f7fb8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v30: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: bool;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = (fp as u64).wrapping_add(2560);
					v25 = (fp as u64).wrapping_add(6656);
					i7f14204c8602f79f(cx, fp.wrapping_add(3584), v0[0], v0[1], v23[0], v23[1], a3[0], a3[1], a4, a5, v24.wrapping_sub(v25));
					v28 = any(&v16);
					if v28 {
						v34 = fla((fp as u64).wrapping_add(2560), 8);
						v35 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words2(v19); stj_u32(v16, add_r(v12, v35), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v40 = fla((fp as u64).wrapping_add(2564), 8);
				v41 = ld_u32(((fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v42 = add_r(v12, v41);
				v43 = any(&v0);
				if v43 {
					v45 = v11.wrapping_add(a4);
					if v43 {
						if ((v45 < a2)) {
							(v11, v12) = (v45, v42);
							continue 'l3;
						} else {
							v30 = v42;
							break 'b4;
						}
					} else {
						v30 = v42;
						break 'b4;
					}
				} else {
					v30 = v42;
					break 'b4;
				}
			}
		} else {
			v30 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v30;
}

/// `k0_pass_header_items`'s chunk of every lane.
pub(super) unsafe fn i10b827e5aa1aa821(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i0764c56cfb699cb1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `layer_of`, called.
pub(super) unsafe extern "C" fn i10cec5a8fecb85f6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v16: R<2>;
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
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: R<4>;
	let mut v154: R<4>;
	v16 = k;
	v38 = ifb64803d849ff25c(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, a1);
	v39 = i8de33ad058794304(cx, fp.wrapping_add(11264), v16[0], v16[1], a0);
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
			v78 = ia35c8a9f7b045f6d(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, v77);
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
			v137 = i00cb61208b9ae335(cx, fp.wrapping_add(11264), v16[0], v16[1], v38);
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

