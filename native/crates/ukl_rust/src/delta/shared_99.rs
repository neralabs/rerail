//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_clear_items_n`, called.
pub(super) unsafe fn ie8fdadb0295956e1(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v10: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v92: u32;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v136: u32;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v202: u32;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	'b5: {
		v10 = k;
		v26 = (l64(a0)[first(&v10)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v10, v28);
		v30 = (l64(a3)[first(&v10)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v10, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = a2.wrapping_add(20u64);
				v38 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v38.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v48 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v49 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v48 as u32));
					v51 = lda_u32(add64(v49, splat64(320u64 as u64)), v10);
					v52 = add_r(splat(320u32 as u32), v51);
					v54 = lda_u32(add64(v49, splat64(616u64 as u64)), v10);
					v56 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v52, v54).0[r], vdupq_n_s32(-2))));
					v59 = v56;
					break 'b6;
				} else {
					v59 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v61 = cgt_r(v59, splat(0u32 as u32));
				v62 = and_r(v10, v61);
				v63 = bsl_r(v62, v59, splat(0u32 as u32));
				v64 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v64.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v70 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v71 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v70 as u32));
					v73 = lda_u32(add64(v71, splat64(320u64 as u64)), v10);
					v74 = add_r(splat(320u32 as u32), v73);
					v76 = lda_u32(add64(v71, splat64(616u64 as u64)), v10);
					v78 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v74, v76).0[r], vdupq_n_s32(-2))));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v83 = cgt_r(v81, v63);
				v84 = and_r(v10, v83);
				v85 = bsl_r(v84, v81, v63);
				v86 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v86.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v92 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v93 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v92 as u32));
					v95 = lda_u32(add64(v93, splat64(320u64 as u64)), v10);
					v96 = add_r(splat(320u32 as u32), v95);
					v98 = lda_u32(add64(v93, splat64(616u64 as u64)), v10);
					v100 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v96, v98).0[r], vdupq_n_s32(-2))));
					v103 = v100;
					break 'b12;
				} else {
					v103 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v105 = cgt_r(v103, v85);
				v106 = and_r(v10, v105);
				v107 = bsl_r(v106, v103, v85);
				v108 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v108.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v114 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v115 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v114 as u32));
					v117 = lda_u32(add64(v115, splat64(320u64 as u64)), v10);
					v118 = add_r(splat(320u32 as u32), v117);
					v120 = lda_u32(add64(v115, splat64(616u64 as u64)), v10);
					v122 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v118, v120).0[r], vdupq_n_s32(-2))));
					v125 = v122;
					break 'b15;
				} else {
					v125 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v127 = cgt_r(v125, v107);
				v128 = and_r(v10, v127);
				v129 = bsl_r(v128, v125, v107);
				v130 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v130.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v136 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v137 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v136 as u32));
					v139 = lda_u32(add64(v137, splat64(320u64 as u64)), v10);
					v140 = add_r(splat(320u32 as u32), v139);
					v142 = lda_u32(add64(v137, splat64(616u64 as u64)), v10);
					v144 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v140, v142).0[r], vdupq_n_s32(-2))));
					v147 = v144;
					break 'b18;
				} else {
					v147 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v149 = cgt_r(v147, v129);
				v150 = and_r(v10, v149);
				v151 = bsl_r(v150, v147, v129);
				v152 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v152.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v158 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v159 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v158 as u32));
					v161 = lda_u32(add64(v159, splat64(320u64 as u64)), v10);
					v162 = add_r(splat(320u32 as u32), v161);
					v164 = lda_u32(add64(v159, splat64(616u64 as u64)), v10);
					v166 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v162, v164).0[r], vdupq_n_s32(-2))));
					v169 = v166;
					break 'b21;
				} else {
					v169 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v171 = cgt_r(v169, v151);
				v172 = and_r(v10, v171);
				v173 = bsl_r(v172, v169, v151);
				v174 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v174.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v180 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v181 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v180 as u32));
					v183 = lda_u32(add64(v181, splat64(320u64 as u64)), v10);
					v184 = add_r(splat(320u32 as u32), v183);
					v186 = lda_u32(add64(v181, splat64(616u64 as u64)), v10);
					v188 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v184, v186).0[r], vdupq_n_s32(-2))));
					v191 = v188;
					break 'b24;
				} else {
					v191 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v193 = cgt_r(v191, v173);
				v194 = and_r(v10, v193);
				v195 = bsl_r(v194, v191, v173);
				v196 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v196.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v202 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v203 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v202 as u32));
					v205 = lda_u32(add64(v203, splat64(320u64 as u64)), v10);
					v206 = add_r(splat(320u32 as u32), v205);
					v208 = lda_u32(add64(v203, splat64(616u64 as u64)), v10);
					v210 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v206, v208).0[r], vdupq_n_s32(-2))));
					v213 = v210;
					break 'b27;
				} else {
					v213 = splat(0u32 as u32);
					break 'b27;
				}
			}
			v215 = cgt_r(v213, v195);
			v216 = and_r(v10, v215);
			v217 = bsl_r(v216, v213, v195);
			v45 = v217;
			break 'b5;
		} else {
			v43 = i2ce0278233f26fd5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = splat(v43 as u32);
			break 'b5;
		}
	}
	return v45;
}

/// `consolidate_passes_items_n`, called.
pub(super) unsafe fn ie90e5ff4efe3a08f(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v57: R<4>;
	let mut v61: u32;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i668dfbc18b685db2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
					v31 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
					break 'b6;
				} else {
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v11, a1, a2, true);
					v35 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
					break 'b9;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
			v61 = (((v40 as u64)) as *const u32).read_unaligned();
			v62 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v61 as u32));
			v63 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v64 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v66 = lda_u32(add64(v63, splat64(12u64 as u64)), v2);
			v68 = clt_r(v66, v64);
			v69 = bic_r(v2, v68);
			v70 = bsl_r(v69, splat(0u32 as u32), v64);
			v28 = v70;
			break 'b5;
		} else {
			v26 = i93985919e8e7f418(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wave_head_scan`'s chunk of every lane.
pub(super) unsafe fn ie90e9b43693c9a7b(cx: Cx) {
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
	i4fffc0c7726f5f2f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_held_before`, called.
#[inline]
pub(super) unsafe fn ie92a7f6f6ece822b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = if1bca419833c5100(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `sk_label_put`, called.
pub(super) unsafe fn ie95776bb3ff20bf2(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			if1f22592d19f1d81(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i1df203ae2c2f6d8a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `ch_bound`, called.
pub(super) unsafe fn ie9753d2865551cb1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v15: i64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v24: R<2>;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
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
													v98 = cat_w(v97, R([vdupq_n_u32(0); 2]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v45);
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

/// `clif_f17_side`, called.
#[inline(never)]
pub(super) unsafe fn ie9910a9e125ccc32(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v12: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v64: u32;
	let mut v65: u64;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	v1 = k;
	v9 = 0u32;
	v12 = R([vdupq_n_u32(0); 2]);
	v18 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = v18.wrapping_add(8u32.wrapping_mul(a3));
	v21 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 0u32, 4u32);
	v22 = (v21 as u32);
	v23 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 4u32, 4u32);
	v24 = (v23 as u32);
	v26 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
	v27 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26, 4u32);
	v28 = (v27 as u32);
	v30 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26.wrapping_add(4u32), 4u32);
	v31 = (v30 as u32);
	(v33, v34, v35) = (v1, splat(v28 as u32), splat(v31 as u32));
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v44 = clt_r(v34, v35);
				v45 = and_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v50 = R(core::array::from_fn(|r| vshlq_u32(add_r(v34, v35).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
					v52 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v45, splat64(a0 as u64), splat(v24 as u32), mul_r(splat(8u32 as u32), v50), 4u32);
					v55 = clt_r((lo::<2, 4>(v52)), splat(a4 as u32));
					v56 = and_r(v45, v55);
					v57 = bic_r(v45, v55);
					v59 = bsl_r(v56, add_r(v50, splat(1u32 as u32)), v34);
					v60 = bsl_r(v57, v50, v35);
					(v33, v34, v35) = (v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = clt_r(v34, splat(v31 as u32));
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v64 = (words2(mul_r(splat(8u32 as u32), v34))[first(&v40)] as u32);
				v65 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v40, a0, v24, v64, 4u32);
				v68 = bsl_r(v40, splat(if ((((v65 as u32)) == a4)) { u32::MAX } else { 0 }), v38);
				v71 = v68;
				break 'b9;
			} else {
				v71 = v38;
				break 'b9;
			}
		}
		'b12: {
			v72 = v71;
			v73 = and_r(v1, v72);
			v74 = any(&v73);
			if v74 {
				v78 = (words2(add_r(mul_r(splat(8u32 as u32), v34), splat(4u32 as u32)))[first(&v73)] as u32);
				v79 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a0, v24, v78, 4u32);
				v80 = (v79 as u32);
				(v83, v84) = (v73, v80);
				break 'b12;
			} else {
				(v83, v84) = (v12, v9);
				break 'b12;
			}
		}
		v85 = bic_r(v1, v83);
		return bsl_r(v85, splat(0u32 as u32), splat(v84 as u32));
	}
}

/// `k0_put`, called.
pub(super) unsafe fn ie99df519219e8cbf(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i64, a3: R<4>, a4: i64, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i491a0d0520072884(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `consolidate_header_items_inner`, called.
pub(super) unsafe fn ie9b507884127c9d5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
		i622a6d0ed8747c45(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `member_kills_n`, called.
pub(super) unsafe fn ie9cddeb60a0e0146(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i219cdbd088e2bff7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = icc6477d0af03c93d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `src_diff`, called.
pub(super) unsafe fn iea4596a7963666e1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<4>;
	let mut v70: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v88: R<2>;
	let mut v107: R<2>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i32;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v2);
				v20 = ne64(v18, splat64(0u64 as u64));
				v21 = and_r(v2, v20);
				v22 = any(&v21);
				if v22 {
					v28 = lda_u64(v17, v21);
					v30 = lda_u64(add64(v28, splat64(600u64 as u64)), v21);
					v36 = lda_u32(add64(v28, add64(v30, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
					(v39, v40) = (v21, v36);
					break 'b6;
				} else {
					(v39, v40) = (v5, splat(v8 as u32));
					break 'b6;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = any(&v41);
			if v42 {
				'b11: {
					v44 = fla(cx.fp as u64 + 7424, 80);
					v45 = fla(cx.fp as u64 + 6912, 4);
					v46 = fla(cx.fp as u64 + 7168, 1);
					v47 = fla(cx.fp as u64 + 9984, 80);
					v48 = (l64(a0)[first(&v41)] as u64);
					v50 = eq64(a0, splat64(v48 as u64));
					v51 = bic_r(v41, v50);
					v52 = (l64(v45)[first(&v41)] as u64);
					v54 = eq64(v45, splat64(v52 as u64));
					v55 = bic_r(v41, v54);
					v56 = orr_r(v51, v55);
					v57 = (l64(v46)[first(&v41)] as u64);
					v59 = eq64(v46, splat64(v57 as u64));
					v60 = bic_r(v41, v59);
					v61 = orr_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						i2074724bea486bbf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, a0, a1, v45, v46);
						v66 = fla(cx.fp as u64 + 29184, 80);
						cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 29184), &v41, 80);
						break 'b11;
					} else {
						ibab1896d834fb1c5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, v48, a1, v52, v57);
						v70 = fla(cx.fp as u64 + 29184, 80);
						cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 29184), &v41, 80);
						break 'b11;
					}
				}
				'b16: {
					cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 9984), &v41, 80);
					v74 = cne_r(ld_u8(((cx.fp as u64 + 7168)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
					v75 = v74;
					v76 = bic_r(v41, v75);
					v77 = any(&v76);
					if v77 {
						'b17: {
							v79 = fla(cx.fp as u64 + 7488, 80);
							v80 = cne_r(ld_u8(((cx.fp as u64 + 7488)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
							v81 = v80;
							v82 = and_r(v76, v81);
							v83 = bic_r(v76, v81);
							v84 = any(&v82);
							if v84 {
								v90 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 80);
								v91 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 6912)) as *const u32).add(4 * r))));
								v92 = fla(cx.fp as u64 + 7468, 80);
								v93 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
								v94 = sub_r(v91, v93);
								v96 = lda_u64(add64(v90, splat64(600u64 as u64)), v82);
								v102 = lda_u32(add64(v90, add64(v96, cat_w(mul_r(splat(4u32 as u32), v94), R([vdupq_n_u32(0); 2])))), v82);
								v105 = v102;
								break 'b17;
							} else {
								v105 = splat(v8 as u32);
								break 'b17;
							}
						}
						v107 = bsl_r(v76, bsl_r(v83, splat((1i64 as i32) as u32), v105), splat((-1i64 as i32) as u32));
						v87 = v107;
						break 'b16;
					} else {
						v87 = splat((-1i64 as i32) as u32);
						break 'b16;
					}
				}
				v88 = bsl_r(v41, v87, v40);
				v26 = v88;
				break 'b5;
			} else {
				v26 = v40;
				break 'b5;
			}
		} else {
			v24 = ie01c3351b378429b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `consolidate_ranges`'s chunk of every lane.
pub(super) unsafe fn iea4ffcfff583cef8(cx: Cx) {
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
	i6a602e887854714d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn iea5acb5086c02e26(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v196: R<4>;
	let mut v200: u64;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v210: R<2>;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: bool;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v244: R<2>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v267: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v281: R<2>;
	let mut v291: bool;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v305: R<2>;
	let mut v307: u32;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v848: u32;
	let mut v849: R<2>;
	let mut v850: R<4>;
	let mut v852: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v329: R<2>;
	let mut v330: R<4>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v361: bool;
	let mut v859: bool;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v350: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v363: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v861: R<2>;
	let mut v1014: bool;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: bool;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v1016: R<2>;
	let mut v397: u32;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v882: R<2>;
	let mut v884: R<2>;
	let mut v887: R<2>;
	let mut v910: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v913: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<4>;
	let mut v922: R<2>;
	let mut v923: R<4>;
	let mut v1024: u32;
	let mut v1025: u32;
	let mut v1026: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v438: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: bool;
	let mut v929: bool;
	let mut v1034: R<2>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v892: u32;
	let mut v893: u32;
	let mut v895: R<2>;
	let mut v898: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v999: u32;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v1071: u32;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1075: R<4>;
	let mut v1077: R<4>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v446: u32;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v1042: u32;
	let mut v1043: R<2>;
	let mut v1048: R<2>;
	let mut v1050: R<4>;
	let mut v1054: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v431: R<2>;
	let mut v468: bool;
	let mut v903: R<2>;
	let mut v944: R<2>;
	let mut v946: R<2>;
	let mut v949: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v1084: bool;
	let mut v1213: u64;
	let mut v1214: u64;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: bool;
	let mut v1064: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: bool;
	let mut v1086: R<2>;
	let mut v481: u32;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v489: u32;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v472: bool;
	let mut v954: u32;
	let mut v955: u32;
	let mut v957: R<2>;
	let mut v960: R<2>;
	let mut v1100: u32;
	let mut v1101: u32;
	let mut v1102: bool;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: bool;
	let mut v508: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v1105: R<2>;
	let mut v1107: R<2>;
	let mut v1110: R<2>;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1128: u32;
	let mut v1129: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1135: R<2>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<4>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v602: R<2>;
	let mut v603: u64;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v970: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v980: R<2>;
	let mut v981: R<4>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: bool;
	let mut v1149: bool;
	let mut v523: u32;
	let mut v524: u32;
	let mut v525: u32;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v985: u32;
	let mut v986: u32;
	let mut v988: R<2>;
	let mut v989: u32;
	let mut v992: R<4>;
	let mut v982: R<2>;
	let mut v983: bool;
	let mut v1119: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1154: bool;
	let mut v1205: u32;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v530: bool;
	let mut v592: R<2>;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v996: R<2>;
	let mut v1157: u32;
	let mut v1158: u32;
	let mut v1159: bool;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v1166: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v588: R<2>;
	let mut v548: u32;
	let mut v549: u64;
	let mut v551: u32;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v558: u32;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v629: bool;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: bool;
	let mut v565: bool;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v1174: u32;
	let mut v1175: R<2>;
	let mut v1180: R<2>;
	let mut v1182: R<4>;
	let mut v1186: R<2>;
	let mut v1187: R<2>;
	let mut v1189: R<2>;
	let mut v1191: R<4>;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1196: R<2>;
	let mut v1197: R<4>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v644: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v1198: R<2>;
	let mut v1199: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v567: R<2>;
	let mut v569: R<2>;
	let mut v573: R<2>;
	let mut v653: R<2>;
	let mut v665: bool;
	let mut v1202: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v675: u32;
	let mut v677: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v683: u32;
	let mut v685: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: bool;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v726: bool;
	let mut v840: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v836: R<2>;
	let mut v739: u32;
	let mut v740: u32;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v749: u32;
	let mut v750: u64;
	let mut v752: u32;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: u32;
	let mut v761: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v773: R<2>;
	let mut v775: R<4>;
	let mut v778: R<2>;
	let mut v782: R<2>;
	let mut v786: R<2>;
	let mut v788: R<4>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v823: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v812: R<2>;
	let mut v814: R<2>;
	let mut v832: R<2>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64 + 7936);
	v88 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				'b15: {
					v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
					v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
					v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
					v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
					v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
					v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
					v172 = (((v104 as u64)) as *const u32).read_unaligned();
					v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v177 = fla(cx.fp as u64 + 22528, 48);
					v178 = v101.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
					v181 = v101.wrapping_add(60u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
					v184 = fla(cx.fp as u64 + 24064, 48);
					v186 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
					v187 = bic_r(v150, v186);
					v189 = splat(if ((v183 == v183)) { u32::MAX } else { 0 });
					v190 = bic_r(v150, v189);
					v191 = orr_r(v187, v190);
					v192 = any(&v191);
					if v192 {
						if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, splat64(v180 as u64), splat64(v183 as u64), 5u32, v174, 2u32);
						v196 = fla(cx.fp as u64 + 34816, 48);
						cpyb((cx.fp as u64 + 24064), (cx.fp as u64 + 34816), &v150, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v200 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v200 as u64); 8], &v150, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 24064), &v150, 48);
				(v205, v206, v207) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l16: loop {
					'b21: {
						v208 = any(&v205);
						if v208 {
							v221 = clt_r(v206, splat(v176 as u32));
							v222 = and_r(v205, v221);
							v223 = any(&v222);
							if v223 {
								'b26: {
									v226 = (words2(v206)[first(&v222)] as u32);
									v227 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172, v174);
									v228 = (v227 != 4294967295u32);
									if v228 {
										v231 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172);
										v232 = bsl_r(v222, v231, splat(if v228 { u32::MAX } else { 0 }));
										v235 = v232;
										break 'b26;
									} else {
										v235 = splat(if v228 { u32::MAX } else { 0 });
										break 'b26;
									}
								}
								v236 = v235;
								v237 = and_r(v222, v236);
								v239 = bsl_r(v237, add_r(v207, splat(1u32 as u32)), v207);
								v240 = bic_r(v222, v149);
								v241 = any(&v240);
								if v241 {
									v244 = bsl_r(v240, add_r(v206, splat(1u32 as u32)), v206);
									(v205, v206, v207) = (v240, v244, v239);
									continue 'l16;
								} else {
									v210 = v239;
									break 'b21;
								}
							} else {
								v210 = v207;
								break 'b21;
							}
						} else {
							v210 = v207;
							break 'b21;
						}
					}
					'b27: {
						v211 = (((v178 as u64)) as *const u32).read_unaligned();
						v212 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v211);
						v214 = (((v212.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v215 = cgt_r(v210, splat(0u32 as u32));
						v216 = v215;
						v217 = and_r(v150, v216);
						v218 = any(&v217);
						if v218 {
							v251 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v217, v112, 14u32, cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v214 as u32), v210))), R([vdupq_n_u32(0); 2])));
							v253 = bsl_r(v217, ceq_r(v251, R([vdupq_n_u32(0); 2])), v215);
							v256 = v253;
							break 'b27;
						} else {
							v256 = v215;
							break 'b27;
						}
					}
					v257 = v256;
					v258 = and_r(v150, v257);
					v259 = orr_r(v149, v258);
					v260 = bic_r(v150, v259);
					v261 = any(&v260);
					if v261 {
						'b35: {
							v263 = (((v178 as u64)) as *const u32).read_unaligned();
							v264 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v260, v87, v263);
							v266 = (((v264.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v267 = (v266 != 0u32);
							v268 = splat(if v267 { u32::MAX } else { 0 });
							v269 = and_r(v260, v268);
							v270 = v264.wrapping_add(360u64);
							v271 = (((base_on(&v269, (v270 as u64)) as u64)) as *const u32).read_unaligned();
							v274 = splat(if ((v267 & ((v271 == 0u32)))) { u32::MAX } else { 0 });
							v275 = and_r(v260, v274);
							v276 = any(&v275);
							if v276 {
								(v285, v286, v287, v288, v289, v290) = (v275, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v291 = any(&v285);
										if v291 {
											v299 = clt_r(v286, splat(8u32 as u32));
											v300 = and_r(v285, v299);
											v301 = any(&v300);
											if v301 {
												'b51: {
													v305 = add_r(splat(v174.wrapping_mul(8u32) as u32), v286);
													v307 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v310 = add_r(add_r(splat(v307 as u32), mul_r(splat(128u32 as u32), v305)), splat(8u32 as u32));
													v313 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v300, v310), 1);
													v315 = bsl_r(v300, cne_r(v313, splat(0u32 as u32)), v287);
													v317 = ceq_r(v315, R([vdupq_n_u32(0); 2]));
													v318 = and_r(v300, v317);
													v319 = bic_r(v300, v318);
													v320 = bic_r(v319, v259);
													v321 = any(&v320);
													if v321 {
														v324 = bsl_r(v320, splat(if true { u32::MAX } else { 0 }), v288);
														v325 = add_r(splat(5u32 as u32), v286);
														v329 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v320, v325), 4);
														v330 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v320, v87, v329);
														v332 = lda_u32(add64(v330, splat64(328u64 as u64)), v320);
														v334 = bsl_r(v320, ceq_r(v332, splat(810440018u32 as u32)), v289);
														v335 = v334;
														v336 = and_r(v320, v335);
														v338 = lda_u32(add64(v330, splat64(332u64 as u64)), v336);
														v340 = bsl_r(v336, add_r(v290, v338), v290);
														(v343, v344, v345) = (v324, v334, v340);
														break 'b51;
													} else {
														(v343, v344, v345) = (v288, v289, v290);
														break 'b51;
													}
												}
												v346 = bic_r(v300, v259);
												v347 = any(&v346);
												if v347 {
													v350 = bsl_r(v346, add_r(v286, splat(1u32 as u32)), v286);
													(v285, v286, v287, v288, v289, v290) = (v346, v350, v315, v343, v344, v345);
													continue 'l34;
												} else {
													(v293, v294) = (v345, v343);
													break 'b42;
												}
											} else {
												(v293, v294) = (v290, v288);
												break 'b42;
											}
										} else {
											(v293, v294) = (v290, v288);
											break 'b42;
										}
									}
									v295 = bic_r(v275, v259);
									v296 = any(&v295);
									if v296 {
										(v355, v356, v357, v358, v359, v360) = (v295, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v293);
										'l52: loop {
											'b65: {
												v361 = any(&v355);
												if v361 {
													v369 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v370 = bsl_r(v355, splat(v369 as u32), v357);
													v372 = clt_r(v356, v370);
													v373 = and_r(v355, v372);
													v374 = any(&v373);
													if v374 {
														'b82: {
															v377 = mul_r(splat(8u32 as u32), v356);
															v380 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v377, splat(4u32 as u32))));
															v383 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v373, v380), 1);
															v384 = bsl_r(v373, v383, v358);
															v385 = cne_r(v384, splat(4294967295u32 as u32));
															v386 = v385;
															v387 = and_r(v373, v386);
															v390 = and_r(v385, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v384.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v391 = v390;
															v392 = and_r(v373, v391);
															v393 = any(&v392);
															if v393 {
																v397 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v400 = add_r(add_r(splat(v397 as u32), mul_r(splat(128u32 as u32), v384)), splat(8u32 as u32));
																v403 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v392, v400), 1);
																v405 = bsl_r(v392, cne_r(v403, splat(0u32 as u32)), v390);
																v408 = v405;
																break 'b82;
															} else {
																v408 = v390;
																break 'b82;
															}
														}
														'b104: {
															v409 = v408;
															v410 = and_r(v373, v409);
															v411 = any(&v410);
															if v411 {
																v415 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v377, splat(2u32 as u32))));
																v418 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v410, v415), 1);
																v419 = bsl_r(v410, v418, v359);
																v420 = ib2023156da930aaa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v410, v87, v419);
																v422 = bsl_r(v410, add_r(v360, v420), v360);
																(v425, v426) = (v419, v422);
																break 'b104;
															} else {
																(v425, v426) = (v359, v360);
																break 'b104;
															}
														}
														v427 = bic_r(v373, v259);
														v428 = any(&v427);
														if v428 {
															v431 = bsl_r(v427, add_r(v356, splat(1u32 as u32)), v356);
															(v355, v356, v357, v358, v359, v360) = (v427, v431, v370, v384, v425, v426);
															continue 'l52;
														} else {
															v363 = v426;
															break 'b65;
														}
													} else {
														v363 = v360;
														break 'b65;
													}
												} else {
													v363 = v360;
													break 'b65;
												}
											}
											v364 = v294;
											v365 = and_r(v295, v364);
											v366 = any(&v365);
											if v366 {
												(v436, v437) = (v365, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v438 = any(&v436);
														if v438 {
															v450 = clt_r(v437, mul_r(splat(2u32 as u32), v363));
															v451 = and_r(v436, v450);
															v452 = any(&v451);
															if v452 {
																v456 = bsl_r(v451, mul_r(v437, splat(2u32 as u32)), v437);
																v457 = bic_r(v451, v259);
																(v436, v437) = (v457, v456);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v440 = bic_r(v365, v259);
													v442 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v437));
													v444 = add_r(add_r(v442, splat(4u32 as u32)), splat(160u32 as u32));
													v446 = (((base_on(&v440, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v460, v461, v462, v463, v464, v465, v466, v467) = (v440, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v444);
													'l119: loop {
														'b139: {
															v468 = any(&v460);
															if v468 {
																v475 = clt_r(v461, splat(v446 as u32));
																v476 = and_r(v460, v475);
																v477 = any(&v476);
																if v477 {
																	v481 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v483 = add_r(splat(v481 as u32), mul_r(splat(4u32 as u32), v461));
																	v486 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v483), 1);
																	v487 = bsl_r(v476, v486, v462);
																	v489 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v491 = add_r(splat(v489 as u32), mul_r(splat(4u32 as u32), v487));
																	v494 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v491), 1);
																	v495 = bsl_r(v476, v494, v463);
																	v496 = add_r(v495, splat(24u32 as u32));
																	v499 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v496), 1);
																	(v502, v503, v504, v505, v506, v507) = (v476, splat(1u32 as u32), v464, v465, v466, v467);
																	'l145: loop {
																		'b164: {
																			v508 = any(&v502);
																			if v508 {
																				v518 = clt_r(v503, v499);
																				v519 = and_r(v502, v518);
																				v520 = any(&v519);
																				if v520 {
																					'b187: {
																						v523 = (words2(v461)[first(&v519)] as u32);
																						v524 = (words2(v503)[first(&v519)] as u32);
																						v525 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v156, v165, v174, v523, v524);
																						if ((v525 == 0u32)) {
																							(v535, v536, v537, v538) = (v504, v505, v506, v507);
																							break 'b187;
																						} else {
																							v530 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v156, v165, v174, v523, v524, v525);
																							if ((!v530)) {
																								(v535, v536, v537, v538) = (v504, v505, v506, v507);
																								break 'b187;
																							} else {
																								if v520 {
																									v548 = (((v101.wrapping_add((((5u32.wrapping_add(((v525.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v549 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v87, v548);
																									v551 = (((v549.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v553 = bsl_r(v519, splat(if ((v551 == 810440018u32)) { u32::MAX } else { 0 }), v504);
																									v554 = v553;
																									v555 = and_r(v519, v554);
																									v556 = bic_r(v519, v554);
																									v558 = (((base_on(&v555, (v549.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v560 = bsl_r(v556, splat(0u32 as u32), bsl_r(v555, splat(v558 as u32), v505));
																									(v563, v564) = (v519, splat(16u32 as u32));
																									'l202: loop {
																										'b215: {
																											v565 = any(&v563);
																											if v565 {
																												v577 = clt_r(v564, mul_r(splat(2u32 as u32), v560));
																												v578 = and_r(v563, v577);
																												v579 = any(&v578);
																												if v579 {
																													v583 = bsl_r(v578, mul_r(v564, splat(2u32 as u32)), v564);
																													v584 = bic_r(v578, v259);
																													(v563, v564) = (v584, v583);
																													continue 'l202;
																												} else {
																													break 'b215;
																												}
																											} else {
																												break 'b215;
																											}
																										}
																										v567 = bic_r(v519, v259);
																										v569 = bsl_r(v567, add_r(v506, splat(1u32 as u32)), v506);
																										v573 = bsl_r(v567, add_r(v507, mul_r(splat(4u32 as u32), add_r(v564, v560))), v507);
																										(v535, v536, v537, v538) = (v553, v560, v569, v573);
																										break 'b187;
																									}
																								} else {
																									(v535, v536, v537, v538) = (v504, v505, v506, v507);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v539 = bic_r(v519, v259);
																					v540 = any(&v539);
																					if v540 {
																						v588 = bsl_r(v539, add_r(v503, splat(1u32 as u32)), v503);
																						(v502, v503, v504, v505, v506, v507) = (v539, v588, v535, v536, v537, v538);
																						continue 'l145;
																					} else {
																						(v510, v511, v512, v513) = (v535, v536, v537, v538);
																						break 'b164;
																					}
																				} else {
																					(v510, v511, v512, v513) = (v504, v505, v506, v507);
																					break 'b164;
																				}
																			} else {
																				(v510, v511, v512, v513) = (v504, v505, v506, v507);
																				break 'b164;
																			}
																		}
																		v514 = bic_r(v476, v259);
																		v515 = any(&v514);
																		if v515 {
																			v592 = bsl_r(v514, add_r(v461, splat(1u32 as u32)), v461);
																			(v460, v461, v462, v463, v464, v465, v466, v467) = (v514, v592, v487, v495, v510, v511, v512, v513);
																			continue 'l119;
																		} else {
																			(v470, v471) = (v512, v513);
																			break 'b139;
																		}
																	}
																} else {
																	(v470, v471) = (v466, v467);
																	break 'b139;
																}
															} else {
																(v470, v471) = (v466, v467);
																break 'b139;
															}
														}
														v472 = any(&v440);
														if v472 {
															'b165: {
																v596 = cgt_r(v470, splat(8u32 as u32));
																v597 = and_r(v440, v596);
																v598 = any(&v597);
																if v598 {
																	{ let a = [(v264.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v597); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v603 = v112.wrapping_add(360u64);
																	(((v603 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v606 = orr_r(v259, v597);
																	v609 = v606;
																	break 'b165;
																} else {
																	v609 = v259;
																	break 'b165;
																}
															}
															v610 = bic_r(v440, v609);
															v611 = any(&v610);
															if v611 {
																v614 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v610, v112, 15u32, cat_w(v471, R([vdupq_n_u32(0); 2])));
																v616 = ceq_r(v614, R([vdupq_n_u32(0); 2]));
																v617 = and_r(v610, v616);
																v618 = orr_r(v609, v617);
																v619 = bic_r(v610, v618);
																v620 = any(&v619);
																if v620 {
																	v623 = (((v181 as u64)) as *const u32).read_unaligned();
																	v624 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v619, v87, v623);
																	(v627, v628) = (v619, splat(0u32 as u32));
																	'l200: loop {
																		'b211: {
																			v629 = any(&v627);
																			if v629 {
																				v638 = clt_r(v628, v437);
																				v639 = and_r(v627, v638);
																				v640 = any(&v639);
																				if v640 {
																					v644 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v628));
																					{ let i = words2(v644); stj_u32(v639, splat(0u32 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v648 = bic_r(v639, v618);
																					v649 = any(&v648);
																					if v649 {
																						v653 = bsl_r(v648, add_r(v628, splat(1u32 as u32)), v628);
																						(v627, v628) = (v648, v653);
																						continue 'l200;
																					} else {
																						break 'b211;
																					}
																				} else {
																					break 'b211;
																				}
																			} else {
																				break 'b211;
																			}
																		}
																		(((v624.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v437)[last(&v619)] as u32));
																		{ let i = words2(v442); stj_u32(v619, v470, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v619, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v444);
																		'l218: loop {
																			'b225: {
																				v665 = any(&v656);
																				if v665 {
																					v669 = clt_r(v657, splat(v446 as u32));
																					v670 = and_r(v656, v669);
																					v671 = any(&v670);
																					if v671 {
																						v675 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v677 = add_r(splat(v675 as u32), mul_r(splat(4u32 as u32), v657));
																						v680 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v677), 1);
																						v681 = bsl_r(v670, v680, v658);
																						v683 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v685 = add_r(splat(v683 as u32), mul_r(splat(4u32 as u32), v681));
																						v688 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v685), 1);
																						v689 = bsl_r(v670, v688, v659);
																						v690 = add_r(v689, splat(24u32 as u32));
																						v693 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v690), 1);
																						(v696, v697, v698, v699, v700, v701, v702) = (v670, splat(1u32 as u32), v660, v661, v662, v663, v664);
																						'l226: loop {
																							'b233: {
																								v703 = any(&v696);
																								if v703 {
																									v714 = clt_r(v697, v693);
																									v715 = and_r(v696, v714);
																									v716 = any(&v715);
																									if v716 {
																										'b238: {
																											v719 = (words2(v657)[first(&v715)] as u32);
																											v720 = (words2(v697)[first(&v715)] as u32);
																											v721 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v156, v165, v174, v719, v720);
																											if ((v721 == 0u32)) {
																												(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																												break 'b238;
																											} else {
																												v726 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v156, v165, v174, v719, v720, v721);
																												if ((!v726)) {
																													(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																													break 'b238;
																												} else {
																													if v716 {
																														v739 = v721.wrapping_sub(1u32);
																														v740 = (v739 & 255u32);
																														v741 = bsl_r(v715, v442, v698);
																														v742 = add_r(v741, splat(4u32 as u32));
																														v744 = add_r(v742, mul_r(splat(20u32 as u32), v699));
																														v749 = (((v101.wrapping_add((((5u32.wrapping_add(v740) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v750 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v87, v749);
																														v752 = (((v750.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v754 = bsl_r(v715, splat(if ((v752 == 810440018u32)) { u32::MAX } else { 0 }), v700);
																														v755 = v754;
																														v756 = and_r(v715, v755);
																														v757 = bic_r(v715, v755);
																														v759 = (((base_on(&v756, (v750.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																														v761 = bsl_r(v757, splat(0u32 as u32), bsl_r(v756, splat(v759 as u32), v701));
																														(v764, v765) = (v715, splat(16u32 as u32));
																														'l245: loop {
																															'b250: {
																																v766 = any(&v764);
																																if v766 {
																																	v795 = clt_r(v765, mul_r(splat(2u32 as u32), v761));
																																	v796 = and_r(v764, v795);
																																	v797 = any(&v796);
																																	if v797 {
																																		v801 = bsl_r(v796, mul_r(v765, splat(2u32 as u32)), v765);
																																		v802 = bic_r(v796, v618);
																																		(v764, v765) = (v802, v801);
																																		continue 'l245;
																																	} else {
																																		break 'b250;
																																	}
																																} else {
																																	break 'b250;
																																}
																															}
																															v768 = bic_r(v715, v618);
																															v769 = add_r(v744, splat(0u32 as u32));
																															{ let i = words2(v769); stj_u32(v768, splat(v740 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v773 = add_r(v744, splat(4u32 as u32));
																															v775 = add64(splat64(v624 as u64), cat_w(v773, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v773); stj_u32(v768, splat(v739.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v778 = add_r(v744, splat(8u32 as u32));
																															{ let i = words2(v778); stj_u32(v768, v765, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v782 = add_r(v744, splat(12u32 as u32));
																															{ let i = words2(v782); stj_u32(v768, v702, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v786 = add_r(v744, splat(16u32 as u32));
																															v788 = add64(splat64(v624 as u64), cat_w(v786, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v786); stj_u32(v768, add_r(v702, mul_r(splat(4u32 as u32), v765)), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v805, v806) = (v768, splat(0u32 as u32));
																															'l251: loop {
																																'b256: {
																																	v807 = any(&v805);
																																	if v807 {
																																		v817 = clt_r(v806, v765);
																																		v818 = and_r(v805, v817);
																																		v819 = any(&v818);
																																		if v819 {
																																			v823 = add_r(v702, mul_r(splat(4u32 as u32), v806));
																																			{ let i = words2(v823); stj_u32(v818, splat(0u32 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v827 = bic_r(v818, v618);
																																			v828 = any(&v827);
																																			if v828 {
																																				v832 = bsl_r(v827, add_r(v806, splat(1u32 as u32)), v806);
																																				(v805, v806) = (v827, v832);
																																				continue 'l251;
																																			} else {
																																				break 'b256;
																																			}
																																		} else {
																																			break 'b256;
																																		}
																																	} else {
																																		break 'b256;
																																	}
																																}
																																v812 = bsl_r(v768, add_r(v702, mul_r(splat(4u32 as u32), add_r(v765, v761))), v702);
																																v814 = bsl_r(v768, add_r(v699, splat(1u32 as u32)), v699);
																																(v731, v732, v733, v734, v735) = (v741, v814, v754, v761, v812);
																																break 'b238;
																															}
																														}
																													} else {
																														(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																														break 'b238;
																													}
																												}
																											}
																										}
																										v736 = bic_r(v715, v618);
																										v737 = any(&v736);
																										if v737 {
																											v836 = bsl_r(v736, add_r(v697, splat(1u32 as u32)), v697);
																											(v696, v697, v698, v699, v700, v701, v702) = (v736, v836, v731, v732, v733, v734, v735);
																											continue 'l226;
																										} else {
																											(v705, v706, v707, v708, v709) = (v731, v732, v733, v734, v735);
																											break 'b233;
																										}
																									} else {
																										(v705, v706, v707, v708, v709) = (v698, v699, v700, v701, v702);
																										break 'b233;
																									}
																								} else {
																									(v705, v706, v707, v708, v709) = (v698, v699, v700, v701, v702);
																									break 'b233;
																								}
																							}
																							v710 = bic_r(v670, v618);
																							v711 = any(&v710);
																							if v711 {
																								v840 = bsl_r(v710, add_r(v657, splat(1u32 as u32)), v657);
																								(v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v710, v840, v681, v689, v705, v706, v707, v708, v709);
																								continue 'l218;
																							} else {
																								break 'b225;
																							}
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			if v620 {
																				(((v270 as u64)) as *mut u32).write_unaligned((words2(v437)[last(&v619)] as u32));
																				v281 = v618;
																				break 'b35;
																			} else {
																				v281 = v618;
																				break 'b35;
																			}
																		}
																	}
																} else {
																	v281 = v618;
																	break 'b35;
																}
															} else {
																v281 = v609;
																break 'b35;
															}
														} else {
															v281 = v259;
															break 'b35;
														}
													}
												}
											} else {
												v281 = v259;
												break 'b35;
											}
										}
									} else {
										v281 = v259;
										break 'b35;
									}
								}
							} else {
								v281 = v259;
								break 'b35;
							}
						}
						v282 = bic_r(v260, v281);
						v283 = any(&v282);
						if v283 {
							'b50: {
								if v283 {
									(v848, v849, v850) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l49: loop {
										(v856, v857, v858) = (v282, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v859 = any(&v856);
												if v859 {
													v870 = clt_r(v857, splat(v176 as u32));
													v871 = and_r(v856, v870);
													v872 = any(&v871);
													if v872 {
														'b84: {
															v875 = i609b8f4dc4d763c7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v857, v172, v174);
															v876 = cne_r(v875, splat(4294967295u32 as u32));
															v877 = v876;
															v878 = and_r(v871, v877);
															v879 = any(&v878);
															if v879 {
																v882 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v878, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v857, v172);
																v884 = bsl_r(v878, ceq_r(v882, splat(v848 as u32)), v876);
																v887 = v884;
																break 'b84;
															} else {
																v887 = v876;
																break 'b84;
															}
														}
														'b108: {
															v888 = v887;
															v889 = and_r(v871, v888);
															v890 = any(&v889);
															if v890 {
																v892 = (words2(v875)[first(&v889)] as u32);
																v893 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v889, v171, v892);
																v895 = bsl_r(v889, add_r(v858, splat(v893 as u32)), v858);
																v898 = v895;
																break 'b108;
															} else {
																v898 = v858;
																break 'b108;
															}
														}
														v899 = bic_r(v871, v281);
														v900 = any(&v899);
														if v900 {
															v903 = bsl_r(v899, add_r(v857, splat(1u32 as u32)), v857);
															(v856, v857, v858) = (v899, v903, v898);
															continue 'l53;
														} else {
															v861 = v898;
															break 'b68;
														}
													} else {
														v861 = v858;
														break 'b68;
													}
												} else {
													v861 = v858;
													break 'b68;
												}
											}
											'b86: {
												v863 = ceq_r(v861, splat(0u32 as u32));
												v864 = and_r(v282, v863);
												v865 = bic_r(v282, v864);
												v866 = bic_r(v865, v281);
												v867 = any(&v866);
												if v867 {
													v910 = (((v101.wrapping_add((((5u32.wrapping_add(v848) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v911 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, v87, v910);
													v912 = (words2(v861)[first(&v866)] as u32);
													v913 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, splat64(v911 as u64), v912);
													v915 = ceq_r(v913, splat(4294967295u32 as u32));
													v916 = and_r(v866, v915);
													v917 = bic_r(v866, v915);
													v919 = bsl_r(v917, v913, bsl_r(v916, splat(268435455u32 as u32), v849));
													(v925, v926, v927, v928) = (v866, splat(0u32 as u32), v919, v850);
													'l85: loop {
														v929 = any(&v925);
														if v929 {
															v932 = clt_r(v926, splat(v176 as u32));
															v933 = and_r(v925, v932);
															v934 = any(&v933);
															if v934 {
																'b132: {
																	v937 = i609b8f4dc4d763c7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v933, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v926, v172, v174);
																	v938 = ceq_r(v937, splat(4294967295u32 as u32));
																	v939 = v938;
																	v940 = bic_r(v933, v939);
																	v941 = any(&v940);
																	if v941 {
																		v944 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v940, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v926, v172);
																		v946 = bsl_r(v940, cne_r(v944, splat(v848 as u32)), v938);
																		v949 = v946;
																		break 'b132;
																	} else {
																		v949 = v938;
																		break 'b132;
																	}
																}
																'b148: {
																	v950 = v949;
																	v951 = bic_r(v933, v950);
																	v952 = any(&v951);
																	if v952 {
																		v954 = (words2(v937)[first(&v951)] as u32);
																		v955 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v951, v171, v954);
																		v957 = bsl_r(v951, splat(if ((v955 == 0u32)) { u32::MAX } else { 0 }), v949);
																		v960 = v957;
																		break 'b148;
																	} else {
																		v960 = v949;
																		break 'b148;
																	}
																}
																'b168: {
																	v961 = v960;
																	v962 = and_r(v933, v961);
																	v963 = bic_r(v933, v962);
																	v964 = bic_r(v963, v281);
																	v965 = any(&v964);
																	if v965 {
																		v970 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v937), splat(3u32 as u32))));
																		{ let i = words2(v970); stj_u32(v964, v927, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v975 = cne_r(v927, splat(268435455u32 as u32));
																		v976 = and_r(v964, v975);
																		v977 = any(&v976);
																		if v977 {
																			v985 = (words2(v937)[first(&v976)] as u32);
																			v986 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v171, v985);
																			v988 = bsl_r(v976, add_r(v927, splat(v986 as u32)), v927);
																			v989 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v171, v985);
																			v992 = bsl_w(v976, add64(v928, splat64(((v989 as u64)) as u64)), v928);
																			(v980, v981) = (v988, v992);
																			break 'b168;
																		} else {
																			(v980, v981) = (v927, v928);
																			break 'b168;
																		}
																	} else {
																		(v980, v981) = (v927, v928);
																		break 'b168;
																	}
																}
																v982 = bic_r(v933, v281);
																v983 = any(&v982);
																if v983 {
																	v996 = bsl_r(v982, add_r(v926, splat(1u32 as u32)), v926);
																	(v925, v926, v927, v928) = (v982, v996, v980, v981);
																	continue 'l85;
																} else {
																	(v922, v923) = (v919, v981);
																	break 'b86;
																}
															} else {
																(v922, v923) = (v919, v928);
																break 'b86;
															}
														} else {
															(v922, v923) = (v919, v928);
															break 'b86;
														}
													}
												} else {
													(v922, v923) = (v849, v850);
													break 'b86;
												}
											}
											if v283 {
												v999 = v848.wrapping_add(1u32);
												if v283 {
													if ((v999 < 8u32)) {
														(v848, v849, v850) = (v999, v922, v923);
														continue 'l49;
													} else {
														v852 = v923;
														break 'b50;
													}
												} else {
													v852 = v923;
													break 'b50;
												}
											} else {
												v852 = v923;
												break 'b50;
											}
										}
									}
								} else {
									v852 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v283 {
								(v1009, v1010, v1011, v1012, v1013) = (v282, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v214 as u32));
								'l62: loop {
									'b81: {
										v1014 = any(&v1009);
										if v1014 {
											v1019 = clt_r(v1010, splat(v176 as u32));
											v1020 = and_r(v1009, v1019);
											v1021 = any(&v1020);
											if v1021 {
												'b101: {
													v1024 = (words2(v1010)[first(&v1020)] as u32);
													v1025 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1020, v156, v165, v168, v1024, v172, v174);
													v1026 = (v1025 == 4294967295u32);
													if v1026 {
														v1034 = splat(if v1026 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v1030 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1020, v156, v165, v168, v1024, v172);
														v1032 = bsl_r(v1020, ceq_r(v1030, R([vdupq_n_u32(0); 2])), splat(if v1026 { u32::MAX } else { 0 }));
														v1034 = v1032;
														break 'b101;
													}
												}
												'b126: {
													v1035 = v1034;
													v1036 = and_r(v1020, v1035);
													v1037 = bic_r(v1020, v1036);
													v1038 = bic_r(v1037, v281);
													v1039 = any(&v1038);
													if v1039 {
														v1042 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1043 = bsl_r(v1038, splat(v1042 as u32), v1011);
														v1048 = bsl_r(v1038, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1043, v1010), splat(3u32 as u32)))), v1012);
														v1050 = add64(splat64(v168 as u64), cat_w(v1048, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1048); stj_u32(v1038, orr_r(splat(1610612736u32 as u32), v1013), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1054 = bsl_r(v1038, add_r(v1013, splat(1u32 as u32)), v1013);
														(v1057, v1058, v1059) = (v1043, v1048, v1054);
														break 'b126;
													} else {
														(v1057, v1058, v1059) = (v1011, v1012, v1013);
														break 'b126;
													}
												}
												v1060 = bic_r(v1020, v281);
												v1061 = any(&v1060);
												if v1061 {
													v1064 = bsl_r(v1060, add_r(v1010, splat(1u32 as u32)), v1010);
													(v1009, v1010, v1011, v1012, v1013) = (v1060, v1064, v1057, v1058, v1059);
													continue 'l62;
												} else {
													v1016 = v1059;
													break 'b81;
												}
											} else {
												v1016 = v1013;
												break 'b81;
											}
										} else {
											v1016 = v1013;
											break 'b81;
										}
									}
									if v283 {
										'b116: {
											(((v264.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1016)[last(&v282)] as u32));
											if v283 {
												(v1071, v1072, v1073, v1074, v1075) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v852);
												'l115: loop {
													(v1081, v1082, v1083) = (v282, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1084 = any(&v1081);
															if v1084 {
																v1095 = clt_r(v1082, splat(v176 as u32));
																v1096 = and_r(v1081, v1095);
																v1097 = any(&v1096);
																if v1097 {
																	'b159: {
																		v1100 = (words2(v1082)[first(&v1096)] as u32);
																		v1101 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1100, v172, v174);
																		v1102 = (v1101 == v1071);
																		if v1102 {
																			v1105 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1100, v172);
																			v1107 = bsl_r(v1096, ceq_r(v1105, R([vdupq_n_u32(0); 2])), splat(if v1102 { u32::MAX } else { 0 }));
																			v1110 = v1107;
																			break 'b159;
																		} else {
																			v1110 = splat(if v1102 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1111 = v1110;
																	v1112 = and_r(v1096, v1111);
																	v1114 = bsl_r(v1112, add_r(v1083, splat(1u32 as u32)), v1083);
																	v1115 = bic_r(v1096, v281);
																	v1116 = any(&v1115);
																	if v1116 {
																		v1119 = bsl_r(v1115, add_r(v1082, splat(1u32 as u32)), v1082);
																		(v1081, v1082, v1083) = (v1115, v1119, v1114);
																		continue 'l127;
																	} else {
																		v1086 = v1114;
																		break 'b144;
																	}
																} else {
																	v1086 = v1083;
																	break 'b144;
																}
															} else {
																v1086 = v1083;
																break 'b144;
															}
														}
														'b161: {
															v1088 = ceq_r(v1086, splat(0u32 as u32));
															v1089 = and_r(v282, v1088);
															v1090 = bic_r(v282, v1089);
															v1091 = bic_r(v1090, v281);
															v1092 = any(&v1091);
															if v1092 {
																v1126 = (((v101.wrapping_add((((5u32.wrapping_add(v1071) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, v87, v1126);
																v1128 = (words2(v1086)[first(&v1091)] as u32);
																v1129 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, splat64(v1127 as u64), v1128);
																v1131 = ceq_r(v1129, splat(4294967295u32 as u32));
																v1132 = and_r(v1091, v1131);
																v1133 = bic_r(v1091, v1131);
																v1135 = bsl_r(v1133, v1129, bsl_r(v1132, splat(268435455u32 as u32), v1072));
																(v1143, v1144, v1145, v1146, v1147, v1148) = (v1091, splat(0u32 as u32), v1073, v1074, v1135, v1075);
																'l160: loop {
																	v1149 = any(&v1143);
																	if v1149 {
																		v1152 = clt_r(v1144, splat(v176 as u32));
																		v1153 = and_r(v1143, v1152);
																		v1154 = any(&v1153);
																		if v1154 {
																			'b201: {
																				v1157 = (words2(v1144)[first(&v1153)] as u32);
																				v1158 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1153, v156, v165, v168, v1157, v172, v174);
																				v1159 = (v1158 != v1071);
																				if v1159 {
																					v1166 = splat(if v1159 { u32::MAX } else { 0 });
																					break 'b201;
																				} else {
																					v1163 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1153, v156, v165, v168, v1157, v172);
																					v1164 = bsl_r(v1153, v1163, splat(if v1159 { u32::MAX } else { 0 }));
																					v1166 = v1164;
																					break 'b201;
																				}
																			}
																			'b212: {
																				v1167 = v1166;
																				v1168 = and_r(v1153, v1167);
																				v1169 = bic_r(v1153, v1168);
																				v1170 = bic_r(v1169, v281);
																				v1171 = any(&v1170);
																				if v1171 {
																					v1174 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1175 = bsl_r(v1170, splat(v1174 as u32), v1145);
																					v1180 = bsl_r(v1170, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1175, v1144), splat(3u32 as u32)))), v1146);
																					v1182 = add64(splat64(v168 as u64), cat_w(v1180, R([vdupq_n_u32(0); 2])));
																					{ let i = words2(v1180); stj_u32(v1170, orr_r(splat(1610612736u32 as u32), v1147), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1186 = cne_r(v1147, splat(268435455u32 as u32));
																					v1187 = and_r(v1170, v1186);
																					v1189 = bsl_r(v1187, add_r(v1147, splat(1u32 as u32)), v1147);
																					v1191 = bsl_w(v1187, add64(v1148, splat64(1u64 as u64)), v1148);
																					(v1194, v1195, v1196, v1197) = (v1175, v1180, v1189, v1191);
																					break 'b212;
																				} else {
																					(v1194, v1195, v1196, v1197) = (v1145, v1146, v1147, v1148);
																					break 'b212;
																				}
																			}
																			v1198 = bic_r(v1153, v281);
																			v1199 = any(&v1198);
																			if v1199 {
																				v1202 = bsl_r(v1198, add_r(v1144, splat(1u32 as u32)), v1144);
																				(v1143, v1144, v1145, v1146, v1147, v1148) = (v1198, v1202, v1194, v1195, v1196, v1197);
																				continue 'l160;
																			} else {
																				(v1138, v1139, v1140, v1141) = (v1135, v1194, v1195, v1197);
																				break 'b161;
																			}
																		} else {
																			(v1138, v1139, v1140, v1141) = (v1135, v1145, v1146, v1148);
																			break 'b161;
																		}
																	} else {
																		(v1138, v1139, v1140, v1141) = (v1135, v1145, v1146, v1148);
																		break 'b161;
																	}
																}
															} else {
																(v1138, v1139, v1140, v1141) = (v1072, v1073, v1074, v1075);
																break 'b161;
															}
														}
														if v283 {
															v1205 = v1071.wrapping_add(1u32);
															if v283 {
																if ((v1205 < 8u32)) {
																	(v1071, v1072, v1073, v1074, v1075) = (v1205, v1138, v1139, v1140, v1141);
																	continue 'l115;
																} else {
																	v1077 = v1141;
																	break 'b116;
																}
															} else {
																v1077 = v1141;
																break 'b116;
															}
														} else {
															v1077 = v1141;
															break 'b116;
														}
													}
												}
											} else {
												v1077 = v852;
												break 'b116;
											}
										}
										if v283 {
											v1213 = v264.wrapping_add(344u64);
											v1214 = (((v1213 as u64)) as *const u64).read_unaligned();
											(((v1213 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1214 as u64), v1077))[last(&v282)] as u64));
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
		} else {
			return ;
		}
	}
}

/// `enc_cost`, called.
pub(super) unsafe fn iea6277fa7dac87cf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: bool) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	'b5: {
		v3 = k;
		v10 = (l64(a0)[first(&v3)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v3, v12);
		v14 = (l64(a1)[first(&v3)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = lda_u32(a0, v3);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = bic_r(v3, v23);
				v26 = lda_u64(add64(a0, splat64(48u64 as u64)), v24);
				v28 = lda_u64(add64(a0, splat64(56u64 as u64)), v24);
				v32 = add64(bsl_w(v24, mul64(splat64(8u64 as u64), add64(v26, v28)), splat64(0u64 as u64)), splat64(128u64 as u64));
				if a2 {
					v38 = lda_u32(a1, v3);
					v40 = ceq_r(v38, splat(0u32 as u32));
					v41 = bic_r(v3, v40);
					v43 = lda_u64(add64(a1, splat64(48u64 as u64)), v41);
					v45 = lda_u64(add64(a1, splat64(56u64 as u64)), v41);
					v49 = add64(bsl_w(v41, mul64(splat64(8u64 as u64), add64(v43, v45)), splat64(0u64 as u64)), splat64(128u64 as u64));
					v52 = v49;
					break 'b6;
				} else {
					v52 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v53 = add64(v32, v52);
			v36 = v53;
			break 'b5;
		} else {
			v34 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v10, v14, a2);
			v36 = splat64(v34 as u64);
			break 'b5;
		}
	}
	return v36;
}

