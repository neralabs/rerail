//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_passes_again`'s chunk of every lane.
pub(super) unsafe fn i81e1d78e4ac534a6(cx: Cx) {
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
	ia353f357c90c9047(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_xown`, called.
pub(super) unsafe extern "C" fn i81f580a5d18bbef1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v14 = add64(a0, splat64(184u64 as u64));
		v15 = lda_u64(v14, v0);
		v16 = add64(a0, splat64(176u64 as u64));
		v17 = lda_u64(v16, v0);
		v21 = lda_u32_o(add64(v17, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v22 = id283bf94ed8b0df3(cx, fp.wrapping_add(10240), v0[0], v0[1], v15[0], v15[1], v15[2], v15[3], v21[0], v21[1]);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v28 = lda_u64(v16, v25);
			v32 = lda_u32_o(add64(v28, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
			v36 = bsl_r(v25, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32)), v23);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v23;
			break 'b3;
		}
	}
	'b6: {
		v40 = v39;
		v41 = bic_r(v0, v40);
		v42 = lda_u64(v16, v41);
		v46 = lda_u32_o(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v41);
		v49 = orr_r(v39, cne_r(and_r(v46, splat(536870912u32 as u32)), splat(0u32 as u32)));
		v50 = v49;
		v51 = bic_r(v0, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u64(v14, v51);
			v56 = { let c0: R<4> = add64(a0, splat64(208u64 as u64)); iffb9066a4485eb9e(cx, fp.wrapping_add(10240), v51[0], v51[1], v54[0], v54[1], v54[2], v54[3], c0[0], c0[1], c0[2], c0[3], v22[0], v22[1]) };
			v58 = bsl_r(v51, cne_r(v56, splat(4294967295u32 as u32)), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	return v61;
}

/// `wv_cell`, called.
pub(super) unsafe extern "C" fn i821184c79c3ff1e4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v2: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: i64;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: i64;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: u64;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<4>;
	let mut v282: u64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v269: u64;
	let mut v271: R<2>;
	let mut v276: R<2>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ldg_u32_o(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 2])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = i6da572ae8aebd7b2(cx, fp.wrapping_add(3584), v61[0], v61[1], a1, a4[0], a4[1]);
						v68 = add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 2])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(40u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = { let c0: R<4> = splat64(v92 as u64); i5f18653548885b9c(cx, fp.wrapping_add(2560), v86[0], v86[1], v91, c0[0], c0[1], c0[2], c0[3], v93, a4[0], a4[1]) };
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 2])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(40u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = { let c0: R<4> = splat64(v114 as u64); i8b856956bd3f670a(cx, fp.wrapping_add(2560), v108[0], v108[1], v113, c0[0], c0[1], c0[2], c0[3], v115, a4[0], a4[1]) };
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 2])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = a1.wrapping_add(8u64);
									v137 = (((v136 as u64)) as *const u64).read_unaligned();
									v138 = a1.wrapping_add(40u64);
									v139 = (((v136 as u64)) as *const u64).read_unaligned();
									v140 = { let c0: R<4> = splat64(v138 as u64); i74fe1885b85c679b(cx, fp.wrapping_add(4096), v132[0], v132[1], v137, c0[0], c0[1], c0[2], c0[3], v139, a4[0], a4[1]) };
									v142 = ceq_r(v140, splat(4294967295u32 as u32));
									v143 = bic_r(v132, v142);
									v144 = bsl_r(v143, v140, splat(4294967295u32 as u32));
									v146 = ceq_r(v144, splat(4294967295u32 as u32));
									v147 = bic_r(v132, v146);
									v148 = ((-1i64 as i32) as i64);
									v151 = bsl_w(v132, bsl_w(v147, cat_w(v144, R([vdupq_n_u32(0); 2])), splat64(v148 as u64)), v123);
									v152 = orr_r(v122, v132);
									(v155, v156) = (v152, v151);
									break 'b23;
								} else {
									(v155, v156) = (v122, v123);
									break 'b23;
								}
							}
							v157 = bic_r(v124, v155);
							v158 = any(&v157);
							if v158 {
								'b28: {
									v161 = and_r(v127, v58);
									v162 = and_r(v157, v161);
									v163 = any(&v162);
									if v163 {
										v166 = i6da572ae8aebd7b2(cx, fp.wrapping_add(3584), v162[0], v162[1], a1, a4[0], a4[1]);
										v172 = add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v166, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }))));
										v175 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v162, v172), 1);
										v177 = bsl_w(v162, cat_w(v175, R([vdupq_n_u32(0); 2])), v156);
										v178 = orr_r(v155, v162);
										(v181, v182) = (v178, v177);
										break 'b28;
									} else {
										(v181, v182) = (v155, v156);
										break 'b28;
									}
								}
								v183 = bic_r(v157, v181);
								v184 = any(&v183);
								if v184 {
									'b35: {
										v187 = and_r(v128, v83);
										v188 = and_r(v183, v187);
										v189 = any(&v188);
										if v189 {
											'b36: {
												v192 = a1.wrapping_add(8u64);
												v193 = (((v192 as u64)) as *const u64).read_unaligned();
												v194 = a1.wrapping_add(40u64);
												v195 = (((v192 as u64)) as *const u64).read_unaligned();
												v196 = { let c0: R<4> = splat64(v194 as u64); i74fe1885b85c679b(cx, fp.wrapping_add(4096), v188[0], v188[1], v193, c0[0], c0[1], c0[2], c0[3], v195, a4[0], a4[1]) };
												v198 = ceq_r(v196, splat(4294967295u32 as u32));
												v199 = bic_r(v188, v198);
												v200 = bsl_r(v199, v196, splat(4294967295u32 as u32));
												v202 = ceq_r(v200, splat(4294967295u32 as u32));
												v203 = bic_r(v188, v202);
												v204 = ((-1i64 as i32) as i64);
												v205 = any(&v203);
												if v205 {
													v213 = i0d24f5aee671fdd7(cx, fp.wrapping_add(2560), v203[0], v203[1], a1, v200[0], v200[1], a4[0], a4[1]);
													v214 = bsl_w(v203, v213, splat64(v204 as u64));
													v217 = v214;
													break 'b36;
												} else {
													v217 = splat64(v204 as u64);
													break 'b36;
												}
											}
											v218 = bsl_w(v188, v217, v182);
											v219 = orr_r(v181, v188);
											(v208, v209) = (v219, v218);
											break 'b35;
										} else {
											(v208, v209) = (v181, v182);
											break 'b35;
										}
									}
									v210 = bic_r(v183, v208);
									v211 = any(&v210);
									if v211 {
										'b41: {
											v223 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v224 = and_r(v210, v223);
											v225 = any(&v224);
											if v225 {
												v228 = (((v39 as u64)) as *const u64).read_unaligned();
												v230 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v233 = ldg_u32_o((0u64.wrapping_add((v228 as u64))) as *const u8, ix_on(v224, v230), 1);
												v235 = bsl_w(v224, cat_w(v233, R([vdupq_n_u32(0); 2])), v209);
												v236 = orr_r(v208, v224);
												(v239, v240) = (v236, v235);
												break 'b41;
											} else {
												(v239, v240) = (v208, v209);
												break 'b41;
											}
										}
										v241 = bic_r(v210, v239);
										v242 = any(&v241);
										if v242 {
											'b48: {
												v246 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v247 = and_r(v241, v246);
												v248 = any(&v247);
												if v248 {
													v251 = fla((fp as u64).wrapping_add(1536), 4);
													v282 = (fp as u64).wrapping_add(1536);
													{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v247, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v247, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
													v253 = { let c0: R<4> = splat64(a1 as u64); id8ccdd296fbe7c58(cx, fp.wrapping_add(2560), v247[0], v247[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v282) };
													v254 = v253;
													v255 = and_r(v247, v254);
													v256 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v257 = bsl_w(v255, v256, v240);
													v258 = orr_r(v239, v255);
													v259 = bic_r(v247, v258);
													v260 = any(&v259);
													if v260 {
														v269 = (((v39 as u64)) as *const u64).read_unaligned();
														v271 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v276 = ldg_u32_o((0u64.wrapping_add(4u64).wrapping_add((v269 as u64))) as *const u8, ix_on(v259, v271), 1);
														v278 = bsl_w(v259, cat_w(v276, R([vdupq_n_u32(0); 2])), v257);
														v279 = orr_r(v258, v259);
														(v263, v264) = (v279, v278);
														break 'b48;
													} else {
														(v263, v264) = (v258, v257);
														break 'b48;
													}
												} else {
													(v263, v264) = (v239, v240);
													break 'b48;
												}
											}
											v265 = bic_r(v241, v263);
											v267 = bsl_w(v265, cat_w(a4, R([vdupq_n_u32(0); 2])), v264);
											v55 = v267;
											break 'b5;
										} else {
											v55 = v240;
											break 'b5;
										}
									} else {
										v55 = v209;
										break 'b5;
									}
								} else {
									v55 = v182;
									break 'b5;
								}
							} else {
								v55 = v156;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `pcol_whole`, called.
pub(super) unsafe extern "C" fn i8271b9a2a754403f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i7780d2e64be53af2(cx, fp.wrapping_add(1536), v3[0], v3[1], a0.wrapping_add(8u64), a1[0], a1[1]);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i7780d2e64be53af2(cx, fp.wrapping_add(1536), v3[0], v3[1], a0.wrapping_add(72u64), a1[0], a1[1]);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `i128_max`, called.
pub(super) unsafe extern "C" fn i8279db59100aa1d9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v0: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v41 = fla((fp as u64).wrapping_add(0), 4);
	v42 = (fp as u64).wrapping_add(0);
	v43 = a1.wrapping_sub(v42);
	v44 = add64(v41, splat64(v43 as u64));
	v5 = add64(a0, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(v44, splat64(256u64 as u64));
	v8 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a0, v16);
	v18 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v29 = lda_u64(v5, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((fp as u64).wrapping_add(4096), 16);
	stj_u64(v0, v27, |j| (((fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v30, |j| (((fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(1024), 4);
	v38 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(4096), &v0, 16);
	return ;
}

/// `consolidate_xpasses`'s chunk of every lane.
pub(super) unsafe fn i8281e293af2211c4(cx: Cx) {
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
	ic7e4ca99f2b5618d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `phase_ixoffs`, called.
pub(super) unsafe extern "C" fn i82b0ae3325bfb814(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words2(a4); let w1 = words2(v19); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words2(a4); let w1 = words2(v22); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v24 = id982fe8725f92703(cx, fp.wrapping_add(22016), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v20[0], v20[1]);
	v25 = id982fe8725f92703(cx, fp.wrapping_add(38400), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v20[0], v20[1]);
	v29 = lda_u32_o(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 2]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 2]))), v64);
						v87 = lo::<2, 4>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v51 = lda_u32_o(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v33);
			v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32_o(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 2]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_mode`, called.
pub(super) unsafe extern "C" fn i82c6cd5b20ccf1fa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v6: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	'b3: {
		v6 = k;
		v29 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32_o(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = lda_u32_o(add64(a0, cat_w(v34, R([vdupq_n_u32(0); 2]))), v6);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ic0e61c2c9562c0a9(cx, fp.wrapping_add(3584), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v34[0], v34[1]);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = lda_u32_o(add64(a0, cat_w(v82, R([vdupq_n_u32(0); 2]))), v65);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = ic0e61c2c9562c0a9(cx, fp.wrapping_add(3584), v93[0], v93[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v82[0], v82[1]);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 2]))));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = lda_u32_o(add64(a0, cat_w(v83, R([vdupq_n_u32(0); 2]))), v120);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = ic0e61c2c9562c0a9(cx, fp.wrapping_add(3584), v137[0], v137[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v83[0], v83[1]);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 2]))));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					v159 = bic_r(v115, v157);
					v161 = ceq_r(v33, splat(0u32 as u32));
					v162 = bic_r(v159, v161);
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v158);
					v69 = v166;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `enc_for_reads`, called.
pub(super) unsafe extern "C" fn i82fc79c5a7313b61(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	'b5: {
		v1 = k;
		v7 = (fp as u64).wrapping_add(3072);
		v8 = (fp as u64).wrapping_add(11008);
		i74dd8b5409753a03(cx, fp.wrapping_add(25600), v1[0], v1[1], a0, 32u32);
		v10 = (fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = i34e18368437e55cc(cx, fp.wrapping_add(25600), v1[0], v1[1], v7);
		if ((v13 >= 2u64)) {
			if ((((a1 as u64)) <= v13)) {
				v20 = (fp as u64).wrapping_add(19200);
				v21 = (fp as u64).wrapping_add(21248);
				ic770cae7a7d14f2b(cx, fp.wrapping_add(25600), v1[0], v1[1], v7, a1);
				v23 = (fp as u64).wrapping_add(38912);
				core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
				core::ptr::copy((v23 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				v27 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v27 == 5u32)) {
					v38 = (fp as u64).wrapping_add(23552);
					core::ptr::copy((v20 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v31 = (fp as u64).wrapping_add(19200);
	i3b7d67b732373c51(cx, fp.wrapping_add(25600), v1[0], v1[1], v7);
	v33 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
	v35 = (fp as u64).wrapping_add(23552);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
	return ;
}

/// `cand_id`, called.
pub(super) unsafe extern "C" fn i8366b16f94fc060e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: R<4>;
	let mut v5: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	'b5: {
		v0 = k;
		v108 = fla((fp as u64).wrapping_add(0), 4);
		v109 = (fp as u64).wrapping_add(0);
		v110 = a1.wrapping_sub(v109);
		v111 = add64(v108, splat64(v110 as u64));
		v5 = 0u32;
		v12 = cne_r(ld_u8((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(640u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(v111, splat64(384u64 as u64));
			v19 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v20 = add64(v111, splat64(256u64 as u64));
			v21 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((fp as u64).wrapping_add(6912), 80);
									v65 = fla((fp as u64).wrapping_add(9472), 80);
									v66 = (l64(a0)[first(&v60) & 7] as u64);
									v68 = eq64(a0, splat64(v66 as u64));
									v69 = bic_r(v60, v68);
									v70 = any(&v69);
									if v70 {
										iad622de0e857b3e1(cx, fp.wrapping_add(13312), v60[0], v60[1], a0[0], a0[1], a0[2], a0[3], v45[0], v45[1]);
										v74 = fla((fp as u64).wrapping_add(22016), 80);
										cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									} else {
										icca6e903cb52d6e0(cx, fp.wrapping_add(13312), v60[0], v60[1], v66, v45[0], v45[1]);
										v78 = fla((fp as u64).wrapping_add(22016), 80);
										cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									}
								}
								'b17: {
									cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v60, 80);
									v83 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = ibdef143e38c1715e(cx, fp.wrapping_add(13312), v60[0], v60[1], v64[0], v64[1], v64[2], v64[3]);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = ief8978450f95b94c(cx, fp.wrapping_add(13312), v88[0], v88[1], a0[0], a0[1], a0[2], a0[3], v64[0], v64[1], v64[2], v64[3], v47[0], v47[1]);
										v92 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v110 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn i83911d36cf63873e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v153: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v163: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v164: u64;
	let mut v143: u32;
	let mut v167: u64;
	let mut v174: u64;
	let mut v172: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v138 = (v137.count_ones() as u64);
				v140 = v90.wrapping_add(((v138 as u32)));
				v141 = any(&v5);
				if v141 {
					v143 = v89.wrapping_add(8u32);
					if v141 {
						if ((v143 < v81)) {
							(v89, v90) = (v143, v140);
							continue 'l15;
						} else {
							v94 = v140;
							break 'b16;
						}
					} else {
						v94 = v140;
						break 'b16;
					}
				} else {
					v94 = v140;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v153 = v106;
			break 'b22;
		} else {
			v153 = v42;
			break 'b22;
		}
	}
	'b28: {
		v154 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v153, 2u32);
		v156 = v83.wrapping_add(((v154 as u32)));
		v158 = v156.wrapping_add(v94.wrapping_mul(v103));
		if ((v158 < v42)) {
			v163 = v158;
			break 'b28;
		} else {
			v163 = v42;
			break 'b28;
		}
	}
	'b35: {
		v164 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v163, 8u32);
		if ((v103 >= 8u32)) {
			v167 = (!0u64);
			v174 = v167;
			break 'b35;
		} else {
			v172 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v174 = v172;
			break 'b35;
		}
	}
	return ((v164 & v174));
}

/// `plan_order_patterns_inner`, called.
pub(super) unsafe extern "C" fn i83929041eaec2fb9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v18: R<2>;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v132: u32;
	let mut v175: R<2>;
	let mut v156: u32;
	let mut v164: R<2>;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v172: u32;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v184: R<2>;
	let mut v189: bool;
	let mut v251: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v192: u32;
	let mut v197: u32;
	let mut v201: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v208: u32;
	let mut v230: u32;
	let mut v236: u32;
	let mut v242: u32;
	let mut v248: u32;
	let mut v266: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v273: bool;
	let mut v395: u32;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v286: bool;
	let mut v282: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v299: u32;
	let mut v302: u32;
	let mut v387: R<2>;
	let mut v392: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v315: u32;
	let mut v316: u32;
	let mut v318: u32;
	let mut v378: u32;
	let mut v321: R<2>;
	let mut v322: u32;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v329: R<2>;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v336: u64;
	let mut v341: R<4>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v360: u64;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v351: u32;
	v18 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(26112), v18[0], v18[1]);
	v69 = (fp as u64).wrapping_add(43008);
	core::ptr::copy((v69 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i21caf6f2fed31640(cx, fp.wrapping_add(26112), v18[0], v18[1], a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i7ae4700ab417ae6a(cx, fp.wrapping_add(26112), v18[0], v18[1], v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v86 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v18, v110);
			v112 = bic_r(v18, v111);
			v113 = any(&v112);
			if v113 {
				'b14: {
					v116 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v112[0], v112[1], v66, v116);
					v119 = (((v80.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v120 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v112[0], v112[1], v66, v119);
					v122 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v123 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v112[0], v112[1], v66, v122);
					v125 = (((v117.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
					v127 = (((v117.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
					if v113 {
						if ((0u32 < v127)) {
							v130 = 0u32;
							'l15: loop {
								v132 = v125.wrapping_add(8u32.wrapping_mul(v130));
								(((v117.wrapping_add(((v132 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								(((v117.wrapping_add(((v132.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v113 {
									v156 = v130.wrapping_add(1u32);
									if v113 {
										if ((v156 < v127)) {
											v130 = v156;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					v141 = v117.wrapping_add(508u64);
					v143 = (((v117.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v144 = i28087b6c905dad23(cx, fp.wrapping_add(26112), v112[0], v112[1], v117, v143);
					(((v141 as u64)) as *mut u32).write_unaligned((words2(v144)[last(&v112)] as u32));
					v146 = v117.wrapping_add(528u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = v117.wrapping_add(484u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					if v113 {
						if ((0u32 < v149)) {
							(v164, v165, v166) = (v112, 0u32, splat(v147 as u32));
							'l25: loop {
								'b34: {
									v172 = (((base_on(&v164, (v120.wrapping_add(((336u32.wrapping_add(1704u32.wrapping_mul(v165)).wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v172 == 0u32)) {
										v184 = v166;
										break 'b34;
									} else {
										v189 = any(&v164);
										if v189 {
											v192 = (((v117.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
											v197 = (((v117.wrapping_add(((v192.wrapping_add(4u32.wrapping_mul(v165)) as u64))) as u64)) as *const u32).read_unaligned();
											v201 = (((v117.wrapping_add(((v197.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
											v203 = cgt_r(splat(v201 as u32), v166);
											v204 = and_r(v164, v203);
											v205 = bsl_r(v204, splat(v201 as u32), v166);
											v184 = v205;
											break 'b34;
										} else {
											v184 = v166;
											break 'b34;
										}
									}
								}
								v185 = bic_r(v164, v111);
								v186 = any(&v185);
								if v186 {
									v208 = v165.wrapping_add(1u32);
									if v186 {
										if ((v208 < v149)) {
											(v164, v165, v166) = (v185, v208, v184);
											continue 'l25;
										} else {
											v175 = v184;
											break 'b22;
										}
									} else {
										v175 = v184;
										break 'b22;
									}
								} else {
									v175 = v184;
									break 'b22;
								}
							}
						} else {
							v175 = splat(v147 as u32);
							break 'b22;
						}
					} else {
						v175 = splat(v147 as u32);
						break 'b22;
					}
				}
				v176 = bic_r(v112, v111);
				v177 = any(&v176);
				if v177 {
					'b39: {
						(((v146 as u64)) as *mut u32).write_unaligned((words2(v175)[last(&v176)] as u32));
						v217 = (((v148 as u64)) as *const u32).read_unaligned();
						v219 = 336u32.wrapping_add(1704u32.wrapping_mul(v217));
						v220 = (((v148 as u64)) as *const u32).read_unaligned();
						v222 = v219.wrapping_add(4u32.wrapping_mul(v220));
						v224 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if v177 {
							if ((0u32 < v224)) {
								(v227, v228, v229) = (v176, 0u32, splat(0u32 as u32));
								'l42: loop {
									'b51: {
										v230 = 8u32.wrapping_mul(v228);
										v236 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v242 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(3u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v248 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v242 != 4294967295u32)) {
											v266 = v242;
											break 'b51;
										} else {
											v266 = v248;
											break 'b51;
										}
									}
									'b54: {
										if ((v236 == 0u32)) {
											v260 = v229;
											break 'b54;
										} else {
											if ((v266 == 4294967295u32)) {
												v260 = v229;
												break 'b54;
											} else {
												v273 = any(&v227);
												if v273 {
													(v277, v278, v279) = (v227, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l63: loop {
														'b70: {
															v280 = any(&v277);
															if v280 {
																'b71: {
																	v286 = (v278 < v127);
																	if v286 {
																		v290 = bsl_r(v277, ceq_r(v279, R([vdupq_n_u32(0); 2])), splat(if v286 { u32::MAX } else { 0 }));
																		v293 = v290;
																		break 'b71;
																	} else {
																		v293 = splat(if v286 { u32::MAX } else { 0 });
																		break 'b71;
																	}
																}
																v294 = v293;
																v295 = and_r(v277, v294);
																v296 = any(&v295);
																if v296 {
																	'b80: {
																		v299 = v125.wrapping_add(8u32.wrapping_mul(v278));
																		v302 = (((v117.wrapping_add(((v299 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v302 != v236)) {
																			v308 = v279;
																			break 'b80;
																		} else {
																			if v296 {
																				'b88: {
																					v315 = (((v117.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v316 = v315.wrapping_shr(16u32 as u32);
																					v318 = (v315.wrapping_shr(8u32 as u32) & 255u32);
																					if v296 {
																						(v321, v322, v323, v324) = (v295, 0u32, splat(0u32 as u32), splat64(0u64 as u64));
																						'l87: loop {
																							'b93: {
																								if ((((v316.wrapping_shr(v322 as u32) & 1u32)) != 0u32)) {
																									v336 = (v322 as u64);
																									v341 = bsl_w(v321, orr_r(v324, shlv64(splat64(v336 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v323), R([vdupq_n_u32(0); 2]))), splat(63)))), v324);
																									v343 = bsl_r(v321, add_r(v323, splat(1u32 as u32)), v323);
																									(v346, v347) = (v343, v341);
																									break 'b93;
																								} else {
																									(v346, v347) = (v323, v324);
																									break 'b93;
																								}
																							}
																							v348 = bic_r(v321, v111);
																							v349 = any(&v348);
																							if v349 {
																								v351 = v322.wrapping_add(1u32);
																								if v349 {
																									if ((v351 < 16u32)) {
																										(v321, v322, v323, v324) = (v348, v351, v346, v347);
																										continue 'l87;
																									} else {
																										(v329, v330) = (v346, v347);
																										break 'b88;
																									}
																								} else {
																									(v329, v330) = (v346, v347);
																									break 'b88;
																								}
																							} else {
																								(v329, v330) = (v346, v347);
																								break 'b88;
																							}
																						}
																					} else {
																						(v329, v330) = (splat(0u32 as u32), splat64(0u64 as u64));
																						break 'b88;
																					}
																				}
																				'b94: {
																					v331 = bic_r(v295, v111);
																					if ((v318 != 0u32)) {
																						v360 = (v318.wrapping_sub(1u32) as u64);
																						v365 = bsl_w(v331, orr_r(v330, shlv64(splat64(v360 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v329), R([vdupq_n_u32(0); 2]))), splat(63)))), v330);
																						v367 = bsl_r(v331, add_r(v329, splat(1u32 as u32)), v329);
																						(v370, v371) = (v365, v367);
																						break 'b94;
																					} else {
																						(v370, v371) = (v330, v329);
																						break 'b94;
																					}
																				}
																				v372 = (l64(v370)[first(&v331) & 7] as u64);
																				v373 = (words2(v371)[first(&v331) & 7] as u32);
																				v374 = i64e74e9dabc09e76(cx, fp.wrapping_add(26112), v331[0], v331[1], v66, v266, v372, v373);
																				v376 = bsl_r(v331, ceq_r(v374, R([vdupq_n_u32(0); 2])), v279);
																				v308 = v376;
																				break 'b80;
																			} else {
																				v308 = v279;
																				break 'b80;
																			}
																		}
																	}
																	v309 = bic_r(v295, v111);
																	v310 = any(&v309);
																	if v310 {
																		v378 = v278.wrapping_add(1u32);
																		(v277, v278, v279) = (v309, v378, v308);
																		continue 'l63;
																	} else {
																		v282 = v308;
																		break 'b70;
																	}
																} else {
																	v282 = v279;
																	break 'b70;
																}
															} else {
																v282 = v279;
																break 'b70;
															}
														}
														v283 = bic_r(v227, v111);
														v284 = any(&v283);
														if v284 {
															v381 = v282;
															v382 = and_r(v283, v381);
															v383 = any(&v382);
															if v383 {
																v387 = add_r(splat(v222 as u32), mul_r(splat(4u32 as u32), v229));
																{ let i = words2(v387); stj_u32(v382, splat(v236 as u32), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v392 = bsl_r(v382, add_r(v229, splat(1u32 as u32)), v229);
																v260 = v392;
																break 'b54;
															} else {
																v260 = v229;
																break 'b54;
															}
														} else {
															v260 = v229;
															break 'b54;
														}
													}
												} else {
													v260 = v229;
													break 'b54;
												}
											}
										}
									}
									v261 = bic_r(v227, v111);
									v262 = any(&v261);
									if v262 {
										v395 = v228.wrapping_add(1u32);
										if v262 {
											if ((v395 < v224)) {
												(v227, v228, v229) = (v261, v395, v260);
												continue 'l42;
											} else {
												v251 = v260;
												break 'b39;
											}
										} else {
											v251 = v260;
											break 'b39;
										}
									} else {
										v251 = v260;
										break 'b39;
									}
								}
							} else {
								v251 = splat(0u32 as u32);
								break 'b39;
							}
						} else {
							v251 = splat(0u32 as u32);
							break 'b39;
						}
					}
					v252 = bic_r(v176, v111);
					v253 = any(&v252);
					if v253 {
						(((v120.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v251)[last(&v252)] as u32));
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

/// `wave_head_size`'s chunk of every lane.
pub(super) unsafe fn i83cfa9a4a1bae763(cx: Cx) {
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
	i855a6b4ef15f14ff(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `k0_pass_count_items_n`, called.
pub(super) unsafe extern "C" fn i84087f7ea8c4878b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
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
	v11 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = ifb64803d849ff25c(cx, fp.wrapping_add(15872), v4[0], v4[1], a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `clif_tape_end_of`, called.
pub(super) unsafe extern "C" fn i841dbefffa75ffa6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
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
			v16 = ia5c343e72bbdea7a(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id800ccd59a2b2174(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_val`, called.
pub(super) unsafe extern "C" fn i844ce19c4250308c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: i64;
	let mut v37: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(((a5 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((a0.wrapping_add(((a5.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = ib76520f883a0c579(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3, a4, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((a0.wrapping_add(((a5.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((a0.wrapping_add(((a5.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `ch_maps_in`, called.
pub(super) unsafe extern "C" fn i845122a0d6174191(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v25: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v43: u32;
	'b4: {
		v1 = k;
		v10 = a1.wrapping_add(48u32);
		v14 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v14)) {
			(v17, v18, v19) = (v10, 0u32, 0u32);
			'l3: loop {
				'b7: {
					v22 = (((a0.wrapping_add(((v17 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v22 == 9u32)) {
						v29 = v18.wrapping_add(1u32);
						v32 = v29;
						break 'b7;
					} else {
						v32 = v18;
						break 'b7;
					}
				}
				v36 = (((a0.wrapping_add(((v17.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v41 = any(&v1);
				if v41 {
					v43 = v19.wrapping_add(1u32);
					if v41 {
						if ((v43 < v14)) {
							(v17, v18, v19) = (v40, v32, v43);
							continue 'l3;
						} else {
							v25 = v32;
							break 'b4;
						}
					} else {
						v25 = v32;
						break 'b4;
					}
				} else {
					v25 = v32;
					break 'b4;
				}
			}
		} else {
			v25 = 0u32;
			break 'b4;
		}
	}
	return v25;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i847294dca23df8ab(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v101: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v103: R<2>;
	let mut v118: R<2>;
	'b5: {
		v8 = k;
		v23 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v24 = iac3b5f1e787af695(cx, fp.wrapping_add(3584), v8[0], v8[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v23[0], v23[1]);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i05f56ea94553912a(cx, fp.wrapping_add(3584), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 1u32);
				v36 = ceq_r(v34, splat(1u32 as u32));
				v37 = and_r(v31, v36);
				v38 = any(&v37);
				if v38 {
					v44 = { let c0: R<2> = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }); i670813c80ae001a7(cx, fp.wrapping_add(3584), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 2u32, c0[0], c0[1]) };
					v46 = { let c0: R<2> = and_r(v25, splat(1023u32 as u32)); idb86b833c9d4c261(cx, fp.wrapping_add(5632), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v44[0], v44[1], c0[0], c0[1], 8u32) };
					v47 = (!0u64);
					v51 = shrv64(splat64(v47 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v53 = and_r(v51, splat64(((!255u64)) as u64));
					v54 = and_r(v46, v53);
					v55 = mvn_r(v54);
					v63 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v55, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v55)), splat64(9259542123273814144u64 as u64)), v53), splat64(0u64 as u64));
					v64 = and_r(v37, v63);
					v65 = any(&v64);
					if v65 {
						v73 = and_r(v54, splat64(71777214294589695u64 as u64));
						v77 = bsl_w(v64, add64(v73, and_r(shr64(v54, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v54);
						v78 = and_r(v77, splat64(281470681808895u64 as u64));
						v82 = bsl_w(v64, add64(v78, and_r(shr64(v77, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v54);
						v83 = and_r(v82, splat64(4294967295u64 as u64));
						v89 = bsl_r(v64, (lo::<2, 4>(add64(v24, bsl_w(v64, add64(v83, shr64(v82, (32u64 as u32) % 64)), v54)))), v30);
						v90 = orr_r(v29, v64);
						(v68, v69) = (v90, v89);
						break 'b8;
					} else {
						(v68, v69) = (v29, v30);
						break 'b8;
					}
				} else {
					(v68, v69) = (v29, v30);
					break 'b8;
				}
			}
			v70 = bic_r(v31, v68);
			v71 = any(&v70);
			if v71 {
				v93 = add_r(v25, splat(1u32 as u32));
				(v96, v97, v98) = (v70, v93, v24);
				'l11: loop {
					'b16: {
						v99 = any(&v96);
						if v99 {
							v106 = cle_r(v97, a3);
							v107 = and_r(v96, v106);
							v108 = any(&v107);
							if v108 {
								v111 = i07e2febf9a8e2eb6(cx, fp.wrapping_add(3584), v107[0], v107[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 1u32, v97[0], v97[1]);
								v113 = bsl_w(v107, add64(v98, v111), v98);
								v114 = bic_r(v107, v68);
								v115 = any(&v114);
								if v115 {
									v118 = add_r(v97, splat(1u32 as u32));
									(v96, v97, v98) = (v114, v118, v113);
									continue 'l11;
								} else {
									v101 = v113;
									break 'b16;
								}
							} else {
								v101 = v98;
								break 'b16;
							}
						} else {
							v101 = v98;
							break 'b16;
						}
					}
					v103 = bsl_r(v70, (lo::<2, 4>(v101)), v69);
					v41 = v103;
					break 'b5;
				}
			} else {
				v41 = v69;
				break 'b5;
			}
		} else {
			v41 = v30;
			break 'b5;
		}
	}
	return v41;
}

/// `src_item`, called.
pub(super) unsafe extern "C" fn i84d06219197cce07(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v13: R<2>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v49: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v78: u32;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v82: u64;
	let mut v84: R<2>;
	let mut v95: u32;
	v2 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v20 = (fp as u64).wrapping_add(7680);
	v21 = (fp as u64).wrapping_add(10240);
	i31b3a3c2fac97994(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v17);
	v23 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
	core::ptr::copy((v23 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
	v27 = (((v21.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v29 = (((v21.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v31 = (((v21.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v21.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41) = (v31, v29, a1, 0u32, v27, v13, v33);
	'l1: loop {
		'b9: {
			'b4: {
				v42 = v35.wrapping_sub(v36);
				v43 = i163d3be5934b6f52(cx, fp.wrapping_add(18944), v2[0], v2[1], v20);
				v44 = v42.wrapping_add(v43);
				if ((v37 < v44)) {
					break 'b4;
				} else {
					if ((v38.wrapping_add(1u32) == v19)) {
						break 'b4;
					} else {
						v56 = v37.wrapping_sub(v44);
						v57 = (fp as u64).wrapping_add(13568);
						i31b3a3c2fac97994(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v41);
						core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 80);
						core::ptr::copy((v23 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
						v62 = (((v57.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
						v64 = (((v57.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v66 = (((v57.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v57.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						(v86, v87, v88, v89, v90, v91) = (v40, v66, v64, v56, v62, v68);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v37 >= v42)) as u8));
				v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v49 {
					v71 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v74 = id1be3d092f62a3b3(cx, fp.wrapping_add(20480), v2[0], v2[1], v39, 0u32, v71.wrapping_add(v37).wrapping_sub(v42), 1u32, 0u64);
					v76 = (((v74 as i64)) as u32);
					v80 = v76;
					break 'b10;
				} else {
					v78 = v36.wrapping_add(v37);
					v80 = v78;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v80);
			v82 = (fp as u64).wrapping_add(16384);
			core::ptr::copy((v20 as u64) as *const u8, (v82 as u64) as *mut u8, 80);
			v84 = orr_r(v40, v2);
			(v86, v87, v88, v89, v90, v91) = (v84, v35, v36, v37, v39, v41);
			break 'b9;
		}
		v92 = bic_r(v2, v86);
		v93 = any(&v92);
		if v93 {
			v95 = v38.wrapping_add(1u32);
			if v93 {
				(v35, v36, v37, v38, v39, v40, v41) = (v87, v88, v89, v95, v90, v86, v91);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_scan_items`'s chunk of every lane.
pub(super) unsafe fn i84e750502e36e54d(cx: Cx) {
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
	i17a30afba94c30bb(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_proposer`, called.
pub(super) unsafe extern "C" fn i853e7df81db8e1f7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: u64;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v133: bool;
	let mut v130: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v131: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v191: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v194: u32;
	'b5: {
		v0 = k;
		v20 = (l64(a0)[first(&v0) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = (l64(a2)[first(&v0) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0) & 7] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = i6e518d7b1cb853b9(cx, fp.wrapping_add(30208), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
				sta_u32(a2, v0, v36);
				sta_u32(a3, v0, splat(0u32 as u32));
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v0);
				v44 = lda_u32_o(add64(v40, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
				v46 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v44, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v47 = lda_u64(v39, v0);
				v50 = lda_u32_o(add64(v47, cat_w(a1, R([vdupq_n_u32(0); 2]))), v0);
				v51 = cne_r(v50, splat(2u32 as u32));
				v53 = orr_r(v51, ceq_r(v46, splat(0u32 as u32)));
				v54 = v53;
				v55 = bic_r(v0, v54);
				v56 = any(&v55);
				if v56 {
					v62 = i81f580a5d18bbef1(cx, fp.wrapping_add(30208), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
					v63 = bsl_r(v55, v62, v53);
					v66 = v63;
					break 'b6;
				} else {
					v66 = v53;
					break 'b6;
				}
			}
			v67 = v66;
			v68 = and_r(v0, v67);
			v69 = bic_r(v0, v68);
			v70 = any(&v69);
			if v70 {
				'b11: {
					v72 = fla((fp as u64).wrapping_add(10752), 288);
					v73 = lda_u64(v39, v69);
					v75 = lda_u64(add64(a0, splat64(184u64 as u64)), v69);
					v77 = lda_u64(add64(a0, splat64(192u64 as u64)), v69);
					v79 = lda_u32(add64(a0, splat64(200u64 as u64)), v69);
					v80 = add64(a0, splat64(208u64 as u64));
					v81 = lda_u64(v39, v69);
					v85 = lda_u32_o(add64(v81, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v69);
					v86 = fla((fp as u64).wrapping_add(19968), 288);
					v87 = (l64(a0)[first(&v69) & 7] as u64);
					v89 = eq64(a0, splat64(v87 as u64));
					v90 = bic_r(v69, v89);
					v91 = (l64(v73)[first(&v69) & 7] as u64);
					v93 = eq64(v73, splat64(v91 as u64));
					v94 = bic_r(v69, v93);
					v95 = orr_r(v90, v94);
					v96 = (l64(v75)[first(&v69) & 7] as u64);
					v98 = eq64(v75, splat64(v96 as u64));
					v99 = bic_r(v69, v98);
					v100 = orr_r(v95, v99);
					v101 = (l64(v77)[first(&v69) & 7] as u64);
					v103 = eq64(v77, splat64(v101 as u64));
					v104 = bic_r(v69, v103);
					v105 = orr_r(v100, v104);
					v106 = (l64(v80)[first(&v69) & 7] as u64);
					v108 = eq64(v80, splat64(v106 as u64));
					v109 = bic_r(v69, v108);
					v110 = orr_r(v105, v109);
					v111 = any(&v110);
					if v111 {
						{ let c0: R<2> = splat(4294967295u32 as u32); let c1: R<2> = splat(0u32 as u32); let c2: R<2> = splat(0u32 as u32); let c3: R<2> = splat(0u32 as u32); let c4: R<2> = splat(4294967295u32 as u32); iebd35e3020fbacf0(cx, fp.wrapping_add(30208), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v73[0], v73[1], v73[2], v73[3], v75[0], v75[1], v75[2], v75[3], v77[0], v77[1], v77[2], v77[3], v79[0], v79[1], v80[0], v80[1], v80[2], v80[3], v85[0], v85[1], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], c4[0], c4[1]) };
						v115 = fla((fp as u64).wrapping_add(49664), 288);
						cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(49664), &v69, 288);
						break 'b11;
					} else {
						i6799566d37a3cc1b(cx, fp.wrapping_add(30208), v69[0], v69[1], v87, v91, v96, v101, v79[0], v79[1], v106, v85[0], v85[1], 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
						v119 = fla((fp as u64).wrapping_add(49664), 288);
						cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(49664), &v69, 288);
						break 'b11;
					}
				}
				cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(19968), &v69, 288);
				(v124, v125, v126, v127) = (v69, 0u32, a1, splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v128 = any(&v124);
						if v128 {
							'b18: {
								v133 = (v125 < 8u32);
								if v133 {
									v138 = bsl_r(v124, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v46.0[r], vdupq_n_s32(-(((v125 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32)), splat(if v133 { u32::MAX } else { 0 }));
									v141 = v138;
									break 'b18;
								} else {
									v141 = splat(if v133 { u32::MAX } else { 0 });
									break 'b18;
								}
							}
							v142 = v141;
							v143 = and_r(v124, v142);
							v144 = any(&v143);
							if v144 {
								'b23: {
									v146 = lda_u64(v39, v143);
									v150 = lda_u32(add64(v146, cat_w(add_r(v126, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v143);
									v155 = bsl_r(v143, add_r(v126, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v150)))), v126);
									v158 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v46.0[r], vdupq_n_s32(-(((v125 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
									v159 = v158;
									v160 = bic_r(v143, v159);
									v161 = any(&v160);
									if v161 {
										v164 = i81f580a5d18bbef1(cx, fp.wrapping_add(30208), v160[0], v160[1], a0[0], a0[1], a0[2], a0[3], v155[0], v155[1]);
										v165 = bsl_r(v160, v164, v158);
										v168 = v165;
										break 'b23;
									} else {
										v168 = v158;
										break 'b23;
									}
								}
								'b28: {
									v169 = v168;
									v170 = and_r(v143, v169);
									v171 = bic_r(v143, v170);
									v172 = bic_r(v171, v68);
									v173 = any(&v172);
									if v173 {
										v175 = lda_u32(a3, v172);
										sta_u32(a3, v172, add_r(v175, splat(1u32 as u32)));
										v178 = i6e518d7b1cb853b9(cx, fp.wrapping_add(30208), v172[0], v172[1], v72[0], v72[1], v72[2], v72[3], v155[0], v155[1]);
										v179 = lda_u32(a2, v172);
										v181 = clt_r(v178, v179);
										v182 = and_r(v172, v181);
										v183 = any(&v182);
										if v183 {
											sta_u32(a2, v182, v178);
											v191 = bsl_r(v182, v155, v127);
											v186 = v191;
											break 'b28;
										} else {
											v186 = v127;
											break 'b28;
										}
									} else {
										v186 = v127;
										break 'b28;
									}
								}
								v187 = bic_r(v143, v68);
								v188 = any(&v187);
								if v188 {
									v194 = v125.wrapping_add(1u32);
									(v124, v125, v126, v127) = (v187, v194, v155, v186);
									continue 'l12;
								} else {
									v130 = v186;
									break 'b17;
								}
							} else {
								v130 = v127;
								break 'b17;
							}
						} else {
							v130 = v127;
							break 'b17;
						}
					}
					v131 = bsl_r(v69, v130, splat(4294967295u32 as u32));
					v60 = v131;
					break 'b5;
				}
			} else {
				v60 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v58 = i4d3a27b7921129c5(cx, fp.wrapping_add(0), v0[0], v0[1], v20, a1[0], a1[1], v24, v29);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i8559841c666af083(cx: Cx) {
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
	ifed0b1c52384f035(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_head_size_inner`, called.
pub(super) unsafe extern "C" fn i855a6b4ef15f14ff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v7: R<2>;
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
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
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
	i871f2def329154fc(cx, fp.wrapping_add(22528), v7[0], v7[1]);
	v60 = (fp as u64).wrapping_add(39424);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(22528), v7[0], v7[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(22528), v7[0], v7[1], v63);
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
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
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
						v119 = ifb64803d849ff25c(cx, fp.wrapping_add(22528), v113[0], v113[1], v57, v118);
						v121 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v122 = ifb64803d849ff25c(cx, fp.wrapping_add(22528), v113[0], v113[1], v57, v121);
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
											v159 = ib7895ca422e7f5ad(cx, fp.wrapping_add(22528), v113[0], v113[1], v122, v158, v123);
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
					v192 = i03eb0679bee478b4(cx, fp.wrapping_add(22528), v113[0], v113[1], v82, 4u32, ((v187.wrapping_add(8u32.wrapping_mul(v142).wrapping_mul(v185)) as u64)));
					if ((!v192)) {
						return ;
					} else {
						if v114 {
							v209 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v210 = ifb64803d849ff25c(cx, fp.wrapping_add(22528), v113[0], v113[1], v57, v209);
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

