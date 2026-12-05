//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i194fae97c8661042(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v21: i64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v21 = 0i64;
		v24 = (l64(a0)[first(&v1) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = and_r(a1, splat(255u32 as u32));
				v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v33 = add64(a0, splat64(176u64 as u64));
				v34 = lda_u64(v33, v1);
				v35 = add64(a0, splat64(192u64 as u64));
				v36 = lda_u64(v35, v1);
				v37 = lda_u64(v35, v1);
				v38 = add64(a0, splat64(200u64 as u64));
				v39 = lda_u32(v38, v1);
				v41 = lda_u32(add64(v37, splat64(324u64 as u64)), v1);
				v48 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, v39), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v49 = i675235bcc561f8c1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v34, v48, v30);
				v50 = add64(a0, splat64(184u64 as u64));
				v51 = lda_u64(v50, v1);
				v52 = lda_u64(v33, v1);
				v56 = lda_u32(add64(v52, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
				v57 = i1d72faa53618a710(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v51, v56);
				v58 = lda_u64(v33, v1);
				v60 = cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v62 = lda_u32(add64(v58, v60), v1);
				v66 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v1, v66);
				v68 = bic_r(v1, v66);
				v69 = any(&v67);
				if v69 {
					v75 = lda_u64(v50, v67);
					v77 = i84d8b44f11017cc8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v67, v75, add64(a0, splat64(208u64 as u64)), v57);
					v80 = v77;
					break 'b6;
				} else {
					v80 = splat(v6 as u32);
					break 'b6;
				}
			}
			'b9: {
				v81 = bsl_r(v68, splat(4294967295u32 as u32), v80);
				v83 = cne_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v1, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = fla((cx.fp as u64).wrapping_add(16896), 48);
					cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v87), &v84, 48);
					v90 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
					v91 = fla((cx.fp as u64).wrapping_add(16920), 48);
					v92 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
					v97 = lda_u32(add64(v90, mul64(cat_w(add_r(v92, v81), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v84);
					v98 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v84, a0, v97);
					v99 = lda_u64(v35, v84);
					v100 = lda_u64(v35, v84);
					v101 = lda_u32(v38, v84);
					v102 = add_r(splat(4u32 as u32), v30);
					v104 = lda_u32(add64(v100, splat64(324u64 as u64)), v84);
					v111 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, v101), v102))), R([vdupq_n_u32(0); 1]))), v84);
					v112 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v84, v98, v111, v32);
					(v115, v116) = (v84, v112);
					break 'b9;
				} else {
					(v115, v116) = (v4, splat64(v21 as u64));
					break 'b9;
				}
			}
			v117 = bic_r(v1, v115);
			v118 = any(&v117);
			if v118 {
				'b14: {
					v120 = lda_u64(v35, v117);
					v121 = lda_u64(v35, v117);
					v122 = lda_u32(v38, v117);
					v124 = lda_u32(add64(v121, splat64(324u64 as u64)), v117);
					v131 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v117);
					v132 = v131;
					v133 = lda_u64(v33, v117);
					v135 = lda_u32(add64(v133, v60), v117);
					v138 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v139 = v138;
					v140 = and_r(v117, v139);
					v141 = any(&v140);
					if v141 {
						v144 = lda_u64(v33, v140);
						v146 = lda_u32(add64(v144, v60), v140);
						v150 = bsl_r(v140, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v138);
						v153 = v150;
						break 'b14;
					} else {
						v153 = v138;
						break 'b14;
					}
				}
				'b17: {
					v154 = v153;
					v155 = and_r(v117, v154);
					v157 = bsl_r(v155, sub_r(R([vdupq_n_u32(0); 1]), v132), v132);
					v158 = lda_u64(v35, v117);
					v159 = lda_u64(v35, v117);
					v160 = lda_u32(v38, v117);
					v161 = add_r(splat(4u32 as u32), v30);
					v163 = lda_u32(add64(v159, splat64(324u64 as u64)), v117);
					v170 = lda_u32(add64(v158, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v163, v160), v161))), R([vdupq_n_u32(0); 1]))), v117);
					v171 = lda_u64(v50, v117);
					v172 = add64(a0, splat64(208u64 as u64));
					v173 = ia67468fa9d80331c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v117, v171, v172, v57);
					v175 = cne_r(and_r(v170, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v175, cne_r(v173, splat(4294967295u32 as u32)));
					v179 = and_r(v117, v178);
					v180 = any(&v179);
					if v180 {
						v182 = ie0e4e5e42d0dfc8a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v179, a0, v172, v173, v170, v32);
						v183 = bsl_w(v179, v182, v116);
						v184 = orr_r(v115, v179);
						(v187, v188) = (v184, v183);
						break 'b17;
					} else {
						(v187, v188) = (v115, v116);
						break 'b17;
					}
				}
				v189 = bic_r(v117, v187);
				v190 = any(&v189);
				if v190 {
					v192 = lda_u64(v33, v189);
					v194 = lda_u32(add64(v192, v60), v189);
					v197 = i04b30acab39e1da2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v57, and_r(R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v157);
					v198 = lda_u64(v50, v189);
					v199 = id8b975f14b474177(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v198, v57, v197, v170, v32);
					v200 = bsl_w(v189, v199, v188);
					v73 = v200;
					break 'b5;
				} else {
					v73 = v188;
					break 'b5;
				}
			} else {
				v73 = v116;
				break 'b5;
			}
		} else {
			v71 = ica7a4019d4865d60(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1975393486ca56c5(cx: Cx) {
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
	i923ec11645560da0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `desc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1989f9e95840fcda(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19911ec3e11af0d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19a03591de349840(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<1>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v120: R<1>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i5340ab61083355c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i5340ab61083355c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				iede1d64caa3529e4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v88, v99, v95, 8u32);
				ic957bdc685004f76(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						iede1d64caa3529e4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						ic957bdc685004f76(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19b78bdb25f989aa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i1e4fe43e9dbcebaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19c1c80271b546e5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i02be270ee5a4d931(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19ccb37b177b4252(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v135: u64;
	let mut v136: bool;
	let mut v139: bool;
	let mut v142: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					if v131 {
						v135 = (((v127.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v136 = (v135 == v128);
						v139 = v136;
						break 'b15;
					} else {
						v139 = v131;
						break 'b15;
					}
				}
				'b18: {
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v142 = v127.wrapping_add(344u64);
					v143 = splat(if v139 { u32::MAX } else { 0 });
					v144 = bic_r(v121, v143);
					v146 = (words1(bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32)))[first(&v121) & 7] as u32);
					(((v142 as u64)) as *mut u64).write_unaligned(((v146 as u64)));
					v150 = splat(if ((!v139)) { u32::MAX } else { 0 });
					v151 = and_r(v121, v150);
					v152 = any(&v151);
					if v152 {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a0a0d277da17bd8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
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

/// `i128_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a111d37fadb92e9(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) {
	let mut v5: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v5 = k;
	v8 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v9 = a1;
	v10 = mul64(v8, v9);
	v11 = { let w0 = l64(v8); let w1 = l64(v9); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v13 = lt64s(a1, splat64((0i64 as i64) as u64));
	v14 = bic_r(v5, v13);
	v16 = sub64(v11, bsl_w(v14, splat64(0u64 as u64), v8));
	v17 = fla((cx.fp as u64).wrapping_add(1024), 16);
	v18 = shr64(v10, (16u64 as u32) % 64);
	{ let i = words1(iota(0)); stj_u64(v5, orr_r(v18, shl64(v16, (48u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(1024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(1032), 16);
	{ let i = words1(iota(0)); stj_u64(v5, sar64(v16, ((16i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(1032)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v26 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v5, 16);
	return ;
}

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a1735c3841dfade(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	v0 = k;
	v7 = 0u32;
	v16 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v0, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v34 = any(&v21);
		if v34 {
			v37 = clt_r(v22, v19);
			v38 = and_r(v21, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v42 = bsl_r(v38, v16, v23);
					v43 = add_r(v42, splat(4u32 as u32));
					v44 = mul_r(splat(5u32 as u32), v22);
					v47 = add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(0u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v24);
					v53 = cne_r(v51, a2);
					v54 = and_r(v38, v53);
					v55 = bic_r(v38, v54);
					v56 = any(&v55);
					if v56 {
						v59 = bsl_r(v55, v16, v25);
						v60 = add_r(v59, splat(4u32 as u32));
						v63 = add_r(v60, mul_r(splat(4u32 as u32), add_r(v44, splat(1u32 as u32))));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v63), 1);
						v67 = bsl_r(v55, v66, v26);
						v68 = bsl_r(v55, v16, v27);
						v69 = add_r(v68, splat(4u32 as u32));
						v72 = add_r(v69, mul_r(splat(4u32 as u32), add_r(v44, splat(2u32 as u32))));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v72), 1);
						v76 = bsl_r(v55, v75, v28);
						v77 = bsl_r(v55, v16, v29);
						v78 = add_r(v77, splat(4u32 as u32));
						v81 = add_r(v78, mul_r(splat(4u32 as u32), add_r(v44, splat(3u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
						v85 = bsl_r(v55, v84, v30);
						v86 = i7eb3e04f5e9024aa(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v55, a3, a4, a2, v67);
						v91 = add_r(v85, mul_r(splat(4u32 as u32), and_r(and_r(v86, sub_r(v76, splat(1u32 as u32))), splat(536870911u32 as u32))));
						v93 = add64(splat64(a0 as u64), cat_w(v91, R([vdupq_n_u32(0); 1])));
						v95 = { let a = at(0u64.wrapping_add((a0 as u64)), v91, 1); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v55); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v96 = bsl_r(v55, v95, v31);
						v97 = bsl_r(v55, v16, v32);
						v98 = add_r(v97, splat(4u32 as u32));
						v101 = add_r(v98, mul_r(splat(4u32 as u32), add_r(v44, splat(4u32 as u32))));
						v104 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v101), 1);
						v105 = bsl_r(v55, v104, v33);
						v107 = add_r(v105, mul_r(splat(4u32 as u32), a4));
						{ let i = words1(v107); stj_u32(v55, v96, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v59, v67, v68, v76, v77, v85, v96, v97, v105);
						break 'b8;
					} else {
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v25, v26, v27, v28, v29, v30, v31, v32, v33);
						break 'b8;
					}
				}
				if v39 {
					v124 = bsl_r(v38, add_r(v22, splat(1u32 as u32)), v22);
					(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v38, v124, v42, v51, v113, v114, v115, v116, v117, v118, v119, v120, v121);
					continue 'l1;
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

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a41acb0bb477b3c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v86: u32;
	let mut v119: u32;
	let mut v122: i64;
	let mut v125: i32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: i64;
	let mut v138: i32;
	let mut v142: u32;
	let mut v143: u32;
	let mut v145: i64;
	let mut v148: i32;
	let mut v152: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v277: R<1>;
	let mut v103: u32;
	let mut v111: u32;
	let mut v162: u32;
	let mut v165: i64;
	let mut v168: i32;
	let mut v173: u32;
	let mut v174: bool;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v306: R<1>;
	let mut v307: u64;
	let mut v308: u64;
	let mut v310: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v322: u64;
	let mut v324: u64;
	let mut v326: R<1>;
	let mut v328: u32;
	let mut v329: u32;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v341: u32;
	let mut v342: u64;
	let mut v344: u64;
	let mut v347: R<1>;
	let mut v348: u32;
	let mut v351: bool;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v353: R<1>;
	let mut v357: R<1>;
	let mut v355: R<1>;
	let mut v376: u64;
	let mut v377: u64;
	let mut v379: u64;
	let mut v380: u32;
	let mut v381: u64;
	let mut v382: u32;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v405: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: u32;
	let mut v422: R<1>;
	let mut v423: u32;
	let mut v424: u64;
	let mut v426: u64;
	let mut v429: u32;
	let mut v430: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: bool;
	let mut v243: u32;
	let mut v358: u32;
	let mut v434: u64;
	let mut v435: i64;
	let mut v436: i64;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v361: R<1>;
	let mut v365: R<1>;
	let mut v363: R<1>;
	let mut v440: i64;
	let mut v441: u64;
	let mut v442: i64;
	let mut v509: bool;
	let mut v824: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: u64;
	let mut v846: u64;
	let mut v847: u32;
	let mut v848: R<1>;
	let mut v852: R<1>;
	let mut v853: u32;
	let mut v854: u64;
	let mut v856: u64;
	let mut v858: u64;
	let mut v860: u64;
	let mut v862: u64;
	let mut v864: u64;
	let mut v866: u64;
	let mut v868: u64;
	let mut v870: u32;
	let mut v871: u32;
	let mut v872: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v366: u32;
	let mut v367: u32;
	let mut v368: u32;
	let mut v369: u32;
	let mut v370: bool;
	let mut v448: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v455: u64;
	let mut v458: u64;
	let mut v460: u64;
	let mut v463: u32;
	let mut v464: u32;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v473: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v479: u64;
	let mut v481: u64;
	let mut v483: u64;
	let mut v485: u64;
	let mut v487: u32;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v791: u32;
	let mut v792: u32;
	let mut v793: u32;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v827: u32;
	let mut v879: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v881: bool;
	let mut v234: u32;
	let mut v373: R<1>;
	let mut v511: R<2>;
	let mut v521: R<2>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v515: u64;
	let mut v516: u64;
	let mut v519: R<2>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v889: R<1>;
	let mut v891: u32;
	let mut v895: R<1>;
	let mut v896: u32;
	let mut v904: u64;
	let mut v906: u32;
	let mut v907: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v810: u32;
	let mut v811: u32;
	let mut v812: u32;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v818: R<1>;
	let mut v949: R<1>;
	let mut v911: R<1>;
	let mut v526: bool;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v952: u32;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v918: u64;
	let mut v919: u32;
	let mut v920: u64;
	let mut v921: u32;
	let mut v928: R<1>;
	let mut v929: u32;
	let mut v937: u64;
	let mut v939: u32;
	let mut v940: u32;
	let mut v941: bool;
	let mut v945: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v563: R<2>;
	let mut v565: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v676: u32;
	let mut v677: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v582: bool;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v690: u64;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: u32;
	let mut v697: u32;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v713: u64;
	let mut v716: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v653: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v727: u32;
	let mut v728: u32;
	let mut v735: R<1>;
	let mut v736: u32;
	let mut v744: u64;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v604: u32;
	let mut v605: u32;
	let mut v612: R<1>;
	let mut v613: u32;
	let mut v614: u64;
	let mut v615: u32;
	let mut v616: u32;
	let mut v619: u64;
	let mut v622: u64;
	let mut v626: u32;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<2>;
	let mut v593: R<1>;
	let mut v656: u32;
	let mut v753: bool;
	let mut v754: u64;
	let mut v755: u64;
	let mut v630: R<2>;
	let mut v640: R<2>;
	let mut v632: u64;
	let mut v633: u64;
	let mut v634: u64;
	let mut v635: u64;
	let mut v638: R<2>;
	let mut v761: R<1>;
	let mut v762: u32;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: u32;
	let mut v779: R<1>;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v649: R<1>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				'b10: {
					v76 = any(&v9);
					if v76 {
						v86 = 0u32;
						'l9: loop {
							v87 = (cx.fp as u64).wrapping_add(12544);
							i7c20a8a9ffc253d6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v86);
							v89 = (cx.fp as u64).wrapping_add(62464);
							core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
							v91 = (cx.fp as u64).wrapping_add(57344);
							core::ptr::copy((v50 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
							v93 = (cx.fp as u64).wrapping_add(57392);
							v94 = (((v93 as u64)) as *const u32).read_unaligned();
							ib7084175c27c6367(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32)));
							if v76 {
								v103 = v86.wrapping_add(1u32);
								if v76 {
									if ((v103 < 2u32)) {
										v86 = v103;
										continue 'l9;
									} else {
										break 'b10;
									}
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						}
					} else {
						break 'b10;
					}
				}
				if v76 {
					v111 = v75.wrapping_add(1u32);
					if v76 {
						if ((v111 < v55)) {
							v75 = v111;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v57 == 2u32)) {
		v119 = v80.wrapping_add(8u32);
		v122 = (((v119 & ((!3u32)))) as i64);
		v125 = (((a1.wrapping_add(((v119 as u64))) as u64)) as *const i32).read_unaligned();
		v129 = (v122.wrapping_add((((v125 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v155, v156, v157, v158, v159) = (v9, 0u32, v19, v19, v20);
			'l19: loop {
				'b38: {
					v162 = v129.wrapping_add(v156.wrapping_mul(24u32)).wrapping_add(16u32);
					v165 = (((v162 & ((!7u32)))) as i64);
					v168 = (((base_on(&v155, (a1.wrapping_add(((v162 as u64))) as u64)) as u64)) as *const i32).read_unaligned();
					v173 = if any(&v155) { ((v165.wrapping_add((((v168 as i64)).wrapping_mul((8i64 as i64)))) as u32)) } else { v157 };
					v174 = any(&v155);
					if v174 {
						if ((0u32 < v61)) {
							(v178, v179, v180, v181) = (v155, 0u32, v158, v159);
							'l45: loop {
								'b66: {
									v183 = v173.wrapping_add(v179.wrapping_mul(64u32));
									v184 = (cx.fp as u64).wrapping_add(57344);
									if any(&v178) { core::ptr::copy((v50 as u64) as *const u8, (v184 as u64) as *mut u8, 104); }
									v186 = (cx.fp as u64).wrapping_add(57384);
									v187 = (((base_on(&v178, (v186 as u64)) as u64)) as *const u32).read_unaligned();
									v188 = (cx.fp as u64).wrapping_add(57440);
									v189 = (((base_on(&v178, (v188 as u64)) as u64)) as *const u32).read_unaligned();
									v196 = if any(&v178) { v187.wrapping_add(v156.wrapping_mul(v189).wrapping_add(v179).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)) } else { v180 };
									v197 = (cx.fp as u64).wrapping_add(67840);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v178, v51, v196);
									v199 = (cx.fp as u64).wrapping_add(76288);
									if any(&v178) { core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 88); }
									v201 = (cx.fp as u64).wrapping_add(59904);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v178, v197, 4294967295u32);
									v203 = (cx.fp as u64).wrapping_add(88064);
									if any(&v178) { core::ptr::copy((v203 as u64) as *const u8, (v201 as u64) as *mut u8, 248); }
									v205 = (cx.fp as u64).wrapping_add(57856);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v178, v201);
									v207 = (cx.fp as u64).wrapping_add(85504);
									if any(&v178) { core::ptr::copy((v207 as u64) as *const u8, (v205 as u64) as *mut u8, 64); }
									v209 = (cx.fp as u64).wrapping_add(70656);
									if any(&v178) { core::ptr::copy((v205 as u64) as *const u8, (v209 as u64) as *mut u8, 64); }
									v211 = (cx.fp as u64).wrapping_add(13312);
									if any(&v178) { core::ptr::copy((v209 as u64) as *const u8, (v211 as u64) as *mut u8, 64); }
									v213 = i2b5ccfe5ebd4543f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v178, a1, v50, v183, v211, 0u32, v156, 0u32, v179, a2);
									if ((!v213)) {
										v226 = orr_r(v181, v178);
										v229 = v226;
										break 'b66;
									} else {
										v229 = v181;
										break 'b66;
									}
								}
								v230 = bic_r(v178, v229);
								v231 = any(&v230);
								if v231 {
									v234 = if any(&v230) { v179.wrapping_add(1u32) } else { v179 };
									if v231 {
										if ((v234 < v61)) {
											(v178, v179, v180, v181) = (v230, v234, v196, v229);
											continue 'l45;
										} else {
											(v216, v217) = (v229, v196);
											break 'b38;
										}
									} else {
										(v216, v217) = (v229, v196);
										break 'b38;
									}
								} else {
									(v216, v217) = (v229, v196);
									break 'b38;
								}
							}
						} else {
							(v216, v217) = (v159, v158);
							break 'b38;
						}
					} else {
						(v216, v217) = (v159, v158);
						break 'b38;
					}
				}
				v218 = bic_r(v155, v216);
				v219 = any(&v218);
				if v219 {
					v243 = if any(&v218) { v156.wrapping_add(1u32) } else { v156 };
					if v219 {
						if ((v243 < v59)) {
							(v155, v156, v157, v158, v159) = (v218, v243, v173, v217, v216);
							continue 'l19;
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
		'b21: {
			v132 = v80.wrapping_add(32u32);
			v133 = (!7u32);
			v135 = (((v132 & v133)) as i64);
			v138 = (((a1.wrapping_add(((v132 as u64))) as u64)) as *const i32).read_unaligned();
			v142 = (v135.wrapping_add((((v138 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v143 = v80.wrapping_add(40u32);
			v145 = (((v143 & v133)) as i64);
			v148 = (((a1.wrapping_add(((v143 as u64))) as u64)) as *const i32).read_unaligned();
			v152 = (v145.wrapping_add((((v148 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l20: loop {
					'b51: {
						v274 = add_r(splat(v142 as u32), mul_r(v252, splat(136u32 as u32)));
						if ((v57 == 3u32)) {
							'b48: {
								v306 = add_r(splat(v55 as u32), v252);
								v307 = (cx.fp as u64).wrapping_add(13568);
								v308 = (cx.fp as u64).wrapping_add(57344);
								if any(&v251) { core::ptr::copy((v50 as u64) as *const u8, (v308 as u64) as *mut u8, 104); }
								v310 = (cx.fp as u64).wrapping_add(57384);
								v311 = (((base_on(&v251, (v310 as u64)) as u64)) as *const u32).read_unaligned();
								v312 = (cx.fp as u64).wrapping_add(57440);
								v313 = (((base_on(&v251, (v312 as u64)) as u64)) as *const u32).read_unaligned();
								v320 = bsl_r(v251, add_r(splat(v311 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v313 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
								v321 = (words1(v320)[first(&v251) & 7] as u32);
								v322 = (cx.fp as u64).wrapping_add(17664);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v51, v321);
								v324 = (cx.fp as u64).wrapping_add(60928);
								if any(&v251) { core::ptr::copy((v324 as u64) as *const u8, (v322 as u64) as *mut u8, 88); }
								v326 = add_r(splat(v59 as u32), v306);
								if any(&v251) { core::ptr::copy((v50 as u64) as *const u8, (v308 as u64) as *mut u8, 104); }
								v328 = (((base_on(&v251, (v310 as u64)) as u64)) as *const u32).read_unaligned();
								v329 = (((base_on(&v251, (v312 as u64)) as u64)) as *const u32).read_unaligned();
								v336 = bsl_r(v251, add_r(splat(v328 as u32), mul_r(add_r(mul_r(add_r(mul_r(v326, splat(v329 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v254);
								v337 = (words1(v336)[first(&v251) & 7] as u32);
								v341 = (((base_on(&v251, (v51.wrapping_add(((v337.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v342 = (cx.fp as u64).wrapping_add(15616);
								ibc705b100530e008(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v322, v341);
								v344 = (cx.fp as u64).wrapping_add(80896);
								if any(&v251) { core::ptr::copy((v344 as u64) as *const u8, (v342 as u64) as *mut u8, 64); }
								if any(&v251) { core::ptr::copy((v342 as u64) as *const u8, (v307 as u64) as *mut u8, 64); }
								v347 = add_r(v274, splat(8u32 as u32));
								v348 = (((base_on(&v251, (v307 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v348 == 5u32)) {
									v353 = bsl_r(v251, splat(2u32 as u32), v255);
									v357 = v353;
									break 'b48;
								} else {
									v355 = bsl_r(v251, splat(0u32 as u32), v255);
									v357 = v355;
									break 'b48;
								}
							}
							'b69: {
								v358 = (((base_on(&v251, (v307 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v358 == 5u32)) {
									v361 = bsl_r(v251, v306, v256);
									v365 = v361;
									break 'b69;
								} else {
									v363 = bsl_r(v251, splat(0u32 as u32), v256);
									v365 = v363;
									break 'b69;
								}
							}
							v366 = (words1(v347)[first(&v251) & 7] as u32);
							v367 = (words1(v357)[first(&v251) & 7] as u32);
							v368 = (words1(v252)[first(&v251) & 7] as u32);
							v369 = (words1(v365)[first(&v251) & 7] as u32);
							v370 = i2b5ccfe5ebd4543f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, a1, v50, v366, v307, v367, v368, v369, 0u32, a2);
							if ((!v370)) {
								v373 = orr_r(v257, v251);
								(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v373, v320, v336, v357, v365, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
								break 'b51;
							} else {
								(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v257, v320, v336, v357, v365, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
								break 'b51;
							}
						} else {
							v351 = any(&v251);
							if v351 {
								'b62: {
									v376 = (cx.fp as u64).wrapping_add(13312);
									v377 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
									v379 = (cx.fp as u64).wrapping_add(57384);
									v380 = (((v379 as u64)) as *const u32).read_unaligned();
									v381 = (cx.fp as u64).wrapping_add(57440);
									v382 = (((v381 as u64)) as *const u32).read_unaligned();
									v389 = bsl_r(v251, add_r(splat(v380 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v382 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v258);
									v390 = (words1(v389)[first(&v251) & 7] as u32);
									v391 = (cx.fp as u64).wrapping_add(67840);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v251, v51, v390);
									v393 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v393 as u64) as *const u8, (v391 as u64) as *mut u8, 88);
									v395 = (cx.fp as u64).wrapping_add(59904);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v251, v391, 4294967295u32);
									v397 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v397 as u64) as *const u8, (v395 as u64) as *mut u8, 248);
									v399 = (cx.fp as u64).wrapping_add(57856);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v251, v395);
									v401 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v401 as u64) as *const u8, (v399 as u64) as *mut u8, 64);
									v403 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v399 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
									v405 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v403 as u64) as *const u8, (v405 as u64) as *mut u8, 64);
									core::ptr::copy((v405 as u64) as *const u8, (v376 as u64) as *mut u8, 64);
									v408 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v376 as u64) as *const u8, (v408 as u64) as *mut u8, 64);
									v410 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v376 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
									v412 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
									v414 = (((v379 as u64)) as *const u32).read_unaligned();
									v415 = (((v381 as u64)) as *const u32).read_unaligned();
									v422 = bsl_r(v251, add_r(splat(v414 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v415 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v259);
									v423 = (words1(v422)[first(&v251) & 7] as u32);
									v424 = (cx.fp as u64).wrapping_add(25344);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v51, v423);
									v426 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v426 as u64) as *const u8, (v424 as u64) as *mut u8, 88);
									core::ptr::copy((v424 as u64) as *const u8, (v412 as u64) as *mut u8, 88);
									v429 = (words1(v252)[first(&v251) & 7] as u32);
									v430 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v49, v59, v429);
									if ((v63 > 16u32)) {
										v434 = (cx.fp as u64).wrapping_add(22536);
										v435 = (((v434 as u64)) as *const i64).read_unaligned();
										v436 = (((v412 as u64)) as *const i64).read_unaligned();
										if ((v435 >= v436)) {
											v440 = (((v434 as u64)) as *const i64).read_unaligned();
											v441 = (v440 as u64);
											v442 = (((v412 as u64)) as *const i64).read_unaligned();
											if ((v441.wrapping_sub(((v442 as u64))) >= 262144u64)) {
												'b93: {
													v448 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v448 as u64) as *mut u8, 0, 12);
													(((v448 as u64)) as *mut u32).write_unaligned(1u32);
													v451 = (cx.fp as u64).wrapping_add(28932);
													(((v451 as u64)) as *mut u32).write_unaligned(3u32);
													v453 = (cx.fp as u64).wrapping_add(28936);
													(((v453 as u64)) as *mut u32).write_unaligned(4u32);
													v455 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v455 as u64) as *mut u8, 0, 12);
													(((v455 as u64)) as *mut u32).write_unaligned(3u32);
													v458 = (cx.fp as u64).wrapping_add(29444);
													(((v458 as u64)) as *mut u32).write_unaligned(4u32);
													v460 = (cx.fp as u64).wrapping_add(29448);
													(((v460 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
													v463 = (((v379 as u64)) as *const u32).read_unaligned();
													v464 = (((v381 as u64)) as *const u32).read_unaligned();
													v471 = bsl_r(v251, add_r(splat(v463 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v464 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v260);
													v472 = (words1(v471)[first(&v251) & 7] as u32);
													v473 = (cx.fp as u64).wrapping_add(40192);
													ic64ad1d09b6ea35c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, a0, v429, 0u32, v63, v472);
													v475 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v475 as u64) as *const u8, (v473 as u64) as *mut u8, 88);
													v477 = (cx.fp as u64).wrapping_add(32256);
													id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v473, 4294967295u32);
													v479 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v479 as u64) as *const u8, (v477 as u64) as *mut u8, 248);
													v481 = (cx.fp as u64).wrapping_add(30208);
													ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v477);
													v483 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v483 as u64) as *const u8, (v481 as u64) as *mut u8, 64);
													v485 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v481 as u64) as *const u8, (v485 as u64) as *mut u8, 64);
													v487 = (((v485 as u64)) as *const u32).read_unaligned();
													if ((v487 == 0u32)) {
														v511 = bsl_w(v251, splat64(0u64 as u64), v261);
														v521 = v511;
														break 'b93;
													} else {
														v513 = (cx.fp as u64).wrapping_add(57392);
														v514 = (((v513 as u64)) as *const u64).read_unaligned();
														v515 = (cx.fp as u64).wrapping_add(57400);
														v516 = (((v515 as u64)) as *const u64).read_unaligned();
														v519 = bsl_w(v251, splat64(8u64.wrapping_mul(v514.wrapping_add(v516)) as u64), v261);
														v521 = v519;
														break 'b93;
													}
												}
												'b109: {
													v522 = bsl_w(v251, v521, v262);
													v523 = add64(v522, splat64(128u64 as u64));
													v524 = (v430 != 0u32);
													if v524 {
														v526 = i3707b70a1e206747(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, a0, v429, v63);
														v527 = bsl_r(v251, splat(if v526 { u32::MAX } else { 0 }), splat(if v524 { u32::MAX } else { 0 }));
														v530 = v527;
														break 'b109;
													} else {
														v530 = splat(if v524 { u32::MAX } else { 0 });
														break 'b109;
													}
												}
												'b117: {
													if v351 {
														(v532, v533, v534, v535, v536, v537, v538) = (v251, splat(0u32 as u32), v263, v264, v265, v523, splat(3u32 as u32));
														'l116: loop {
															'b123: {
																v539 = cgt_r(v533, splat(0u32 as u32));
																v541 = and_r(v539, splat(if ((v430 == 0u32)) { u32::MAX } else { 0 }));
																v542 = ceq_r(v533, splat(1u32 as u32));
																v547 = orr_r(v541, and_r(and_r(v542, splat(if ((v430 != 2u32)) { u32::MAX } else { 0 })), v530));
																v548 = and_r(v532, v547);
																v549 = bic_r(v532, v548);
																v550 = bic_r(v549, v257);
																v551 = any(&v550);
																if v551 {
																	v563 = mul64(cat_w(v533, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v565 = ld_u32((0u64.wrapping_add((v448 as u64))) as *const u8, ix_on(v550, v533), 4);
																	(v576, v577, v578, v579, v580, v581) = (v550, v565, v534, v535, v536, splat64(0u64 as u64));
																	'l122: loop {
																		'b134: {
																			v582 = any(&v576);
																			if v582 {
																				v596 = ld_u32((0u64.wrapping_add((v455 as u64))) as *const u8, ix_on(v576, v533), 4);
																				v598 = clt_r(v577, v596);
																				v599 = and_r(v576, v598);
																				v600 = any(&v599);
																				if v600 {
																					'b144: {
																						core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
																						v604 = (((v379 as u64)) as *const u32).read_unaligned();
																						v605 = (((v381 as u64)) as *const u32).read_unaligned();
																						v612 = bsl_r(v599, add_r(splat(v604 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v605 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v577), splat(128u32 as u32))), v578);
																						v613 = (words1(v612)[first(&v599) & 7] as u32);
																						v614 = (cx.fp as u64).wrapping_add(54016);
																						v615 = (words1(v252)[first(&v599) & 7] as u32);
																						v616 = (words1(v577)[first(&v599) & 7] as u32);
																						ic64ad1d09b6ea35c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v599, a0, v615, v616, v63, v613);
																						core::ptr::copy((v475 as u64) as *const u8, (v614 as u64) as *mut u8, 88);
																						v619 = (cx.fp as u64).wrapping_add(46080);
																						id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v599, v614, 4294967295u32);
																						core::ptr::copy((v479 as u64) as *const u8, (v619 as u64) as *mut u8, 248);
																						v622 = (cx.fp as u64).wrapping_add(44032);
																						ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v599, v619);
																						core::ptr::copy((v483 as u64) as *const u8, (v622 as u64) as *mut u8, 64);
																						core::ptr::copy((v622 as u64) as *const u8, (v485 as u64) as *mut u8, 64);
																						v626 = (((v485 as u64)) as *const u32).read_unaligned();
																						if ((v626 == 0u32)) {
																							v630 = bsl_w(v599, splat64(0u64 as u64), v579);
																							v640 = v630;
																							break 'b144;
																						} else {
																							v632 = (cx.fp as u64).wrapping_add(57392);
																							v633 = (((v632 as u64)) as *const u64).read_unaligned();
																							v634 = (cx.fp as u64).wrapping_add(57400);
																							v635 = (((v634 as u64)) as *const u64).read_unaligned();
																							v638 = bsl_w(v599, splat64(8u64.wrapping_mul(v633.wrapping_add(v635)) as u64), v579);
																							v640 = v638;
																							break 'b144;
																						}
																					}
																					v641 = bsl_w(v599, v640, v580);
																					v644 = bsl_w(v599, add64(v581, add64(v641, splat64(128u64 as u64))), v581);
																					v645 = bic_r(v599, v257);
																					v646 = any(&v645);
																					if v646 {
																						v649 = bsl_r(v645, add_r(v577, splat(1u32 as u32)), v577);
																						(v576, v577, v578, v579, v580, v581) = (v645, v649, v612, v640, v641, v644);
																						continue 'l122;
																					} else {
																						(v584, v585, v586, v587) = (v644, v612, v640, v641);
																						break 'b134;
																					}
																				} else {
																					(v584, v585, v586, v587) = (v581, v578, v579, v580);
																					break 'b134;
																				}
																			} else {
																				(v584, v585, v586, v587) = (v581, v578, v579, v580);
																				break 'b134;
																			}
																		}
																		v588 = bic_r(v550, v257);
																		v590 = lt64(v584, v537);
																		v591 = and_r(v588, v590);
																		v592 = bsl_w(v591, v584, v537);
																		v593 = bsl_r(v591, v533, v538);
																		(v568, v569, v570, v571, v572) = (v585, v586, v587, v592, v593);
																		break 'b123;
																	}
																} else {
																	(v568, v569, v570, v571, v572) = (v534, v535, v536, v537, v538);
																	break 'b123;
																}
															}
															v573 = bic_r(v532, v257);
															v574 = any(&v573);
															if v574 {
																v653 = bsl_r(v573, add_r(v533, splat(1u32 as u32)), v533);
																if v574 {
																	v656 = (words1(v653)[first(&v573) & 7] as u32);
																	if ((v656 < 3u32)) {
																		(v532, v533, v534, v535, v536, v537, v538) = (v573, v653, v568, v569, v570, v571, v572);
																		continue 'l116;
																	} else {
																		(v553, v554, v555, v556) = (v572, v568, v569, v570);
																		break 'b117;
																	}
																} else {
																	(v553, v554, v555, v556) = (v572, v568, v569, v570);
																	break 'b117;
																}
															} else {
																(v553, v554, v555, v556) = (v572, v568, v569, v570);
																break 'b117;
															}
														}
													} else {
														(v553, v554, v555, v556) = (splat(3u32 as u32), v263, v264, v265);
														break 'b117;
													}
												}
												v557 = bic_r(v251, v257);
												v558 = any(&v557);
												if v558 {
													core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
													v663 = (((v379 as u64)) as *const u32).read_unaligned();
													v664 = (((v381 as u64)) as *const u32).read_unaligned();
													v671 = bsl_r(v557, add_r(splat(v663 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v664 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v266);
													v672 = (words1(v671)[first(&v557) & 7] as u32);
													v676 = (((v51.wrapping_add(((v672.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v677 = (v676 != 0u32);
													v678 = clt_r(v553, splat(3u32 as u32));
													v679 = ceq_r(v553, splat(1u32 as u32));
													v685 = and_r(v678, ceq_r(and_r(and_r(v679, splat(if ((v430 != 2u32)) { u32::MAX } else { 0 })), splat(if v677 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v686 = and_r(v557, v685);
													v687 = any(&v686);
													if v687 {
														'b137: {
															v690 = (cx.fp as u64).wrapping_add(43520);
															v693 = add64(splat64(v448 as u64), mul64(cat_w(v553, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v694 = ld_u32((0u64.wrapping_add((v448 as u64))) as *const u8, ix_on(v686, v553), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
															v696 = (((v379 as u64)) as *const u32).read_unaligned();
															v697 = (((v381 as u64)) as *const u32).read_unaligned();
															v704 = bsl_r(v686, add_r(splat(v696 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v697 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v694), splat(128u32 as u32))), v267);
															v705 = (words1(v704)[first(&v686) & 7] as u32);
															i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v51, v705);
															core::ptr::copy((v393 as u64) as *const u8, (v391 as u64) as *mut u8, 88);
															id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v391, 4294967295u32);
															core::ptr::copy((v397 as u64) as *const u8, (v395 as u64) as *mut u8, 248);
															ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v395);
															core::ptr::copy((v401 as u64) as *const u8, (v399 as u64) as *mut u8, 64);
															core::ptr::copy((v399 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
															v713 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v403 as u64) as *const u8, (v713 as u64) as *mut u8, 64);
															core::ptr::copy((v713 as u64) as *const u8, (v690 as u64) as *mut u8, 64);
															v716 = (cx.fp as u64).wrapping_add(47616);
															v717 = v679;
															v718 = and_r(v686, v717);
															v719 = bic_r(v686, v717);
															v720 = bsl_w(v718, splat64(v690 as u64), v268);
															v721 = any(&v719);
															if v721 {
																v724 = ld_u32((0u64.wrapping_add((v448 as u64))) as *const u8, ix_on(v719, v553), 4);
																v725 = add_r(v724, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
																v727 = (((v379 as u64)) as *const u32).read_unaligned();
																v728 = (((v381 as u64)) as *const u32).read_unaligned();
																v735 = bsl_r(v719, add_r(splat(v727 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v728 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v725), splat(128u32 as u32))), v269);
																v736 = (words1(v735)[first(&v719) & 7] as u32);
																i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v51, v736);
																core::ptr::copy((v393 as u64) as *const u8, (v391 as u64) as *mut u8, 88);
																id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v391, 4294967295u32);
																core::ptr::copy((v397 as u64) as *const u8, (v395 as u64) as *mut u8, 248);
																ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v395);
																core::ptr::copy((v401 as u64) as *const u8, (v399 as u64) as *mut u8, 64);
																core::ptr::copy((v399 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
																v744 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v403 as u64) as *const u8, (v744 as u64) as *mut u8, 64);
																v746 = bsl_w(v719, splat64(v744 as u64), v720);
																(v749, v750) = (v746, v735);
																break 'b137;
															} else {
																(v749, v750) = (v720, v269);
																break 'b137;
															}
														}
														{ let f = l64(v749); core::ptr::copy(f[first(&v686) & 7] as *const u8, (v716 as u64) as *mut u8, 64); }
														v753 = (words1(cne_r(v553, splat(1u32 as u32)))[first(&v686) & 7] != 0);
														v754 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v690, v716, v753);
														v755 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v376, v376, false);
														if ((v754 < v755)) {
															core::ptr::copy((v690 as u64) as *const u8, (v408 as u64) as *mut u8, 64);
															core::ptr::copy((v716 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
															v761 = bsl_r(v719, splat(18u32 as u32), bsl_r(v718, splat(0u32 as u32), v270));
															v762 = (words1(v761)[first(&v686) & 7] as u32);
															v763 = bsl_r(v686, splat(v762 as u32), splat(0u32 as u32));
															v765 = ceq_r(v553, splat(0u32 as u32));
															v766 = and_r(v686, v765);
															v767 = bic_r(v686, v765);
															v769 = bsl_r(v767, splat(1u32 as u32), bsl_r(v766, splat(0u32 as u32), v271));
															v770 = (words1(v769)[first(&v686) & 7] as u32);
															v771 = bsl_r(v686, splat(v770 as u32), splat(0u32 as u32));
															v772 = ld_u32((0u64.wrapping_add((v448 as u64))) as *const u8, ix_on(v686, v553), 4);
															v773 = bsl_r(v686, v772, splat(0u32 as u32));
															v774 = bsl_r(v718, splat(0u32 as u32), v272);
															v775 = ld_u32(base_on(&v719, 0u64.wrapping_add((v448 as u64))), ix_on(v719, v553), 4);
															v777 = bsl_r(v719, add_r(v775, splat(1u32 as u32)), v774);
															v778 = (words1(v777)[first(&v686) & 7] as u32);
															v779 = bsl_r(v686, splat(v778 as u32), splat(0u32 as u32));
															(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v557, v763, v771, v773, v779, v471, v521, v522, v554, v555, v556, v671, v704, v749, v750, v761, v769, v777);
															break 'b62;
														} else {
															(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v557, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v471, v521, v522, v554, v555, v556, v671, v704, v749, v750, v270, v271, v272);
															break 'b62;
														}
													} else {
														(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v557, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v471, v521, v522, v554, v555, v556, v671, v267, v268, v269, v270, v271, v272);
														break 'b62;
													}
												} else {
													(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v557, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v471, v521, v522, v554, v555, v556, v266, v267, v268, v269, v270, v271, v272);
													break 'b62;
												}
											} else {
												(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v251, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
												break 'b62;
											}
										} else {
											(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v251, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
											break 'b62;
										}
									} else {
										(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v251, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
										break 'b62;
									}
								}
								v509 = any(&v491);
								if v509 {
									v782 = add_r(v274, splat(0u32 as u32));
									{ let i = words1(v782); stj_u32(v491, v492, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v786 = add_r(v274, splat(4u32 as u32));
									{ let i = words1(v786); stj_u32(v491, v493, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v791 = (words1(add_r(v274, splat(8u32 as u32)))[first(&v491) & 7] as u32);
									v792 = (words1(v252)[first(&v491) & 7] as u32);
									v793 = (words1(v494)[first(&v491) & 7] as u32);
									v794 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v491, a1, v50, v791, v408, 0u32, v792, v793, 0u32, a2);
									v796 = ceq_r(v794, R([vdupq_n_u32(0); 1]));
									v797 = and_r(v491, v796);
									v798 = orr_r(v257, v797);
									v799 = bic_r(v491, v798);
									v800 = any(&v799);
									if v800 {
										'b104: {
											v803 = cne_r(v492, splat(0u32 as u32));
											v804 = v803;
											v805 = and_r(v799, v804);
											v806 = any(&v805);
											if v806 {
												v810 = (words1(add_r(v274, splat(72u32 as u32)))[first(&v805) & 7] as u32);
												v811 = (words1(v252)[first(&v805) & 7] as u32);
												v812 = (words1(v495)[first(&v805) & 7] as u32);
												v813 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v805, a1, v50, v810, v410, 0u32, v811, v812, 0u32, a2);
												v815 = bsl_r(v805, ceq_r(v813, R([vdupq_n_u32(0); 1])), v803);
												v818 = v815;
												break 'b104;
											} else {
												v818 = v803;
												break 'b104;
											}
										}
										v819 = v818;
										v820 = and_r(v799, v819);
										v821 = orr_r(v798, v820);
										(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v821, v253, v254, v255, v256, v389, v422, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508);
										break 'b51;
									} else {
										(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v798, v253, v254, v255, v256, v389, v422, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508);
										break 'b51;
									}
								} else {
									(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v257, v253, v254, v255, v256, v389, v422, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508);
									break 'b51;
								}
							} else {
								(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v257, v253, v254, v255, v256, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
								break 'b51;
							}
						}
					}
					v303 = bic_r(v251, v283);
					v304 = any(&v303);
					if v304 {
						v824 = bsl_r(v303, add_r(v252, splat(1u32 as u32)), v252);
						if v304 {
							v827 = (words1(v824)[first(&v303) & 7] as u32);
							if ((v827 < v59)) {
								(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v303, v824, v284, v285, v286, v287, v283, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302);
								continue 'l20;
							} else {
								v277 = v283;
								break 'b21;
							}
						} else {
							v277 = v283;
							break 'b21;
						}
					} else {
						v277 = v283;
						break 'b21;
					}
				}
			} else {
				v277 = v20;
				break 'b21;
			}
		}
		v278 = bic_r(v9, v277);
		v279 = any(&v278);
		if v279 {
			if v279 {
				if v73 {
					(v835, v836, v837, v838, v839, v840) = (v278, splat(0u32 as u32), splat(v19 as u32), v277, splat(v19 as u32), splat(v19 as u32));
					'l65: loop {
						'b88: {
							v842 = add_r(splat(v152 as u32), mul_r(v836, splat(200u32 as u32)));
							v843 = add_r(v842, splat(8u32 as u32));
							v844 = (cx.fp as u64).wrapping_add(57344);
							if any(&v835) { core::ptr::copy((v50 as u64) as *const u8, (v844 as u64) as *mut u8, 104); }
							v846 = (cx.fp as u64).wrapping_add(57392);
							v847 = (((base_on(&v835, (v846 as u64)) as u64)) as *const u32).read_unaligned();
							v848 = mul_r(splat(2u32 as u32), v836);
							v852 = bsl_r(v835, add_r(splat(v847 as u32), mul_r(add_r(v848, splat(0u32 as u32)), splat(128u32 as u32))), v837);
							v853 = (words1(v852)[first(&v835) & 7] as u32);
							v854 = (cx.fp as u64).wrapping_add(67840);
							i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v51, v853);
							v856 = (cx.fp as u64).wrapping_add(76288);
							if any(&v835) { core::ptr::copy((v856 as u64) as *const u8, (v854 as u64) as *mut u8, 88); }
							v858 = (cx.fp as u64).wrapping_add(59904);
							id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v854, 4294967295u32);
							v860 = (cx.fp as u64).wrapping_add(88064);
							if any(&v835) { core::ptr::copy((v860 as u64) as *const u8, (v858 as u64) as *mut u8, 248); }
							v862 = (cx.fp as u64).wrapping_add(57856);
							ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v858);
							v864 = (cx.fp as u64).wrapping_add(85504);
							if any(&v835) { core::ptr::copy((v864 as u64) as *const u8, (v862 as u64) as *mut u8, 64); }
							v866 = (cx.fp as u64).wrapping_add(70656);
							if any(&v835) { core::ptr::copy((v862 as u64) as *const u8, (v866 as u64) as *mut u8, 64); }
							v868 = (cx.fp as u64).wrapping_add(13312);
							if any(&v835) { core::ptr::copy((v866 as u64) as *const u8, (v868 as u64) as *mut u8, 64); }
							v870 = (words1(v843)[first(&v835) & 7] as u32);
							v871 = (words1(v836)[first(&v835) & 7] as u32);
							v872 = i2b5ccfe5ebd4543f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v835, a1, v50, v870, v868, 1u32, v871, 0u32, 0u32, a2);
							if ((!v872)) {
								v879 = orr_r(v838, v835);
								(v883, v884, v885) = (v879, v839, v840);
								break 'b88;
							} else {
								v881 = any(&v835);
								if v881 {
									v889 = add_r(v842, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v844 as u64) as *mut u8, 104);
									v891 = (((v846 as u64)) as *const u32).read_unaligned();
									v895 = bsl_r(v835, add_r(splat(v891 as u32), mul_r(add_r(v848, splat(1u32 as u32)), splat(128u32 as u32))), v839);
									v896 = (words1(v895)[first(&v835) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v51, v896);
									core::ptr::copy((v856 as u64) as *const u8, (v854 as u64) as *mut u8, 88);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v854, 4294967295u32);
									core::ptr::copy((v860 as u64) as *const u8, (v858 as u64) as *mut u8, 248);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v858);
									core::ptr::copy((v864 as u64) as *const u8, (v862 as u64) as *mut u8, 64);
									core::ptr::copy((v862 as u64) as *const u8, (v866 as u64) as *mut u8, 64);
									v904 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v866 as u64) as *const u8, (v904 as u64) as *mut u8, 64);
									v906 = (words1(v889)[first(&v835) & 7] as u32);
									v907 = i2b5ccfe5ebd4543f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v835, a1, v50, v906, v904, 1u32, v871, 1u32, 0u32, a2);
									if ((!v907)) {
										v911 = orr_r(v838, v835);
										(v883, v884, v885) = (v911, v895, v840);
										break 'b88;
									} else {
										if v881 {
											v914 = add_r(v842, splat(136u32 as u32));
											v916 = add_r(splat(v59.wrapping_add(v65) as u32), v836);
											core::ptr::copy((v50 as u64) as *const u8, (v844 as u64) as *mut u8, 104);
											v918 = (cx.fp as u64).wrapping_add(57384);
											v919 = (((v918 as u64)) as *const u32).read_unaligned();
											v920 = (cx.fp as u64).wrapping_add(57440);
											v921 = (((v920 as u64)) as *const u32).read_unaligned();
											v928 = bsl_r(v835, add_r(splat(v919 as u32), mul_r(add_r(mul_r(add_r(mul_r(v916, splat(v921 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v840);
											v929 = (words1(v928)[first(&v835) & 7] as u32);
											i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v51, v929);
											core::ptr::copy((v856 as u64) as *const u8, (v854 as u64) as *mut u8, 88);
											id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v854, 4294967295u32);
											core::ptr::copy((v860 as u64) as *const u8, (v858 as u64) as *mut u8, 248);
											ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v858);
											core::ptr::copy((v864 as u64) as *const u8, (v862 as u64) as *mut u8, 64);
											core::ptr::copy((v862 as u64) as *const u8, (v866 as u64) as *mut u8, 64);
											v937 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v866 as u64) as *const u8, (v937 as u64) as *mut u8, 64);
											v939 = (words1(v914)[first(&v835) & 7] as u32);
											v940 = (words1(v916)[first(&v835) & 7] as u32);
											v941 = i2b5ccfe5ebd4543f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v835, a1, v50, v939, v937, 0u32, v940, 0u32, 0u32, a2);
											if ((!v941)) {
												v945 = orr_r(v838, v835);
												(v883, v884, v885) = (v945, v895, v928);
												break 'b88;
											} else {
												(v883, v884, v885) = (v838, v895, v928);
												break 'b88;
											}
										} else {
											(v883, v884, v885) = (v838, v895, v840);
											break 'b88;
										}
									}
								} else {
									(v883, v884, v885) = (v838, v839, v840);
									break 'b88;
								}
							}
						}
						v886 = bic_r(v835, v883);
						v887 = any(&v886);
						if v887 {
							v949 = bsl_r(v886, add_r(v836, splat(1u32 as u32)), v836);
							if v887 {
								v952 = (words1(v949)[first(&v886) & 7] as u32);
								if ((v952 < v55)) {
									(v835, v836, v837, v838, v839, v840) = (v886, v949, v852, v883, v884, v885);
									continue 'l65;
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
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a4a836aee21b083(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v8 = i0c9371a990e05f0b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	return v18;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a82c9fa95a80a29(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `consolidate_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a95f713ff5f7099(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v38: u32;
	let mut v49: i32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v107: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v121: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: u32;
	let mut v189: bool;
	let mut v192: u32;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: u32;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: u32;
	v6 = k;
	v38 = 0u32;
	v49 = 0i32;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(8704);
	v56 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(57344);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a5, a3, a29);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v81 = a29.wrapping_sub(v65);
			v83 = ceq_r(a30, splat(0u32 as u32));
			v84 = and_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v87 = a27.wrapping_add(0u64);
					v92 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v93 = (v81 >= v92);
					if v93 {
						v107 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v104 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v105 = (v104 != 0u32);
							if v105 {
								v120 = splat(if v105 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v116 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v118 = bsl_r(v84, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
								v120 = v118;
								break 'b13;
							}
						}
						v121 = bsl_r(v84, v120, splat(if v93 { u32::MAX } else { 0 }));
						v107 = v121;
						break 'b8;
					}
				}
				v108 = v107;
				v109 = bic_r(v84, v108);
				v111 = (words1(bsl_r(v109, splat(0u32 as u32), splat(1u32 as u32)))[first(&v84) & 7] as u32);
				(((v87 as u64)) as *mut u32).write_unaligned(v111);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v98 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v99 = (v98 != 0u32);
		if v99 {
			return ;
		} else {
			v124 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v125 = fla((cx.fp as u64).wrapping_add(27648), 208);
			ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v55, v69, v72, true);
			v127 = fla((cx.fp as u64).wrapping_add(59904), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(59904), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v130 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v131 = v69.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v55, v132);
			v134 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v135 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v136 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v133, v135);
			v138 = fla((cx.fp as u64).wrapping_add(43520), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(43520), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v141 = (((v131 as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v55, v141);
			(v144, v145, v146, v147, v148, v149) = (0u32, splat(v49 as u32), splat(v38 as u32), 0u32, splat(v38 as u32), 0u32);
			'l14: loop {
				'b19: {
					v152 = add_r(splat(v81.wrapping_mul(64u32).wrapping_add(v144) as u32), a30);
					v154 = clt_r(add_r(splat(v144 as u32), a30), splat(64u32 as u32));
					v155 = v154;
					v156 = and_r(v6, v155);
					v157 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
					v160 = and_r(v154, clt_r(v152, v157));
					v161 = and_r(v6, v160);
					v162 = bic_r(v6, v160);
					v163 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v164 = fla((cx.fp as u64).wrapping_add(34328), 64);
					v165 = ld_u32(((cx.fp as u64).wrapping_add(34328)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v163, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v152)), R([vdupq_n_u32(0); 1]))), v161);
					v172 = bsl_r(v162, splat((0i64 as i32) as u32), bsl_r(v161, v170, v145));
					v174 = cne_r(v172, splat((0i64 as i32) as u32));
					v175 = and_r(v6, v174);
					v176 = bic_r(v6, v174);
					v178 = bsl_r(v176, splat(0u32 as u32), bsl_r(v175, splat(1u32 as u32), v146));
					v179 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v178, a30, a31, a27);
					v180 = v147.wrapping_add(v179);
					v182 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v172.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v183 = and_r(v6, v182);
					v184 = bic_r(v6, v182);
					v186 = bsl_r(v184, splat(0u32 as u32), bsl_r(v183, splat(1u32 as u32), v148));
					v187 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v186, a30, a31, a27);
					v188 = v149.wrapping_add(v187);
					v189 = any(&v6);
					if v189 {
						v192 = v144.wrapping_add(a31);
						if v189 {
							if ((v192 < 64u32)) {
								(v144, v145, v146, v147, v148, v149) = (v192, v172, v178, v180, v186, v188);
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
				if v85 {
					v200 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v201 = (((cx.fp as u64).wrapping_add(34304).wrapping_add(first(&v84) as u64 * 64)) as *const u64).read_unaligned();
					v202 = fla((cx.fp as u64).wrapping_add(34332), 64);
					v203 = ld_u32(((cx.fp as u64).wrapping_add(34332)) as *const u8, iota(0), 64);
					v204 = (((cx.fp as u64).wrapping_add(34332).wrapping_add(first(&v84) as u64 * 64)) as *const u32).read_unaligned();
					v205 = 4u32.wrapping_mul(v81);
					(((v201.wrapping_add(((v204.wrapping_add(v205) as u64))) as u64)) as *mut u32).write_unaligned(v180);
					v210 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v211 = (((cx.fp as u64).wrapping_add(34304).wrapping_add(first(&v84) as u64 * 64)) as *const u64).read_unaligned();
					v212 = fla((cx.fp as u64).wrapping_add(34336), 64);
					v213 = ld_u32(((cx.fp as u64).wrapping_add(34336)) as *const u8, iota(0), 64);
					v214 = (((cx.fp as u64).wrapping_add(34336).wrapping_add(first(&v84) as u64 * 64)) as *const u32).read_unaligned();
					(((v211.wrapping_add(((v214.wrapping_add(v205) as u64))) as u64)) as *mut u32).write_unaligned(v188);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

