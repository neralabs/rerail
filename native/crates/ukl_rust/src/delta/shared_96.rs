//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_row`, called.
pub(super) unsafe fn ie8c3e05777a2a518(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `consolidate_xpasses_items`'s chunk of every lane.
pub(super) unsafe fn ie8d87330848a0f7a(cx: Cx) {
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
	i2ea90fb61c8a8415(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_utf8`, called.
pub(super) unsafe fn ie8ec2fb628c396a6(cx: Cx, k: R<2>, a0: R<2>, a1: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words2(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `state_first`, called.
pub(super) unsafe fn ie8f81696861404e5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v11: R<2>;
	v0 = k;
	v5 = fla(cx.fp as u64 + 6400, 352);
	v6 = fla(cx.fp as u64 + 17664, 352);
	i388a69717b2c65e4(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1, a2, a3);
	v8 = fla(cx.fp as u64 + 58880, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 58880), iota(0), 352), &v0, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v11 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v5);
	return v11;
}

/// `k0_relation`, called.
pub(super) unsafe fn ie8fd468321002e1e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a3)[first(&v0)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
				v28 = ceq_r(v26, splat(4294967295u32 as u32));
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					sta_u32(a3, v29, a1);
					(v39, v40) = (v29, 3u32);
					break 'b6;
				} else {
					(v39, v40) = (v5, v7);
					break 'b6;
				}
			}
			v41 = bic_r(v0, v39);
			v42 = any(&v41);
			if v42 {
				v44 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v41, a0, v26);
				sta_u64(a2, v41, v44);
				v46 = bsl_r(v41, splat(4294967295u32 as u32), splat(v40 as u32));
				v34 = v46;
				break 'b5;
			} else {
				v34 = splat(v40 as u32);
				break 'b5;
			}
		} else {
			v32 = icfb88b11b2768e7b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, v14, v19);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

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
pub(super) unsafe fn ie9231897ff83d605(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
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
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
					v31 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v11, a1, a2, true);
					v35 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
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
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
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
			v26 = i36572ed9f7e8a2e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `semi_key`, called.
pub(super) unsafe fn ie93a1085a1a7dd2e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a1)[first(&v2)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v2)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = ic7aa2a88e8060206(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
			v28 = v27;
			v29 = and_r(v2, v28);
			v30 = bic_r(v2, v29);
			v31 = any(&v30);
			if v31 {
				v37 = ic7aa2a88e8060206(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, a2, false, a3, a4);
				v38 = v37;
				v39 = bic_r(v30, v38);
				v41 = bsl_r(v30, bsl_r(v39, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
				v35 = v41;
				break 'b5;
			} else {
				v35 = splat((1i64 as i32) as u32);
				break 'b5;
			}
		} else {
			v33 = if653f1c45fd2bdc8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, v15, a2, a3, v20);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `wv_run_walk`, called.
pub(super) unsafe fn ie93eef5b26d16f5e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: u32, a6: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v69: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v80: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v145: bool;
	let mut v132: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v147: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v234: bool;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v224: R<2>;
	let mut v248: R<2>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: R<4>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	'b3: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v38 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v38.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v46 == 0u32)) {
			v69 = splat(a6 as u32);
			break 'b3;
		} else {
			v50 = a0.wrapping_add(208u64);
			v51 = (cx.fp as u64 + 18944);
			{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v51 as u64) as *mut u8, 48); }
			v53 = (((v51 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 18968);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(v55 as u32), a2);
			v60 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v4, v56), 4);
			v61 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, v60);
			v62 = i265f997f70e6a56f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v4, v42, a1);
			v64 = 328u32.wrapping_add(4u32.wrapping_mul(v46));
			v67 = (((v40.wrapping_add(((v64 as u64))) as u64)) as *const u32).read_unaligned();
			(v71, v72, v73, v74, v75, v76, v77) = (v4, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
			'l4: loop {
				'b9: {
					v78 = any(&v71);
					if v78 {
						v87 = clt_r(v72, splat(v67 as u32));
						v90 = and_r(v87, ceq_r(v73, splat(4294967295u32 as u32)));
						v91 = and_r(v71, v90);
						v92 = any(&v91);
						if v92 {
							'b14: {
								v95 = bsl_r(v91, splat(v64 as u32), v74);
								v96 = add_r(v95, splat(4u32 as u32));
								v97 = mul_r(splat(5u32 as u32), v72);
								v100 = add_r(v96, mul_r(splat(4u32 as u32), add_r(v97, splat(0u32 as u32))));
								v103 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v91, v100), 1);
								v104 = bsl_r(v91, v103, v75);
								v105 = ceq_r(v104, a2);
								v106 = v105;
								v107 = and_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v111 = bsl_r(v107, splat(v64 as u32), v76);
									v112 = add_r(v111, splat(4u32 as u32));
									v115 = add_r(v112, mul_r(splat(4u32 as u32), add_r(v97, splat(1u32 as u32))));
									v118 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v107, v115), 1);
									v119 = bsl_r(v107, v118, v77);
									v121 = bsl_r(v107, ceq_r(v119, v62), v105);
									(v124, v125, v126) = (v121, v111, v119);
									break 'b14;
								} else {
									(v124, v125, v126) = (v105, v76, v77);
									break 'b14;
								}
							}
							v127 = v124;
							v128 = and_r(v91, v127);
							v129 = bsl_r(v128, v72, v73);
							if v92 {
								v132 = bsl_r(v91, add_r(v72, splat(1u32 as u32)), v72);
								(v71, v72, v73, v74, v75, v76, v77) = (v91, v132, v129, v95, v104, v125, v126);
								continue 'l4;
							} else {
								v80 = v129;
								break 'b9;
							}
						} else {
							v80 = v73;
							break 'b9;
						}
					} else {
						v80 = v73;
						break 'b9;
					}
				}
				v82 = ceq_r(v80, splat(4294967295u32 as u32));
				v83 = and_r(v4, v82);
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v137 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v140, v141, v142, v143, v144) = (v84, splat(0u32 as u32), splat(v13 as u32), v137, splat(v13 as u32));
					'l15: loop {
						'b22: {
							v145 = any(&v140);
							if v145 {
								v181 = add_r(a1, splat(8u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v140, v181), 1);
								v185 = bsl_r(v140, v184, v142);
								v187 = clt_r(v141, v185);
								v188 = and_r(v140, v187);
								v189 = any(&v188);
								if v189 {
									'b26: {
										v195 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v141.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v196 = and_r(v188, v195);
										v197 = any(&v196);
										if v197 {
											v204 = bsl_r(v196, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v141)))), v144);
											v205 = if13a4137733075d7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v196, a0, v204);
											v206 = v205;
											v210 = bsl_r(v196, mul_r(eor_r(v143, (lo::<2, 4>(v206))), splat(2246822519u32 as u32)), v143);
											v215 = bsl_r(v196, mul_r(eor_r(v210, (lo::<2, 4>(shr64(v206, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v143);
											(v218, v219) = (v215, v204);
											break 'b26;
										} else {
											(v218, v219) = (v143, v144);
											break 'b26;
										}
									}
									v220 = bic_r(v188, v83);
									v221 = any(&v220);
									if v221 {
										v224 = bsl_r(v220, add_r(v141, splat(1u32 as u32)), v141);
										(v140, v141, v142, v143, v144) = (v220, v224, v185, v218, v219);
										continue 'l15;
									} else {
										v147 = v218;
										break 'b22;
									}
								} else {
									v147 = v143;
									break 'b22;
								}
							} else {
								v147 = v143;
								break 'b22;
							}
						}
						v149 = eor_r(v147, R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v151 = lda_u32(add64(v61, splat64(344u64 as u64)), v84);
						v152 = sub_r(v151, splat(1u32 as u32));
						v153 = v64.wrapping_add(4u32);
						v154 = mul_r(splat(5u32 as u32), v80);
						v157 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(4u32 as u32))));
						v160 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v157), 1);
						v163 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(3u32 as u32))));
						v166 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v163), 1);
						v169 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(2u32 as u32))));
						v172 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v169), 1);
						v176 = add_r(v166, mul_r(splat(4u32 as u32), and_r(v149, sub_r(v172, splat(1u32 as u32)))));
						v179 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v176), 1);
						(v227, v228, v229, v230, v231, v232, v233) = (v84, v179, splat(v35 as u32), v83, splat(if v36 { u32::MAX } else { 0 }), splat(a6 as u32), splat(a6 as u32));
						'l25: loop {
							'b33: {
								v234 = any(&v227);
								if v234 {
									v243 = cne_r(v228, splat(0u32 as u32));
									v244 = and_r(v227, v243);
									v245 = any(&v244);
									if v245 {
										'b38: {
											v248 = sub_r(v228, splat(1u32 as u32));
											v250 = lda_u64(add64(v61, splat64(600u64 as u64)), v244);
											v251 = mul_r(splat(4u32 as u32), v248);
											v256 = lda_u32(add64(v61, add64(v250, cat_w(v251, R([vdupq_n_u32(0); 2])))), v244);
											v257 = bsl_r(v244, v256, v229);
											v259 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v257.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v260 = and_r(v244, v259);
											v261 = bic_r(v244, v260);
											v262 = bic_r(v261, v230);
											v263 = any(&v262);
											if v263 {
												'b39: {
													v266 = fla(cx.fp as u64 + 13312, 48);
													cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v50 as u64); 8], &v262, 48);
													v268 = fla(cx.fp as u64 + 13356, 48);
													v269 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
													v270 = ceq_r(v269, splat(4u32 as u32));
													v271 = v270;
													v272 = and_r(v262, v271);
													v273 = fla(cx.fp as u64 + 13348, 48);
													v274 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
													v277 = bsl_r(v262, and_r(v270, ceq_r(v274, splat(1u32 as u32))), v231);
													v278 = v277;
													v279 = and_r(v262, v278);
													v280 = any(&v279);
													if v280 {
														v290 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v279, v61, v248, v152);
														v293 = bsl_r(v279, ge64s(v290, splat64(((v44 as i64)) as u64)), v277);
														v296 = v293;
														break 'b39;
													} else {
														v296 = v277;
														break 'b39;
													}
												}
												v297 = v296;
												v298 = and_r(v262, v297);
												v299 = orr_r(v260, v298);
												v300 = bic_r(v262, v299);
												v301 = bic_r(v300, v230);
												v302 = any(&v301);
												if v302 {
													v304 = ifac6ac7863d895c3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v301, splat64(a0 as u64), a1, v61, v248);
													v306 = ceq_r(v304, R([vdupq_n_u32(0); 2]));
													v307 = and_r(v301, v306);
													v308 = orr_r(v299, v307);
													v309 = bic_r(v301, v308);
													v310 = bic_r(v309, v230);
													v311 = any(&v310);
													if v311 {
														v315 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v310, splat64(a0 as u64), a1, orr_r(v248, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), splat(a5 as u32), v232);
														v316 = bsl_r(v310, v315, v232);
														if a3 {
															v319 = bsl_r(v310, v315, v233);
															v320 = orr_r(v230, v310);
															(v283, v284, v285, v286) = (v320, v277, v316, v319);
															break 'b38;
														} else {
															(v283, v284, v285, v286) = (v230, v277, v316, v233);
															break 'b38;
														}
													} else {
														(v283, v284, v285, v286) = (v230, v277, v232, v233);
														break 'b38;
													}
												} else {
													(v283, v284, v285, v286) = (v230, v277, v232, v233);
													break 'b38;
												}
											} else {
												(v283, v284, v285, v286) = (v230, v231, v232, v233);
												break 'b38;
											}
										}
										v287 = bic_r(v244, v283);
										v288 = any(&v287);
										if v288 {
											v323 = add_r(v160, v251);
											v326 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v287, v323), 1);
											v327 = bsl_r(v287, v326, v228);
											(v227, v228, v229, v230, v231, v232, v233) = (v287, v327, v257, v283, v284, v285, v286);
											continue 'l25;
										} else {
											(v236, v237, v238) = (v283, v285, v286);
											break 'b33;
										}
									} else {
										(v236, v237, v238) = (v230, v232, v233);
										break 'b33;
									}
								} else {
									(v236, v237, v238) = (v230, v232, v233);
									break 'b33;
								}
							}
							v239 = bic_r(v84, v236);
							v240 = bsl_r(v239, v237, v238);
							v69 = v240;
							break 'b3;
						}
					}
				} else {
					v69 = splat(a6 as u32);
					break 'b3;
				}
			}
		}
	}
	return v69;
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

/// `ch_arg`, called.
pub(super) unsafe fn ie96487ae778c52d6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v45: R<4>;
	let mut v48: u32;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla(cx.fp as u64 + 7936, 352);
					v34 = lda_u32(v21, v26);
					v35 = fla(cx.fp as u64 + 19200, 352);
					v36 = (l64(a0)[first(&v26)] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words2(v34)[first(&v26)] as u32);
						i1ff1b83c7ffdf7ab(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v26, 352);
						break 'b8;
					} else {
						v48 = (words2(v34)[first(&v26)] as u32);
						iab05b64c81e4b8dc(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v26, 352);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v26, 352);
				v54 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v69, a0, v73, v57, splat(2u32 as u32));
									v75 = eq64(v74, a3);
									v76 = v75;
									v77 = and_r(v69, v76);
									v78 = any(&v77);
									if v78 {
										v81 = lda_u32(v21, v77);
										v82 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v77, a0, v81, v57, splat(3u32 as u32));
										v84 = bsl_r(v77, eq64(v82, a4), v75);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v75;
										break 'b17;
									}
								}
								'b20: {
									v88 = v87;
									v89 = and_r(v69, v88);
									v90 = any(&v89);
									if v90 {
										v92 = lda_u32(v21, v89);
										v93 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v89, a0, v92, v57, splat(4u32 as u32));
										v96 = bsl_r(v89, eq64(v93, cat_w(a5, R([vdupq_n_u32(0); 2]))), v87);
										v99 = v96;
										break 'b20;
									} else {
										v99 = v87;
										break 'b20;
									}
								}
								'b23: {
									v100 = v99;
									v101 = and_r(v69, v100);
									v102 = any(&v101);
									if v102 {
										v104 = lda_u32(v21, v101);
										v105 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v101, a0, v104, v57, splat(5u32 as u32));
										v107 = bsl_r(v101, (lo::<2, 4>(v105)), v58);
										v108 = orr_r(v59, v101);
										(v111, v112) = (v108, v107);
										break 'b23;
									} else {
										(v111, v112) = (v59, v58);
										break 'b23;
									}
								}
								v113 = bic_r(v69, v111);
								v114 = any(&v113);
								if v114 {
									v116 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v113, v33);
									v117 = bsl_r(v113, v116, v57);
									(v56, v57, v58, v59) = (v113, v117, v112, v111);
									continue 'l9;
								} else {
									(v62, v63) = (v111, v112);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i8cc68bfd4d371070(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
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

/// `wv_flips`, called.
pub(super) unsafe fn ie98ee3fd5760a3f1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v55: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = i48f54a5c368a384f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = i48f54a5c368a384f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `wv_live`, called.
pub(super) unsafe fn ie991a6cf3a581597(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	'b5: {
		v2 = k;
		v19 = cle_r(a1, splat(1u32 as u32));
		v20 = and_r(v2, v19);
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v25 = ceq_r(a1, splat(2u32 as u32));
				v26 = and_r(v21, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v32 = i780b44dd83e59cea(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v26, a0, a2);
						v36 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v32, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
						v37 = v36;
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v47 = i500b000170e4a880(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v38, a0, a2);
							v49 = bsl_r(v38, cne_r(v47, splat(4294967295u32 as u32)), v36);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v36;
							break 'b9;
						}
					}
					v53 = bsl_r(v26, v52, splat(if true { u32::MAX } else { 0 }));
					v54 = orr_r(v20, v26);
					(v42, v43) = (v54, v53);
					break 'b8;
				} else {
					(v42, v43) = (v20, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v44 = bic_r(v21, v42);
			v45 = any(&v44);
			if v45 {
				'b16: {
					v57 = ceq_r(a1, splat(3u32 as u32));
					v58 = and_r(v44, v57);
					v59 = any(&v58);
					if v59 {
						'b17: {
							v62 = id367a54eecc70a72(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v58, a0, a2);
							v63 = v62;
							v64 = and_r(v58, v63);
							v65 = any(&v64);
							if v65 {
								v73 = i500b000170e4a880(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v64, a0, a2);
								v75 = bsl_r(v64, cne_r(v73, splat(4294967295u32 as u32)), v62);
								v78 = v75;
								break 'b17;
							} else {
								v78 = v62;
								break 'b17;
							}
						}
						v79 = bsl_r(v58, v78, v43);
						v80 = orr_r(v42, v58);
						(v68, v69) = (v80, v79);
						break 'b16;
					} else {
						(v68, v69) = (v42, v43);
						break 'b16;
					}
				}
				v70 = bic_r(v44, v68);
				v71 = any(&v70);
				if v71 {
					'b22: {
						v83 = ceq_r(a1, splat(4u32 as u32));
						v84 = and_r(v70, v83);
						v85 = any(&v84);
						if v85 {
							v89 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v91 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
							v94 = ld_u32((0u64.wrapping_add((v89 as u64))) as *const u8, ix_on(v84, v91), 1);
							v96 = bsl_r(v84, cne_r(v94, splat(0u32 as u32)), v69);
							v97 = orr_r(v68, v84);
							(v100, v101) = (v97, v96);
							break 'b22;
						} else {
							(v100, v101) = (v68, v69);
							break 'b22;
						}
					}
					v102 = bic_r(v70, v100);
					v103 = any(&v102);
					if v103 {
						'b29: {
							v106 = ceq_r(a1, splat(5u32 as u32));
							v107 = and_r(v102, v106);
							v108 = any(&v107);
							if v108 {
								'b30: {
									v111 = fla(cx.fp as u64 + 768, 8);
									{ let i = words2(iota(0)); stj_u64(v107, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v113 = i62cbd9a07101435b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v107, splat64(a0 as u64), a2, v111);
									v114 = v113;
									v115 = bic_r(v107, v114);
									v116 = any(&v115);
									if v116 {
										v125 = fla(cx.fp as u64 + 1024, 24);
										v126 = ib5a161e7a839d431(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, splat64(a0 as u64), a2, v125);
										v127 = bsl_r(v115, v126, v113);
										v130 = v127;
										break 'b30;
									} else {
										v130 = v113;
										break 'b30;
									}
								}
								v131 = bsl_r(v107, v130, v101);
								v132 = orr_r(v100, v107);
								(v119, v120) = (v132, v131);
								break 'b29;
							} else {
								(v119, v120) = (v100, v101);
								break 'b29;
							}
						}
						v121 = bic_r(v102, v119);
						v123 = bsl_r(v121, ceq_r(a2, splat(0u32 as u32)), v120);
						v30 = v123;
						break 'b5;
					} else {
						v30 = v101;
						break 'b5;
					}
				} else {
					v30 = v69;
					break 'b5;
				}
			} else {
				v30 = v43;
				break 'b5;
			}
		} else {
			v30 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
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

/// `house_hash`'s chunk of every lane.
pub(super) unsafe fn ie99f2cbaa8d4df1b(cx: Cx) {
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
	i1049ccfca49ec8be(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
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

/// `wv_run_walk`, called.
pub(super) unsafe fn ie9be15603996beea(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: u32, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v69: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v80: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v145: bool;
	let mut v132: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v147: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v234: bool;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v224: R<2>;
	let mut v248: R<2>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: R<4>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	'b3: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v38 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v38.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v46 == 0u32)) {
			v69 = a6;
			break 'b3;
		} else {
			v50 = a0.wrapping_add(208u64);
			v51 = (cx.fp as u64 + 18944);
			{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v51 as u64) as *mut u8, 48); }
			v53 = (((v51 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 18968);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(v55 as u32), a2);
			v60 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v4, v56), 4);
			v61 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, v60);
			v62 = i265f997f70e6a56f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v4, v42, a1);
			v64 = 328u32.wrapping_add(4u32.wrapping_mul(v46));
			v67 = (((v40.wrapping_add(((v64 as u64))) as u64)) as *const u32).read_unaligned();
			(v71, v72, v73, v74, v75, v76, v77) = (v4, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
			'l4: loop {
				'b9: {
					v78 = any(&v71);
					if v78 {
						v87 = clt_r(v72, splat(v67 as u32));
						v90 = and_r(v87, ceq_r(v73, splat(4294967295u32 as u32)));
						v91 = and_r(v71, v90);
						v92 = any(&v91);
						if v92 {
							'b14: {
								v95 = bsl_r(v91, splat(v64 as u32), v74);
								v96 = add_r(v95, splat(4u32 as u32));
								v97 = mul_r(splat(5u32 as u32), v72);
								v100 = add_r(v96, mul_r(splat(4u32 as u32), add_r(v97, splat(0u32 as u32))));
								v103 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v91, v100), 1);
								v104 = bsl_r(v91, v103, v75);
								v105 = ceq_r(v104, a2);
								v106 = v105;
								v107 = and_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v111 = bsl_r(v107, splat(v64 as u32), v76);
									v112 = add_r(v111, splat(4u32 as u32));
									v115 = add_r(v112, mul_r(splat(4u32 as u32), add_r(v97, splat(1u32 as u32))));
									v118 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v107, v115), 1);
									v119 = bsl_r(v107, v118, v77);
									v121 = bsl_r(v107, ceq_r(v119, v62), v105);
									(v124, v125, v126) = (v121, v111, v119);
									break 'b14;
								} else {
									(v124, v125, v126) = (v105, v76, v77);
									break 'b14;
								}
							}
							v127 = v124;
							v128 = and_r(v91, v127);
							v129 = bsl_r(v128, v72, v73);
							if v92 {
								v132 = bsl_r(v91, add_r(v72, splat(1u32 as u32)), v72);
								(v71, v72, v73, v74, v75, v76, v77) = (v91, v132, v129, v95, v104, v125, v126);
								continue 'l4;
							} else {
								v80 = v129;
								break 'b9;
							}
						} else {
							v80 = v73;
							break 'b9;
						}
					} else {
						v80 = v73;
						break 'b9;
					}
				}
				v82 = ceq_r(v80, splat(4294967295u32 as u32));
				v83 = and_r(v4, v82);
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v137 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v140, v141, v142, v143, v144) = (v84, splat(0u32 as u32), splat(v13 as u32), v137, splat(v13 as u32));
					'l15: loop {
						'b22: {
							v145 = any(&v140);
							if v145 {
								v181 = add_r(a1, splat(8u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v140, v181), 1);
								v185 = bsl_r(v140, v184, v142);
								v187 = clt_r(v141, v185);
								v188 = and_r(v140, v187);
								v189 = any(&v188);
								if v189 {
									'b26: {
										v195 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v141.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v196 = and_r(v188, v195);
										v197 = any(&v196);
										if v197 {
											v204 = bsl_r(v196, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v141)))), v144);
											v205 = if13a4137733075d7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v196, a0, v204);
											v206 = v205;
											v210 = bsl_r(v196, mul_r(eor_r(v143, (lo::<2, 4>(v206))), splat(2246822519u32 as u32)), v143);
											v215 = bsl_r(v196, mul_r(eor_r(v210, (lo::<2, 4>(shr64(v206, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v143);
											(v218, v219) = (v215, v204);
											break 'b26;
										} else {
											(v218, v219) = (v143, v144);
											break 'b26;
										}
									}
									v220 = bic_r(v188, v83);
									v221 = any(&v220);
									if v221 {
										v224 = bsl_r(v220, add_r(v141, splat(1u32 as u32)), v141);
										(v140, v141, v142, v143, v144) = (v220, v224, v185, v218, v219);
										continue 'l15;
									} else {
										v147 = v218;
										break 'b22;
									}
								} else {
									v147 = v143;
									break 'b22;
								}
							} else {
								v147 = v143;
								break 'b22;
							}
						}
						v149 = eor_r(v147, R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v151 = lda_u32(add64(v61, splat64(344u64 as u64)), v84);
						v152 = sub_r(v151, splat(1u32 as u32));
						v153 = v64.wrapping_add(4u32);
						v154 = mul_r(splat(5u32 as u32), v80);
						v157 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(4u32 as u32))));
						v160 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v157), 1);
						v163 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(3u32 as u32))));
						v166 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v163), 1);
						v169 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(2u32 as u32))));
						v172 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v169), 1);
						v176 = add_r(v166, mul_r(splat(4u32 as u32), and_r(v149, sub_r(v172, splat(1u32 as u32)))));
						v179 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v176), 1);
						(v227, v228, v229, v230, v231, v232, v233) = (v84, v179, splat(v35 as u32), v83, splat(if v36 { u32::MAX } else { 0 }), a6, a6);
						'l25: loop {
							'b33: {
								v234 = any(&v227);
								if v234 {
									v243 = cne_r(v228, splat(0u32 as u32));
									v244 = and_r(v227, v243);
									v245 = any(&v244);
									if v245 {
										'b38: {
											v248 = sub_r(v228, splat(1u32 as u32));
											v250 = lda_u64(add64(v61, splat64(600u64 as u64)), v244);
											v251 = mul_r(splat(4u32 as u32), v248);
											v256 = lda_u32(add64(v61, add64(v250, cat_w(v251, R([vdupq_n_u32(0); 2])))), v244);
											v257 = bsl_r(v244, v256, v229);
											v259 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v257.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v260 = and_r(v244, v259);
											v261 = bic_r(v244, v260);
											v262 = bic_r(v261, v230);
											v263 = any(&v262);
											if v263 {
												'b39: {
													v266 = fla(cx.fp as u64 + 13312, 48);
													cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v50 as u64); 8], &v262, 48);
													v268 = fla(cx.fp as u64 + 13356, 48);
													v269 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
													v270 = ceq_r(v269, splat(4u32 as u32));
													v271 = v270;
													v272 = and_r(v262, v271);
													v273 = fla(cx.fp as u64 + 13348, 48);
													v274 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
													v277 = bsl_r(v262, and_r(v270, ceq_r(v274, splat(1u32 as u32))), v231);
													v278 = v277;
													v279 = and_r(v262, v278);
													v280 = any(&v279);
													if v280 {
														v290 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v279, v61, v248, v152);
														v293 = bsl_r(v279, ge64s(v290, splat64(((v44 as i64)) as u64)), v277);
														v296 = v293;
														break 'b39;
													} else {
														v296 = v277;
														break 'b39;
													}
												}
												v297 = v296;
												v298 = and_r(v262, v297);
												v299 = orr_r(v260, v298);
												v300 = bic_r(v262, v299);
												v301 = bic_r(v300, v230);
												v302 = any(&v301);
												if v302 {
													v304 = ifac6ac7863d895c3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v301, splat64(a0 as u64), a1, v61, v248);
													v306 = ceq_r(v304, R([vdupq_n_u32(0); 2]));
													v307 = and_r(v301, v306);
													v308 = orr_r(v299, v307);
													v309 = bic_r(v301, v308);
													v310 = bic_r(v309, v230);
													v311 = any(&v310);
													if v311 {
														v315 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v310, splat64(a0 as u64), a1, orr_r(v248, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), splat(a5 as u32), v232);
														v316 = bsl_r(v310, v315, v232);
														if a3 {
															v319 = bsl_r(v310, v315, v233);
															v320 = orr_r(v230, v310);
															(v283, v284, v285, v286) = (v320, v277, v316, v319);
															break 'b38;
														} else {
															(v283, v284, v285, v286) = (v230, v277, v316, v233);
															break 'b38;
														}
													} else {
														(v283, v284, v285, v286) = (v230, v277, v232, v233);
														break 'b38;
													}
												} else {
													(v283, v284, v285, v286) = (v230, v277, v232, v233);
													break 'b38;
												}
											} else {
												(v283, v284, v285, v286) = (v230, v231, v232, v233);
												break 'b38;
											}
										}
										v287 = bic_r(v244, v283);
										v288 = any(&v287);
										if v288 {
											v323 = add_r(v160, v251);
											v326 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v287, v323), 1);
											v327 = bsl_r(v287, v326, v228);
											(v227, v228, v229, v230, v231, v232, v233) = (v287, v327, v257, v283, v284, v285, v286);
											continue 'l25;
										} else {
											(v236, v237, v238) = (v283, v285, v286);
											break 'b33;
										}
									} else {
										(v236, v237, v238) = (v230, v232, v233);
										break 'b33;
									}
								} else {
									(v236, v237, v238) = (v230, v232, v233);
									break 'b33;
								}
							}
							v239 = bic_r(v84, v236);
							v240 = bsl_r(v239, v237, v238);
							v69 = v240;
							break 'b3;
						}
					}
				} else {
					v69 = a6;
					break 'b3;
				}
			}
		}
	}
	return v69;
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

/// `merge_xpasses_inner`, called.
pub(super) unsafe fn ie9f25f3841930f33(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: u32;
	let mut v217: bool;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v232: R<4>;
	let mut v236: R<4>;
	let mut v239: R<4>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<4>;
	let mut v257: u64;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: bool;
	let mut v270: R<4>;
	let mut v274: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v281: R<4>;
	let mut v285: R<4>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 100352);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 102912, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v99, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 37632, 104);
				v143 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 83456, 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 40960, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v172 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v99);
				v176 = lda_u32(add64(v170, splat64(24u64 as u64)), v99);
				v178 = clt_r(v176, v174);
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, splat(0u32 as u32), v174);
				v182 = clt_r(v80, v180);
				v183 = and_r(v99, v182);
				v184 = bic_r(v99, v182);
				v185 = any(&v183);
				if v185 {
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v183, 64);
					v188 = fla(cx.fp as u64 + 85504, 16);
					v189 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v183, v189, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v191 = fla(cx.fp as u64 + 85512, 16);
					v192 = fla(cx.fp as u64 + 83480, 64);
					v193 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v183, v193, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v195 = fla(cx.fp as u64 + 85516, 16);
					v196 = fla(cx.fp as u64 + 83500, 64);
					v197 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v183, v197, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v199 = fla(cx.fp as u64 + 86016, 16);
					cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v183, 16);
					v201 = fla(cx.fp as u64 + 44544, 16);
					cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v183, 16);
					v203 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v204 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v205 = fla(cx.fp as u64 + 33296, 64);
					v206 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
					v207 = fla(cx.fp as u64 + 33300, 64);
					v208 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v183, 64);
					v210 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v212 = lda_u32(add64(v210, splat64(0u64 as u64)), v183);
					v213 = (((cx.fp as u64 + 33296).wrapping_add(first(&v183) as u64 * 64)) as *const u32).read_unaligned();
					i2d5bd1a203fa3da2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v183, v201, v203, 24u32, v204, v213, v208, v212, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v217 = any(&v184);
			if v217 {
				'b24: {
					v219 = fla(cx.fp as u64 + 54016, 472);
					v220 = (l64(v111)[first(&v184)] as u64);
					v222 = eq64(v111, splat64(v220 as u64));
					v223 = bic_r(v184, v222);
					v225 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
					v226 = bic_r(v184, v225);
					v227 = orr_r(v223, v226);
					v228 = any(&v227);
					if v228 {
						ib845d93f09488f9d(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111, splat64(v140 as u64));
						v232 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v184, 472);
						break 'b24;
					} else {
						i893f1b1fb5a7da85(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220, v140);
						v236 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v184, 472);
						break 'b24;
					}
				}
				'b27: {
					v239 = fla(cx.fp as u64 + 45056, 280);
					v240 = (l64(v141)[first(&v184)] as u64);
					v242 = eq64(v141, splat64(v240 as u64));
					v243 = bic_r(v184, v242);
					v244 = (l64(v219)[first(&v184)] as u64);
					v246 = eq64(v219, splat64(v244 as u64));
					v247 = bic_r(v184, v246);
					v248 = orr_r(v243, v247);
					v249 = orr_r(v248, v226);
					v250 = any(&v249);
					if v250 {
						id50502d03de48862(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v141, v219, splat64(v140 as u64));
						v253 = fla(cx.fp as u64 + 111104, 280);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v184, 280);
						break 'b27;
					} else {
						i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v240, v244, v140);
						v257 = (cx.fp as u64 + 111104);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v257 as u64); 8], &v184, 280);
						break 'b27;
					}
				}
				'b30: {
					v260 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v261 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
					v262 = fla(cx.fp as u64 + 37656, 104);
					v263 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v264 = fla(cx.fp as u64 + 37660, 104);
					v265 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v266 = fla(cx.fp as u64 + 69120, 216);
					v267 = any(&v223);
					if v267 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111);
						v270 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b30;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220);
						v274 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b30;
					}
				}
				'b33: {
					v277 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
					v278 = fla(cx.fp as u64 + 76032, 216);
					if v267 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111);
						v281 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b33;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220);
						v285 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b33;
					}
				}
				v289 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v290 = add_r(v277, v289);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v184, 64);
				v292 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v294 = lda_u32(add64(v292, splat64(4u64 as u64)), v184);
				v295 = mul_r(v290, v294);
				i1a80e4d6cfa26a57(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v239, v260, 32u32, v261, v263, v265, v295, sub_r(v80, v180));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_scan`'s chunk of every lane.
pub(super) unsafe fn iea2ccf6fd62b7757(cx: Cx) {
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
	i89d59f5587862063(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_seed_open_inner`, called.
pub(super) unsafe fn iea2cd89851ba0f77(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v18: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v178: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v184: u64;
	let mut v186: u32;
	let mut v215: bool;
	let mut v191: u32;
	let mut v222: u32;
	let mut v223: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v198: u32;
	let mut v207: u32;
	v18 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64 + 7936);
	v67 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64 + 39424);
	{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v67 as u64) as *mut u8, 176); }
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v66 as u64) as *mut u8, 176); }
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v18, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v18, v111);
		v113 = bic_r(v18, v112);
		v114 = any(&v113);
		if v114 {
			'b15: {
				v126 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v113, v66, v126);
				v129 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v129 != 0u32)) {
					'b16: {
						(((v127.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v127.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v127.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
						v143 = v127.wrapping_add(352u64);
						v145 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						if ((v145 != 0u32)) {
							v178 = 1u32;
							break 'b16;
						} else {
							v178 = 0u32;
							break 'b16;
						}
					}
					'b23: {
						(((v143 as u64)) as *mut u32).write_unaligned(v178);
						(((v127.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v127.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v184 = v127.wrapping_add(364u64);
						v186 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v186 == 1u32)) {
							v191 = 0u32;
							break 'b23;
						} else {
							v191 = 1u32;
							break 'b23;
						}
					}
					(((v184 as u64)) as *mut u32).write_unaligned(v191);
					(((v127.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v127.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					if v114 {
						v198 = 0u32;
						'l28: loop {
							(((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v198)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v114 {
								v207 = v198.wrapping_add(1u32);
								if v114 {
									if ((v207 < 16u32)) {
										v198 = v207;
										continue 'l28;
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
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			}
			v150 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v113, v66, v150);
			v153 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v155 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v113, v66, v155);
			v158 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v113, v66, v158);
			v160 = i09604e20e3a09635(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v113, v151, v156, v127, v159, v153);
			v162 = (((v151.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v163 = 4u32.wrapping_add(v162);
			v168 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v113, v91, 2u32, splat64(((384u32.wrapping_add(4u32.wrapping_mul(v163).wrapping_mul(v160)) as u64)) as u64));
			v170 = ceq_r(v168, R([vdupq_n_u32(0); 2]));
			v171 = and_r(v113, v170);
			v172 = orr_r(v112, v171);
			v173 = bic_r(v113, v172);
			v174 = any(&v173);
			if v174 {
				v215 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v173, v91, 4u32, 384u64);
				if ((!v215)) {
					return ;
				} else {
					if v174 {
						v222 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v173, v66, v222);
						v225 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v226 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v173, v66, v225);
						(((v223.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v160);
						(((v223.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v163);
						(((v226.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v226.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v163);
						return ;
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

