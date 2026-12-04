//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sort_items`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a55896e7f2b2002(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i306df88aa2c96434(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a663b66a811f0da(cx: Cx) {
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
	idfc40f8c4d9bb0d0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a6f3522d4a1ef4a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = a0.wrapping_add(8u64);
					v26 = (((v25 as u64)) as *const u64).read_unaligned();
					v27 = a0.wrapping_add(32u64);
					v28 = (((v25 as u64)) as *const u64).read_unaligned();
					v29 = ie41a6a4e7e0cabee(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a95ecf759c844cd(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			(v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v38 = any(&v34);
					if v38 {
						v46 = cle_r(v35, v28);
						v47 = and_r(v34, v46);
						v48 = any(&v47);
						if v48 {
							v51 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v47, a0, a1, v35);
							v55 = lda_u32(add64(a0, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
							v57 = ceq_r(v55, a2);
							v58 = and_r(v47, v57);
							v59 = bsl_r(v58, v51, v36);
							v60 = orr_r(v37, v58);
							v61 = bic_r(v47, v60);
							v62 = any(&v61);
							if v62 {
								v66 = bsl_r(v61, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36, v37) = (v61, v66, v59, v60);
								continue 'l3;
							} else {
								(v40, v41) = (v60, v59);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v41);
				v32 = v43;
				break 'b4;
			}
		} else {
			v30 = i09db0c38b396375e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `consolidate_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1aade9080039d401(cx: Cx) {
	let mut v6: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v40: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v123: u32;
	let mut v124: bool;
	let mut v138: R<1>;
	let mut v135: u32;
	let mut v136: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v139: bool;
	let mut v147: R<1>;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v155: u32;
	let mut v149: i32;
	let mut v151: R<1>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: u32;
	let mut v220: bool;
	let mut v222: u32;
	let mut v229: u32;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: u32;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v271: u32;
	let mut v278: u32;
	let mut v273: u32;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v279: u32;
	let mut v280: u32;
	let mut v247: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v249: R<1>;
	let mut v320: R<2>;
	let mut v321: u64;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v325: u32;
	let mut v330: R<2>;
	let mut v331: u64;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: u32;
	let mut v294: bool;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v250: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v296: R<1>;
	let mut v268: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v297: u32;
	let mut v315: R<1>;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
		v7 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as u64);
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v50 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v10 as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v56 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v60 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 >= v60)) {
				return;
			} else {
				v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v70 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 >= v70)) {
					return;
				} else {
					v74 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v79 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v74 >= v79)) {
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
	v84 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v85 = iota(cx.lid0);
	v86 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v87 = (cx.fp as u64 + 16896);
	v88 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v7, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33);
	v90 = (cx.fp as u64 + 66048);
	{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v12, v10, v84);
	if ((v93 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v12, v10, v93);
			v101 = v8.wrapping_add((((v93.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v104 = v9.wrapping_add(((v93.wrapping_mul(v52) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = v11.wrapping_add(v110);
			v112 = v12.wrapping_add(v110);
			v113 = v84.wrapping_sub(v97);
			v115 = ceq_r(v85, splat(0u32 as u32));
			v116 = any(&v115);
			if v116 {
				'b17: {
					v118 = v40.wrapping_add(0u64);
					v123 = (((v111.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v124 = (v113 >= v123);
					if v124 {
						v138 = splat(if v124 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v135 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v136 = (v135 != 0u32);
							if v136 {
								v147 = splat(if v136 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v143 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v115, splat(if ((v143 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
								v147 = v145;
								break 'b24;
							}
						}
						v149 = (words1(and_r(v147, splat(1)))[first(&v115)] as i32);
						v151 = bsl_r(v115, splat(if ((v149 != 0)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
						v138 = v151;
						break 'b17;
					}
				}
				'b27: {
					v139 = (words1(v138)[first(&v115)] != 0);
					if v139 {
						v155 = 1u32;
						break 'b27;
					} else {
						v155 = 0u32;
						break 'b27;
					}
				}
				(((v118 as u64)) as *mut u32).write_unaligned(v155);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v129 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v130 = (v129 != 0u32);
		if v130 {
			return;
		} else {
			'b28: {
				v159 = fla(cx.fp as u64 + 29184, 216);
				v160 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v101, v104, true);
				v162 = fla(cx.fp as u64 + 69120, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 69120), iota(0), 216), &v6, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v6, 216);
				v165 = fla(cx.fp as u64 + 43008, 64);
				v166 = v101.wrapping_add(4u64);
				v167 = (((v166 as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v167);
				v169 = fla(cx.fp as u64 + 29396, 216);
				v170 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v171 = (((cx.fp as u64 + 29396).wrapping_add(first(&v6) as u64 * 216)) as *const u32).read_unaligned();
				v172 = fla(cx.fp as u64 + 45056, 64);
				v174 = splat(if ((v168 == v168)) { u32::MAX } else { 0 });
				v175 = bic_r(v6, v174);
				v176 = any(&v175);
				if v176 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, splat64(v168 as u64), splat(v171 as u32));
					v179 = fla(cx.fp as u64 + 52224, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 52224), iota(0), 64), &v6, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v168, v171);
					v183 = fla(cx.fp as u64 + 52224, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 52224), iota(0), 64), &v6, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v6, 64);
			v187 = (((v166 as u64)) as *const u32).read_unaligned();
			v188 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v187);
			(v190, v191, v192) = (0u32, 0u32, 0u32);
			'l29: loop {
				'b32: {
					v195 = add_r(splat(v113.wrapping_mul(64u32).wrapping_add(v190) as u32), v85);
					v197 = clt_r(add_r(splat(v190 as u32), v85), splat(64u32 as u32));
					v198 = v197;
					v199 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
					v202 = and_r(v197, clt_r(v195, v199));
					v203 = bic_r(v6, v202);
					v204 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
					v205 = fla(cx.fp as u64 + 43032, 64);
					v206 = ld_u32(((cx.fp as u64 + 43032)) as *const u8, iota(0), 64);
					v211 = lda_u32(add64(v204, cat_w(add_r(v206, mul_r(splat(4u32 as u32), v195)), R([vdupq_n_u32(0); 1]))), v202);
					v212 = bsl_r(v203, splat((0i64 as i32) as u32), v211);
					v214 = cne_r(v212, splat((0i64 as i32) as u32));
					v215 = bic_r(v6, v214);
					v216 = bsl_r(v215, splat(0u32 as u32), splat(1u32 as u32));
					v217 = and_r(v85, splat(15));
					v218 = R(core::array::from_fn(|r| vshlq_u32(v85.0[r], vdupq_n_s32(-4))));
					v219 = v86.checked_div(16u32).unwrap_or(0);
					v220 = (v219 <= 1u32);
					if v220 {
						v222 = { let v = words1(v216); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v229 = v222;
						break 'b32;
					} else {
						'b37: {
							v224 = { let v = words1(v216); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v226 = ceq_r(v217, splat(0u32 as u32));
							v227 = any(&v226);
							if v227 {
								{ let i = words1(v218); stj_u32(v226, splat(v224 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						(v244, v245, v246) = (v6, v217, splat(0u32 as u32));
						'l41: loop {
							'b52: {
								v247 = any(&v244);
								if v247 {
									v254 = clt_r(v245, splat(v219 as u32));
									v255 = and_r(v244, v254);
									v256 = any(&v255);
									if v256 {
										v262 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v255, v245), 4);
										v264 = bsl_r(v255, add_r(v246, v262), v246);
										if v256 {
											v268 = bsl_r(v255, add_r(v245, splat(16u32 as u32)), v245);
											(v244, v245, v246) = (v255, v268, v264);
											continue 'l41;
										} else {
											v249 = v264;
											break 'b52;
										}
									} else {
										v249 = v246;
										break 'b52;
									}
								} else {
									v249 = v246;
									break 'b52;
								}
							}
							v250 = { let v = words1(v249); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v229 = v250;
							break 'b32;
						}
					}
				}
				'b38: {
					v230 = v191.wrapping_add(v229);
					v232 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v233 = bic_r(v6, v232);
					v234 = bsl_r(v233, splat(0u32 as u32), splat(1u32 as u32));
					if v220 {
						v271 = { let v = words1(v234); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v278 = v271;
						break 'b38;
					} else {
						'b44: {
							v273 = { let v = words1(v234); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v275 = ceq_r(v217, splat(0u32 as u32));
							v276 = any(&v275);
							if v276 {
								{ let i = words1(v218); stj_u32(v275, splat(v273 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b44;
							} else {
								break 'b44;
							}
						}
						(v291, v292, v293) = (v6, v217, splat(0u32 as u32));
						'l49: loop {
							'b59: {
								v294 = any(&v291);
								if v294 {
									v301 = clt_r(v292, splat(v219 as u32));
									v302 = and_r(v291, v301);
									v303 = any(&v302);
									if v303 {
										v309 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v302, v292), 4);
										v311 = bsl_r(v302, add_r(v293, v309), v293);
										if v303 {
											v315 = bsl_r(v302, add_r(v292, splat(16u32 as u32)), v292);
											(v291, v292, v293) = (v302, v315, v311);
											continue 'l49;
										} else {
											v296 = v311;
											break 'b59;
										}
									} else {
										v296 = v293;
										break 'b59;
									}
								} else {
									v296 = v293;
									break 'b59;
								}
							}
							v297 = { let v = words1(v296); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v278 = v297;
							break 'b38;
						}
					}
				}
				v279 = v192.wrapping_add(v278);
				v280 = v190.wrapping_add(v86);
				if ((v280 < 64u32)) {
					(v190, v191, v192) = (v280, v230, v279);
					continue 'l29;
				} else {
					if v116 {
						v320 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
						v321 = (((cx.fp as u64 + 43008).wrapping_add(first(&v115) as u64 * 64)) as *const u64).read_unaligned();
						v322 = fla(cx.fp as u64 + 43036, 64);
						v323 = ld_u32(((cx.fp as u64 + 43036)) as *const u8, iota(0), 64);
						v324 = (((cx.fp as u64 + 43036).wrapping_add(first(&v115) as u64 * 64)) as *const u32).read_unaligned();
						v325 = 4u32.wrapping_mul(v113);
						(((v321.wrapping_add(((v324.wrapping_add(v325) as u64))) as u64)) as *mut u32).write_unaligned(v230);
						v330 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
						v331 = (((cx.fp as u64 + 43008).wrapping_add(first(&v115) as u64 * 64)) as *const u64).read_unaligned();
						v332 = fla(cx.fp as u64 + 43040, 64);
						v333 = ld_u32(((cx.fp as u64 + 43040)) as *const u8, iota(0), 64);
						v334 = (((cx.fp as u64 + 43040).wrapping_add(first(&v115) as u64 * 64)) as *const u32).read_unaligned();
						(((v331.wrapping_add(((v334.wrapping_add(v325) as u64))) as u64)) as *mut u32).write_unaligned(v279);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `cache_index_room`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ad8c7c19faa572f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1af4d33fb3c45b22(cx: Cx) {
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
	i08d8d4f934ef29db(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b1e67ab937eac44(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `wv_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ba2fa258318c06e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = cle_r(a1, splat(1u32 as u32));
			v26 = and_r(v2, v25);
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				'b10: {
					v35 = ceq_r(a1, splat(2u32 as u32));
					v36 = and_r(v27, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v36, a0, a2);
							v44 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v40, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
							v45 = v44;
							v46 = and_r(v36, v45);
							v47 = any(&v46);
							if v47 {
								v55 = i6a96879e1a000804(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v46, a0, a2);
								v57 = bsl_r(v46, cne_r(v55, splat(4294967295u32 as u32)), v44);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v44;
								break 'b11;
							}
						}
						v61 = bsl_r(v36, v60, splat(if true { u32::MAX } else { 0 }));
						v62 = orr_r(v26, v36);
						(v50, v51) = (v62, v61);
						break 'b10;
					} else {
						(v50, v51) = (v26, splat(if true { u32::MAX } else { 0 }));
						break 'b10;
					}
				}
				v52 = bic_r(v27, v50);
				v53 = any(&v52);
				if v53 {
					'b18: {
						v65 = ceq_r(a1, splat(3u32 as u32));
						v66 = and_r(v52, v65);
						v67 = any(&v66);
						if v67 {
							'b19: {
								v70 = i5ffb5c8c1531bba7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a2);
								v71 = v70;
								v72 = and_r(v66, v71);
								v73 = any(&v72);
								if v73 {
									v81 = i6a96879e1a000804(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v72, a0, a2);
									v83 = bsl_r(v72, cne_r(v81, splat(4294967295u32 as u32)), v70);
									v86 = v83;
									break 'b19;
								} else {
									v86 = v70;
									break 'b19;
								}
							}
							v87 = bsl_r(v66, v86, v51);
							v88 = orr_r(v50, v66);
							(v76, v77) = (v88, v87);
							break 'b18;
						} else {
							(v76, v77) = (v50, v51);
							break 'b18;
						}
					}
					v78 = bic_r(v52, v76);
					v79 = any(&v78);
					if v79 {
						'b24: {
							v91 = ceq_r(a1, splat(4u32 as u32));
							v92 = and_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = lda_u64(add64(a0, splat64(16u64 as u64)), v92);
								v102 = lda_u32(add64(v97, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v92);
								v104 = bsl_r(v92, cne_r(v102, splat(0u32 as u32)), v77);
								v105 = orr_r(v76, v92);
								(v108, v109) = (v105, v104);
								break 'b24;
							} else {
								(v108, v109) = (v76, v77);
								break 'b24;
							}
						}
						v110 = bic_r(v78, v108);
						v111 = any(&v110);
						if v111 {
							'b31: {
								v114 = ceq_r(a1, splat(5u32 as u32));
								v115 = and_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									'b32: {
										v119 = fla(cx.fp as u64 + 768, 8);
										{ let i = words1(iota(0)); stj_u64(v115, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v121 = i906fe8626fec60a1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, a0, a2, v119);
										v122 = v121;
										v123 = bic_r(v115, v122);
										v124 = any(&v123);
										if v124 {
											v133 = fla(cx.fp as u64 + 1024, 24);
											v134 = i82bd54ccaa5a87e2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, a0, a2, v133);
											v135 = bsl_r(v123, v134, v121);
											v138 = v135;
											break 'b32;
										} else {
											v138 = v121;
											break 'b32;
										}
									}
									v139 = bsl_r(v115, v138, v109);
									v140 = orr_r(v108, v115);
									(v127, v128) = (v140, v139);
									break 'b31;
								} else {
									(v127, v128) = (v108, v109);
									break 'b31;
								}
							}
							v129 = bic_r(v110, v127);
							v131 = bsl_r(v129, ceq_r(a2, splat(0u32 as u32)), v128);
							v32 = v131;
							break 'b5;
						} else {
							v32 = v109;
							break 'b5;
						}
					} else {
						v32 = v77;
						break 'b5;
					}
				} else {
					v32 = v51;
					break 'b5;
				}
			} else {
				v32 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = ic5b5ffe38906173d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `house_probe_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1be2aed61a9856c3(cx: Cx) {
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
	i8e2f8d5889a3bdfd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1be88a6776a2106b(cx: Cx) {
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
	i99dfaa3870682756(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c1b166ce79aa1be(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v35: u32;
	let mut v33: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = (l64(a3)[first(&v1)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a0.wrapping_add(360u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				v22 = (v21 as u32);
				if ((v22 == 0u32)) {
					v35 = 0u32;
					break 'b6;
				} else {
					v33 = (((a0.wrapping_add(((v22.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v35 = v33;
					break 'b6;
				}
			}
			if ((v35 == 0u32)) {
				v27 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				v39 = (((v20 as u64)) as *const u64).read_unaligned();
				v41 = ((v39 as u32)).wrapping_add(32u32);
				v42 = iaeafdec4065a955c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
				v43 = v35.wrapping_sub(1u32);
				v44 = and_r(v42, splat(v43 as u32));
				(v46, v47, v48, v49) = (v1, v44, splat(v13 as u32), v6);
				'l9: loop {
					'b12: {
						v51 = add_r(splat(v41 as u32), mul_r(splat(4u32 as u32), v47));
						v54 = ld_u32(base_on(&v46, 0u64.wrapping_add((a0 as u64))), ix_on(v46, v51), 1);
						v56 = ceq_r(v54, splat(0u32 as u32));
						v57 = and_r(v46, v56);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v48);
						v59 = orr_r(v49, v57);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v63 = i2873e5563f47b278(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v60, a0, v54, a1, a2, a3);
							v64 = v63;
							v65 = and_r(v60, v64);
							v66 = bsl_r(v65, v54, v58);
							v67 = orr_r(v59, v65);
							(v70, v71) = (v67, v66);
							break 'b12;
						} else {
							(v70, v71) = (v59, v58);
							break 'b12;
						}
					}
					v72 = bic_r(v46, v70);
					v73 = any(&v72);
					if v73 {
						v77 = bsl_r(v72, and_r(add_r(v47, splat(1u32 as u32)), splat(v43 as u32)), v47);
						if v73 {
							(v46, v47, v48, v49) = (v72, v77, v71, v70);
							continue 'l9;
						} else {
							v27 = v71;
							break 'b5;
						}
					} else {
						v27 = v71;
						break 'b5;
					}
				}
			}
		} else {
			v25 = i077fb1a97d34f81d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, a1, a2, v14);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `po_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c2f3a7118f593a0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	v0 = k;
	v13 = fla(cx.fp as u64 + 8448, 216);
	cpy(at((cx.fp as u64 + 8448), iota(0), 216), l64(a0), &v0, 176);
	v15 = fla(cx.fp as u64 + 8624, 216);
	v16 = lda_u64(a1, v0);
	v18 = eq64(v16, splat64(18446744073709551615u64 as u64));
	v19 = bic_r(v0, v18);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v19, (lo::<1, 2>(v16)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8624)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 8628, 216);
	v25 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v27 = eq64(v25, splat64(18446744073709551615u64 as u64));
	v28 = bic_r(v0, v27);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v28, (lo::<1, 2>(v25)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8628)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 8632, 216);
	v34 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v36 = eq64(v34, splat64(18446744073709551615u64 as u64));
	v37 = bic_r(v0, v36);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v37, (lo::<1, 2>(v34)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8632)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 8636, 216);
	v43 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v45 = eq64(v43, splat64(18446744073709551615u64 as u64));
	v46 = bic_r(v0, v45);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v46, (lo::<1, 2>(v43)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8636)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 8640, 216);
	v52 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v54 = eq64(v52, splat64(18446744073709551615u64 as u64));
	v55 = bic_r(v0, v54);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v55, (lo::<1, 2>(v52)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8640)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v59 = fla(cx.fp as u64 + 8644, 216);
	v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v63 = eq64(v61, splat64(18446744073709551615u64 as u64));
	v64 = bic_r(v0, v63);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v64, (lo::<1, 2>(v61)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8644)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v68 = fla(cx.fp as u64 + 8648, 216);
	v70 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v72 = eq64(v70, splat64(18446744073709551615u64 as u64));
	v73 = bic_r(v0, v72);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v73, (lo::<1, 2>(v70)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8648)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v77 = fla(cx.fp as u64 + 8652, 216);
	v79 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v81 = eq64(v79, splat64(18446744073709551615u64 as u64));
	v82 = bic_r(v0, v81);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v82, (lo::<1, 2>(v79)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8652)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v86 = fla(cx.fp as u64 + 8656, 216);
	v88 = lda_u64(add64(a1, splat64(64u64 as u64)), v0);
	v90 = eq64(v88, splat64(18446744073709551615u64 as u64));
	v91 = bic_r(v0, v90);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v91, (lo::<1, 2>(v88)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v95 = fla(cx.fp as u64 + 15360, 216);
	cpy(at((cx.fp as u64 + 15360), iota(0), 216), at((cx.fp as u64 + 8448), iota(0), 216), &v0, 216);
	return ;
}

/// `po_line_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c4fbdddbf84b685(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) {
	let mut v3: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v95: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	'b3: {
		v3 = k;
		v21 = fla(cx.fp as u64 + 8192, 64);
		{ let i = words1(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64 + 8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v23 = fla(cx.fp as u64 + 8200, 64);
		{ let i = words1(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64 + 8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v25 = fla(cx.fp as u64 + 8208, 64);
		{ let i = words1(iota(0)); stj_u64(v3, a3, |j| (((cx.fp as u64 + 8208)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 8216, 64);
		v30 = lda_u32(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 1]))), v3);
		{ let i = words1(iota(0)); stj_u64(v3, sx64(v30), |j| (((cx.fp as u64 + 8216)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v34 = fla(cx.fp as u64 + 8224, 64);
		v38 = lda_u32(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		{ let i = words1(iota(0)); stj_u64(v3, sx64(v38), |j| (((cx.fp as u64 + 8224)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v42 = add64(a0, splat64(176u64 as u64));
		v43 = lda_u32(v42, v3);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u32(v42, v46);
			v50 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
			v51 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
			v52 = (words1(v49)[first(&v46)] as u32);
			v53 = i0f59fbc9b3217bb5(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, a0, v52, v50, v51);
			v54 = bsl_r(v46, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = fla(cx.fp as u64 + 8232, 64);
		v60 = ceq_r(v57, splat(4294967295u32 as u32));
		v61 = bic_r(v3, v60);
		v62 = any(&v61);
		if v62 {
			v64 = lda_u32(v42, v61);
			v65 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v61, a0, v64, v57, splat(2u32 as u32));
			v66 = bsl_w(v61, v65, splat64((0i64 as i64) as u64));
			v69 = v66;
			break 'b6;
		} else {
			v69 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	{ let i = words1(iota(0)); stj_u64(v3, v69, |j| (((cx.fp as u64 + 8232)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = fla(cx.fp as u64 + 8240, 64);
	v75 = lda_u32(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v77 = ceq_r(v75, splat(2u32 as u32));
	v78 = bic_r(v3, v77);
	{ let i = words1(iota(0)); stj_u32(v3, bsl_r(v78, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v81 = fla(cx.fp as u64 + 8248, 64);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((cx.fp as u64 + 8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v85 = fla(cx.fp as u64 + 8244, 64);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
	v88 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
	v89 = ieb93a7cf9d418c1e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v87, v88, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
	(v91, v92) = (v3, v89);
	'l7: loop {
		'b12: {
			v93 = any(&v91);
			if v93 {
				v99 = cne_r(v92, splat(4294967295u32 as u32));
				v100 = and_r(v91, v99);
				v101 = any(&v100);
				if v101 {
					v104 = ld_u32(((cx.fp as u64 + 8244)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v100, add_r(v104, splat(1u32 as u32)), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v101 {
						v109 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
						v110 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
						v111 = add64(a0, splat64(180u64 as u64));
						v112 = lda_u32(v111, v100);
						v113 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, a0, v112, v92, splat(2u32 as u32));
						v114 = lda_u32(v111, v100);
						v115 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, a0, v114, v92, splat(3u32 as u32));
						v116 = ieb93a7cf9d418c1e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v100, a0, v109, v110, splat(if false { u32::MAX } else { 0 }), v113, v115);
						v117 = bsl_r(v100, v116, v92);
						(v91, v92) = (v100, v117);
						continue 'l7;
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
		v95 = fla(cx.fp as u64 + 10752, 64);
		cpy(at((cx.fp as u64 + 10752), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v3, 64);
		return ;
	}
}

/// `ord_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c71540e53d6baf7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v55: bool;
	let mut v117: u32;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v114: R<2>;
	v2 = k;
	v19 = (cx.fp as u64 + 6144);
	{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v19 as u64) as *mut u8, 16); }
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v22);
	v24 = fla(cx.fp as u64 + 6912, 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = fla(cx.fp as u64 + 11520, 80);
	i74a805bde1a97b90(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v26);
	v29 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v32 = fla(cx.fp as u64 + 7008, 144);
	v33 = (cx.fp as u64 + 6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v34 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v37 = 0u32;
	'l1: loop {
		'b6: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			v44 = splat(if ((v37 < v42)) { u32::MAX } else { 0 });
			v45 = and_r(v2, v44);
			v46 = bic_r(v2, v44);
			v47 = (((base_on(&v45, (v19 as u64)) as u64)) as *const u64).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v2, splat((if any(&v46) { 0u32 } else { ((((v47.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32)) }) as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v55 = any(&v2);
			if v55 {
				v117 = v37.wrapping_add(1u32);
				if v55 {
					if ((v117 < 4u32)) {
						v37 = v117;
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
		v57 = fla(cx.fp as u64 + 7016, 144);
		v58 = (cx.fp as u64 + 6156);
		v59 = (((v58 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v59 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v61 = fla(cx.fp as u64 + 7048, 144);
		v62 = (((v58 as u64)) as *const u32).read_unaligned();
		v63 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v65 = fla(cx.fp as u64 + 19552, 104);
		v66 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v67 = add64(v63, splat64(80u64 as u64));
		v68 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v69 = i1c1b166ce79aa1be(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v23, splat(v62 as u32), v68, v67);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v69, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v72 = fla(cx.fp as u64 + 7020, 144);
		v73 = fla(cx.fp as u64 + 6960, 144);
		v74 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v75 = fla(cx.fp as u64 + 6956, 144);
		v76 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v74, v76), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v79 = fla(cx.fp as u64 + 7024, 144);
		v80 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v80, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v85 = fla(cx.fp as u64 + 7028, 144);
		v87 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(384u32.wrapping_add(((v87 as u32))) as u32), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v91 = fla(cx.fp as u64 + 7032, 144);
		v92 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v92, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v95 = fla(cx.fp as u64 + 7036, 144);
		v96 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v97 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v99 = add_r(mul_r(splat(4u32 as u32), v97), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v96, and_r(v99, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v104 = fla(cx.fp as u64 + 7040, 144);
		v105 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v106 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v105, mul_r(splat(8u32 as u32), v106)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v110 = fla(cx.fp as u64 + 7044, 144);
		v111 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v111, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v114 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ca226878191b49a(cx: Cx) {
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
	i0a4cf0f589a80e10(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cb7b0f78eb82041(cx: Cx) {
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
	ifd63d19d5828ecd9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_scans`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cb996fdbb2e45f4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v21 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v2);
				v22 = cne_r(v21, splat(1u32 as u32));
				v24 = and_r(v22, cne_r(v21, splat(2u32 as u32)));
				v25 = v24;
				v26 = bic_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					v36 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v26);
					v39 = bsl_r(v26, cne_r(and_r(v36, splat(255u32 as u32)), splat(255u32 as u32)), v24);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v24;
					break 'b6;
				}
			}
			'b9: {
				v43 = v42;
				v44 = bic_r(v2, v43);
				v45 = any(&v44);
				if v45 {
					v50 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v44);
					v54 = bsl_r(v44, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v42);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v42;
					break 'b9;
				}
			}
			v58 = v57;
			v59 = and_r(v2, v58);
			v60 = bic_r(v2, v59);
			v61 = any(&v60);
			if v61 {
				v66 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v60);
				(v69, v70, v71, v72) = (v60, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v59);
				'l12: loop {
					'b17: {
						v73 = any(&v69);
						if v73 {
							v81 = clt_r(v70, v66);
							v82 = and_r(v69, v81);
							v83 = any(&v82);
							if v83 {
								v92 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v70)))), R([vdupq_n_u32(0); 1]))), v82);
								v93 = ceq_r(v92, splat(2u32 as u32));
								v95 = orr_r(v93, ceq_r(v92, splat(4u32 as u32)));
								v98 = orr_r(v95, ceq_r(v92, splat(5u32 as u32)));
								v99 = and_r(v82, v98);
								v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v71);
								v101 = orr_r(v72, v99);
								v102 = bic_r(v82, v101);
								v103 = any(&v102);
								if v103 {
									v107 = bsl_r(v102, add_r(v70, splat(1u32 as u32)), v70);
									(v69, v70, v71, v72) = (v102, v107, v100, v101);
									continue 'l12;
								} else {
									(v75, v76) = (v101, v100);
									break 'b17;
								}
							} else {
								(v75, v76) = (v72, v71);
								break 'b17;
							}
						} else {
							(v75, v76) = (v72, v71);
							break 'b17;
						}
					}
					v77 = bic_r(v60, v75);
					v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v76);
					v31 = v78;
					break 'b5;
				}
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = i5d63085b92fbd178(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cb9e34412f77df3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cc2894c2ac8ef83(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v145: u32;
	let mut v148: u32;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v145 = i793f7625d79e2902(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cf1b1b55dd30a60(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v23: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = ic9bdc4d26e75bedf(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cf66cb07eb066cf(cx: Cx) {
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
	i176bcb7e7d8945d9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d20c72318ee4d3f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: R<1>, a4: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v88: R<1>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v127: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (cx.fp as u64 + 6656);
		v20 = (cx.fp as u64 + 9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64 + 9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64 + 10240);
		{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v32 = (cx.fp as u64 + 6912);
		{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v32 as u64) as *mut u8, 8); }
		{ let f = [(v32 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v19 as u64) as *mut u8, 8); }
		v35 = (cx.fp as u64 + 7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v46 = (cx.fp as u64 + 7424);
		{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v46 as u64) as *mut u8, 8); }
		{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 8); }
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = (cx.fp as u64 + 6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				(((a4 as u64)) as *mut u32).write_unaligned(v64);
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = i3e95ce1fd149c335(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v61, a0, splat(v78 as u32), a3, splat(v80 as u32));
					v82 = i7f98875779d67fd5(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v61, a0, v75, v77, v81);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v102);
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (cx.fp as u64 + 7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = i3e95ce1fd149c335(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, a0, splat(v117 as u32), a3, splat(v119 as u32));
							v121 = i7f98875779d67fd5(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v96, a0, v114, v116, v120);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					(((a4 as u64)) as *mut u32).write_unaligned(v144);
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = i3e95ce1fd149c335(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v140, a0, splat(v146 as u32), a3, splat(v148 as u32));
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = i7f98875779d67fd5(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v150, v152, v149);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (cx.fp as u64 + 7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = i7f98875779d67fd5(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v157, v158, v149);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d2663e648eaa1c0(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64 + 1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64 + 1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64 + 1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64 + 1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64 + 2560);
	{ let f = [(v18 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v45 as u64) as *mut u8, 24); }
	return ;
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d353f41e2762e28(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73728);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 38144, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 41472, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v95, 104);
				v166 = fla(cx.fp as u64 + 44800, 360);
				v167 = (l64(v113)[first(&v95)] as u64);
				v169 = eq64(v113, splat64(v167 as u64));
				v170 = bic_r(v95, v169);
				v171 = orr_r(v153, v170);
				v173 = splat(if ((v136 == v136)) { u32::MAX } else { 0 });
				v174 = bic_r(v95, v173);
				v175 = orr_r(v171, v174);
				v176 = (l64(v137)[first(&v95)] as u64);
				v178 = eq64(v137, splat64(v176 as u64));
				v179 = bic_r(v95, v178);
				v180 = orr_r(v175, v179);
				v181 = any(&v180);
				if v181 {
					i5b8355b32244959c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v95, 360);
					break 'b19;
				} else {
					ia1804b4e80325550(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v150, v167, v136, v176);
					v188 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v95, 360);
					break 'b19;
				}
			}
			ie2f81bb1675b708c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v166, splat64(v136 as u64), v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_f17_length`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d39538ec176f253(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ief709f31211f362a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = ia384f51661950c24(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 2u32, 3u32, a3);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i1907a5601c06e45f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

