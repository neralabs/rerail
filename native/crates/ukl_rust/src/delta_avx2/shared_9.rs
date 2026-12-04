//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i118319c32072f90e(cx: Cx) {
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
	i3f2007b8cf7a9b1f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i121153dbde32d679(cx: Cx) {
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
	i850d78e2ceca80f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i121777a62bb7c926(cx: Cx) {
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
	i425b9d9a2c46b0ab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i122a8681f01eb79b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v14: R<1>;
	let mut v23: u32;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: u32;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v198: R<2>;
	let mut v201: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v246: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v286: u64;
	let mut v289: u64;
	let mut v292: u64;
	let mut v297: u32;
	let mut v305: u32;
	let mut v313: u32;
	let mut v316: u64;
	let mut v317: R<2>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v329: u32;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<1>;
	let mut v351: u64;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v357: R<1>;
	let mut v359: R<1>;
	v14 = k;
	v23 = 0u32;
	v41 = (l64(a0)[first(&v14)] as u64);
	v43 = eq64(a0, splat64(v41 as u64));
	v44 = bic_r(v14, v43);
	v45 = (l64(a1)[first(&v14)] as u64);
	v47 = eq64(a1, splat64(v45 as u64));
	v48 = bic_r(v14, v47);
	v49 = orr_r(v44, v48);
	v50 = (l64(a3)[first(&v14)] as u64);
	v52 = eq64(a3, splat64(v50 as u64));
	v53 = bic_r(v14, v52);
	v54 = orr_r(v49, v53);
	v55 = any(&v54);
	if v55 {
		v57 = add64(a0, splat64(184u64 as u64));
		v58 = lda_u64(v57, v14);
		v60 = lda_u32(add64(v58, splat64(0u64 as u64)), v14);
		v61 = lda_u64(a1, v14);
		v63 = lda_u32(add64(v61, splat64(0u64 as u64)), v14);
		v64 = lda_u64(a1, v14);
		v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v14);
		v67 = sub_r(v63, v66);
		(v71, v72, v73) = (v14, splat(0u32 as u32), splat(v23 as u32));
		'l3: loop {
			'b8: {
				v74 = any(&v71);
				if v74 {
					v118 = clt_r(v72, v60);
					v119 = and_r(v71, v118);
					v120 = any(&v119);
					if v120 {
						v123 = fla(cx.fp as u64 + 13824, 64);
						v126 = add64(v123, mul64(cat_w(v72, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v127 = lda_u64(v57, v119);
						v131 = lda_u8(add64(v127, cat_w(add_r(splat(32u32 as u32), v72), R([vdupq_n_u32(0); 1]))), v119);
						v134 = ceq_r(v131, splat(1u32 as u32));
						v135 = and_r(v119, v134);
						v136 = bic_r(v119, v134);
						v138 = bsl_r(v136, splat(65540u32 as u32), bsl_r(v135, splat(8u32 as u32), v73));
						sta_u32(v126, v119, v138);
						if v120 {
							v143 = bsl_r(v119, add_r(v72, splat(1u32 as u32)), v72);
							(v71, v72, v73) = (v119, v143, v138);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v76 = (cx.fp as u64 + 15872);
			core::ptr::write_bytes((v76 as u64) as *mut u8, 0, 24);
			(((v76 as u64)) as *mut u32).write_unaligned(65540u32);
			v79 = (cx.fp as u64 + 15876);
			(((v79 as u64)) as *mut u32).write_unaligned(8u32);
			v81 = (cx.fp as u64 + 15880);
			(((v81 as u64)) as *mut u32).write_unaligned(4u32);
			v83 = (cx.fp as u64 + 15884);
			(((v83 as u64)) as *mut u32).write_unaligned(4u32);
			v85 = (cx.fp as u64 + 15888);
			(((v85 as u64)) as *mut u32).write_unaligned(4u32);
			v87 = (cx.fp as u64 + 15892);
			(((v87 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = (cx.fp as u64 + 16640);
			core::ptr::write_bytes((v89 as u64) as *mut u8, 0, 8);
			(((v89 as u64)) as *mut u32).write_unaligned(65540u32);
			v92 = (cx.fp as u64 + 16644);
			(((v92 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = fla(cx.fp as u64 + 13824, 64);
			v95 = lda_u64(v57, v14);
			v97 = lda_u8(add64(v95, splat64(48u64 as u64)), v14);
			v98 = v97;
			v99 = (words1(v60)[first(&v14)] as u32);
			v100 = (words1(v98)[first(&v14)] as u32);
			v101 = (words1(v66)[first(&v14)] as u32);
			v102 = i3681c91e37f99733(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v94, v99, v100, v101);
			v103 = (words1(v63)[first(&v14)] as u32);
			v104 = ifeff1412980de349(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v76, 6u32, 0u32, v103);
			v105 = (words1(v67)[first(&v14)] as u32);
			v106 = ifeff1412980de349(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v89, 2u32, 0u32, v105);
			v107 = ceq_r(v102, splat(4294967295u32 as u32));
			v109 = orr_r(v107, ceq_r(v104, splat(4294967295u32 as u32)));
			v112 = orr_r(v109, ceq_r(v106, splat(4294967295u32 as u32)));
			v113 = and_r(v14, v112);
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b17: {
					v146 = add64(a0, splat64(200u64 as u64));
					v147 = lda_u32(v146, v114);
					v149 = cne_r(v147, splat(4294967295u32 as u32));
					v150 = and_r(v114, v149);
					v151 = any(&v150);
					if v151 {
						'b18: {
							v154 = fla(cx.fp as u64 + 17664, 80);
							v155 = lda_u32(v146, v150);
							v156 = fla(cx.fp as u64 + 20224, 80);
							v157 = (l64(a0)[first(&v150)] as u64);
							v159 = eq64(a0, splat64(v157 as u64));
							v160 = bic_r(v150, v159);
							v161 = any(&v160);
							if v161 {
								ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v150, a0, v155);
								v172 = fla(cx.fp as u64 + 34304, 80);
								cpy(at((cx.fp as u64 + 20224), iota(0), 80), at((cx.fp as u64 + 34304), iota(0), 80), &v150, 80);
								break 'b18;
							} else {
								i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v150, v157, v155);
								v176 = fla(cx.fp as u64 + 34304, 80);
								cpy(at((cx.fp as u64 + 20224), iota(0), 80), at((cx.fp as u64 + 34304), iota(0), 80), &v150, 80);
								break 'b18;
							}
						}
						cpy(at((cx.fp as u64 + 17664), iota(0), 80), at((cx.fp as u64 + 20224), iota(0), 80), &v150, 80);
						v180 = lda_u32(v146, v150);
						v181 = lda_u32(v146, v150);
						v182 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v150, a0, v181);
						v184 = lda_u64(add64(v182, splat64(336u64 as u64)), v150);
						v185 = lo::<1, 2>(v184);
						v186 = fla(cx.fp as u64 + 17712, 80);
						v187 = ld_u32(((cx.fp as u64 + 17712)) as *const u8, iota(0), 80);
						v188 = add_r(v102, splat(8u32 as u32));
						{ let i = words1(v188); stj_u32(v150, v187, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v192 = add_r(v102, splat(208u32 as u32));
						{ let i = words1(v192); stj_u32(v150, v180, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v196 = add_r(v102, splat(144u32 as u32));
						v198 = add64(splat64(a2 as u64), cat_w(v196, R([vdupq_n_u32(0); 1])));
						{ let i = words1(v196); stj_u64(v150, cat_w(v185, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v201 = add_r(v102, splat(4u32 as u32));
						v203 = add64(splat64(a2 as u64), cat_w(v201, R([vdupq_n_u32(0); 1])));
						v204 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v150, v201), 1);
						{ let i = words1(v201); stj_u32(v150, orr_r(v204, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b21: {
					v164 = fla(cx.fp as u64 + 17664, 216);
					v165 = (l64(a0)[first(&v114)] as u64);
					v167 = eq64(a0, splat64(v165 as u64));
					v168 = bic_r(v114, v167);
					v169 = any(&v168);
					if v169 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v114, a0);
						v209 = fla(cx.fp as u64 + 40960, 216);
						cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 40960), iota(0), 216), &v114, 216);
						break 'b21;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v114, v165);
						v213 = fla(cx.fp as u64 + 40960, 216);
						cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 40960), iota(0), 216), &v114, 216);
						break 'b21;
					}
				}
				'b24: {
					v216 = ld_u32(((cx.fp as u64 + 17664)) as *const u8, iota(0), 216);
					v217 = (((cx.fp as u64 + 17664).wrapping_add(first(&v114) as u64 * 216)) as *const u32).read_unaligned();
					v218 = i7c10bbdaf464dae7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v114, a2, a5, 1u32, v102, v217, true);
					v219 = ceq_r(v218, R([vdupq_n_u32(0); 1]));
					v220 = v219;
					v221 = bic_r(v114, v220);
					v222 = any(&v221);
					if v222 {
						v224 = i7c10bbdaf464dae7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v221, a2, a5, 1u32, v104, 0u32, false);
						v226 = bsl_r(v221, ceq_r(v224, R([vdupq_n_u32(0); 1])), v219);
						v229 = v226;
						break 'b24;
					} else {
						v229 = v219;
						break 'b24;
					}
				}
				'b27: {
					v230 = v229;
					v231 = bic_r(v114, v230);
					v232 = any(&v231);
					if v232 {
						v234 = i7c10bbdaf464dae7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v231, a2, a5, 1u32, v106, 0u32, false);
						v236 = bsl_r(v231, ceq_r(v234, R([vdupq_n_u32(0); 1])), v229);
						v239 = v236;
						break 'b27;
					} else {
						v239 = v229;
						break 'b27;
					}
				}
				v240 = v239;
				v241 = and_r(v114, v240);
				v242 = orr_r(v113, v241);
				v243 = bic_r(v114, v242);
				v244 = any(&v243);
				if v244 {
					'b32: {
						v246 = lda_u64(v57, v243);
						v248 = lda_u32(add64(v246, splat64(12u64 as u64)), v243);
						v249 = cne_r(v248, splat(0u32 as u32));
						v250 = ceq_r(v249, R([vdupq_n_u32(0); 1]));
						v251 = v250;
						v252 = and_r(v243, v251);
						v253 = any(&v252);
						if v253 {
							v256 = (words1(v66)[first(&v252)] as u32);
							v257 = i227da738488c83bd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v252, a2, a5, 1u32, v102, v256);
							v259 = bsl_r(v252, ceq_r(v257, R([vdupq_n_u32(0); 1])), v250);
							v262 = v259;
							break 'b32;
						} else {
							v262 = v250;
							break 'b32;
						}
					}
					'b35: {
						v263 = v262;
						v264 = bic_r(v243, v263);
						v265 = any(&v264);
						if v265 {
							v267 = (words1(v67)[first(&v264)] as u32);
							v268 = i227da738488c83bd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v264, a2, a5, 1u32, v106, v267);
							v270 = bsl_r(v264, ceq_r(v268, R([vdupq_n_u32(0); 1])), v262);
							v273 = v270;
							break 'b35;
						} else {
							v273 = v262;
							break 'b35;
						}
					}
					v274 = v273;
					v275 = and_r(v243, v274);
					v276 = orr_r(v242, v275);
					v277 = bic_r(v243, v276);
					v278 = any(&v277);
					if v278 {
						'b41: {
							(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
							(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
							(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
							v286 = a2.wrapping_add(336u64);
							(((v286 as u64)) as *mut u64).write_unaligned((l64(cat_w(v102, R([vdupq_n_u32(0); 1])))[last(&v277)] as u64));
							v289 = a2.wrapping_add(344u64);
							(((v289 as u64)) as *mut u64).write_unaligned((l64(cat_w(v104, R([vdupq_n_u32(0); 1])))[last(&v277)] as u64));
							v292 = a2.wrapping_add(352u64);
							(((v292 as u64)) as *mut u64).write_unaligned((l64(cat_w(v106, R([vdupq_n_u32(0); 1])))[last(&v277)] as u64));
							if v278 {
								v297 = 360u32;
								'l40: loop {
									(((a2.wrapping_add(((v297 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v278 {
										v305 = v297.wrapping_add(4u32);
										if v278 {
											if ((v305 < 432u32)) {
												v297 = v305;
												continue 'l40;
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								}
							} else {
								break 'b41;
							}
						}
						'b49: {
							if v278 {
								v313 = 0u32;
								'l48: loop {
									v316 = a2.wrapping_add(((432u32.wrapping_add(v313) as u64)));
									v317 = lda_u64(v57, v277);
									v320 = lda_u32(add64(v317, splat64(((v313 as u64)) as u64)), v277);
									(((v316 as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v277)] as u32));
									if v278 {
										v329 = v313.wrapping_add(4u32);
										if v278 {
											if ((v329 < 128u32)) {
												v313 = v329;
												continue 'l48;
											} else {
												break 'b49;
											}
										} else {
											break 'b49;
										}
									} else {
										break 'b49;
									}
								}
							} else {
								break 'b49;
							}
						}
						'b60: {
							v323 = v249;
							v324 = and_r(v277, v323);
							v325 = any(&v324);
							if v325 {
								v337 = (words1(v66)[first(&v324)] as u32);
								v338 = i32d4b37b1b3f8829(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v324, a0, a2, v337, a5);
								v340 = ceq_r(v338, splat(4294967295u32 as u32));
								v341 = and_r(v324, v340);
								v342 = orr_r(v276, v341);
								v343 = bic_r(v324, v342);
								v344 = any(&v343);
								if v344 {
									v351 = a2.wrapping_add(392u64);
									(((v351 as u64)) as *mut u64).write_unaligned((l64(cat_w(v338, R([vdupq_n_u32(0); 1])))[last(&v343)] as u64));
									v347 = v342;
									break 'b60;
								} else {
									v347 = v342;
									break 'b60;
								}
							} else {
								v347 = v276;
								break 'b60;
							}
						}
						v348 = bic_r(v277, v347);
						v349 = any(&v348);
						if v349 {
							v357 = lda_u32(add64(a3, splat64(32u64 as u64)), v348);
							v359 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v348, a5, a4, cat_w(v357, R([vdupq_n_u32(0); 1])));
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
	} else {
		i64d9b50cccaa6761(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, v41, v45, a2, v50, a4, a5);
		return ;
	}
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i129c13b0583c1286(cx: Cx) {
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
	id71cd3d8141a1157(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_work`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12a34647b03590e1(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v24: R<1>;
	let mut v27: u64;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v117: R<2>;
	let mut v122: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v138: R<2>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v162: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v178: R<2>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v202: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v218: R<2>;
	let mut v230: bool;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v242: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v258: R<2>;
	let mut v270: bool;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v282: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v304: R<1>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v298: R<2>;
	let mut v310: bool;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v337: R<2>;
	let mut v322: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v338: R<2>;
	let mut v350: bool;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v377: R<2>;
	let mut v362: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v378: R<2>;
	let mut v390: bool;
	let mut v392: R<2>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v417: R<2>;
	let mut v402: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: R<1>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v418: R<2>;
	let mut v430: bool;
	let mut v432: R<2>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v442: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v464: R<1>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v458: R<2>;
	let mut v470: bool;
	let mut v472: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v497: R<2>;
	let mut v482: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v504: R<1>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v498: R<2>;
	let mut v510: bool;
	let mut v512: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v526: R<1>;
	let mut v527: R<2>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v537: R<2>;
	let mut v522: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v544: R<1>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v538: R<2>;
	let mut v550: bool;
	let mut v552: R<2>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v561: R<2>;
	let mut v564: R<2>;
	let mut v566: R<1>;
	let mut v567: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v577: R<2>;
	let mut v562: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v584: R<1>;
	let mut v586: R<2>;
	let mut v589: R<2>;
	let mut v578: R<2>;
	let mut v590: bool;
	let mut v592: R<2>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v606: R<1>;
	let mut v607: R<2>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v617: R<2>;
	let mut v602: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v624: R<1>;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v618: R<2>;
	let mut v630: bool;
	let mut v632: R<2>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v646: R<1>;
	let mut v647: R<2>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v657: R<2>;
	let mut v642: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v664: R<1>;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v658: R<2>;
	let mut v670: bool;
	let mut v672: R<2>;
	let mut v674: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v686: R<1>;
	let mut v687: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v697: R<2>;
	let mut v682: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v704: R<1>;
	let mut v706: R<2>;
	let mut v709: R<2>;
	let mut v698: R<2>;
	let mut v710: bool;
	let mut v712: R<2>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v721: R<2>;
	let mut v724: R<2>;
	let mut v726: R<1>;
	let mut v727: R<2>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v737: R<2>;
	let mut v722: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v744: R<1>;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v738: R<2>;
	let mut v750: bool;
	let mut v752: R<2>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v761: R<2>;
	let mut v764: R<2>;
	let mut v766: R<1>;
	let mut v767: R<2>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v777: R<2>;
	let mut v762: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v784: R<1>;
	let mut v786: R<2>;
	let mut v789: R<2>;
	let mut v778: R<2>;
	let mut v790: bool;
	let mut v792: R<2>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v801: R<2>;
	let mut v804: R<2>;
	let mut v806: R<1>;
	let mut v807: R<2>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v817: R<2>;
	let mut v802: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v824: R<1>;
	let mut v826: R<2>;
	let mut v829: R<2>;
	let mut v818: R<2>;
	let mut v830: bool;
	let mut v832: R<2>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v846: R<1>;
	let mut v847: R<2>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v857: R<2>;
	let mut v842: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v864: R<1>;
	let mut v866: R<2>;
	let mut v869: R<2>;
	let mut v858: R<2>;
	let mut v870: bool;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	'b5: {
		v24 = k;
		v27 = 0u64;
		v51 = (l64(a0)[first(&v24)] as u64);
		v53 = eq64(a0, splat64(v51 as u64));
		v54 = bic_r(v24, v53);
		v55 = any(&v54);
		if v55 {
			v57 = lda_u64(a0, v24);
			v58 = lda_u64(v57, v24);
			v59 = lda_u64(a0, v24);
			v60 = add64(v59, splat64(8u64 as u64));
			v64 = add64(v60, mul64(sub64(v58, splat64(1u64 as u64)), splat64(32u64 as u64)));
			v65 = eq64(v58, splat64(0u64 as u64));
			v66 = v65;
			v67 = bic_r(v24, v66);
			v68 = lda_u32(v64, v67);
			v71 = orr_r(v65, cne_r(v68, splat(4294967295u32 as u32)));
			v72 = and_r(v24, v71);
			v73 = bic_r(v24, v72);
			v74 = any(&v73);
			if v74 {
				'b8: {
					v80 = add64(a0, splat64(168u64 as u64));
					v81 = lda_u64(v80, v73);
					v83 = lda_u32(add64(v81, splat64(0u64 as u64)), v73);
					v84 = add64(v64, splat64(16u64 as u64));
					v85 = lda_u64(v84, v73);
					v89 = ceq_r(v83, (lo::<1, 2>(shr64(v85, (32u64 as u32) % 64))));
					v90 = and_r(v73, v89);
					v91 = bic_r(v73, v89);
					v92 = any(&v90);
					if v92 {
						v96 = lda_u64(add64(a0, splat64(8u64 as u64)), v90);
						v97 = lda_u64(v80, v90);
						v99 = lda_u32(add64(v97, splat64(4u64 as u64)), v90);
						v101 = sub64(v96, cat_w(v99, R([vdupq_n_u32(0); 1])));
						v104 = v101;
						break 'b8;
					} else {
						v104 = splat64(v27 as u64);
						break 'b8;
					}
				}
				'b13: {
					v105 = any(&v91);
					if v105 {
						'b16: {
							v107 = lda_u64(v80, v91);
							v109 = lda_u32(add64(v107, splat64(0u64 as u64)), v91);
							v111 = ceq_r(v109, splat(0u32 as u32));
							v112 = bic_r(v91, v111);
							v113 = any(&v112);
							if v113 {
								'b17: {
									v124 = lda_u64(v80, v112);
									v126 = lda_u32(add64(v124, splat64(8u64 as u64)), v112);
									v127 = lda_u64(v84, v112);
									v131 = ceq_r(v126, (lo::<1, 2>(shr64(v127, (32u64 as u32) % 64))));
									v132 = and_r(v112, v131);
									v133 = bic_r(v112, v131);
									v134 = any(&v132);
									if v134 {
										v141 = lda_u64(add64(a0, splat64(16u64 as u64)), v132);
										v142 = lda_u64(v80, v132);
										v144 = lda_u32(add64(v142, splat64(12u64 as u64)), v132);
										v146 = sub64(v141, cat_w(v144, R([vdupq_n_u32(0); 1])));
										v149 = v146;
										break 'b17;
									} else {
										v149 = splat64(v27 as u64);
										break 'b17;
									}
								}
								'b22: {
									v150 = any(&v133);
									if v150 {
										'b25: {
											v152 = lda_u64(v80, v133);
											v154 = lda_u32(add64(v152, splat64(8u64 as u64)), v133);
											v156 = ceq_r(v154, splat(0u32 as u32));
											v157 = bic_r(v133, v156);
											v158 = any(&v157);
											if v158 {
												'b26: {
													v164 = lda_u64(v80, v157);
													v166 = lda_u32(add64(v164, splat64(16u64 as u64)), v157);
													v167 = lda_u64(v84, v157);
													v171 = ceq_r(v166, (lo::<1, 2>(shr64(v167, (32u64 as u32) % 64))));
													v172 = and_r(v157, v171);
													v173 = bic_r(v157, v171);
													v174 = any(&v172);
													if v174 {
														v181 = lda_u64(add64(a0, splat64(24u64 as u64)), v172);
														v182 = lda_u64(v80, v172);
														v184 = lda_u32(add64(v182, splat64(20u64 as u64)), v172);
														v186 = sub64(v181, cat_w(v184, R([vdupq_n_u32(0); 1])));
														v189 = v186;
														break 'b26;
													} else {
														v189 = splat64(v27 as u64);
														break 'b26;
													}
												}
												'b31: {
													v190 = any(&v173);
													if v190 {
														'b34: {
															v192 = lda_u64(v80, v173);
															v194 = lda_u32(add64(v192, splat64(16u64 as u64)), v173);
															v196 = ceq_r(v194, splat(0u32 as u32));
															v197 = bic_r(v173, v196);
															v198 = any(&v197);
															if v198 {
																'b35: {
																	v204 = lda_u64(v80, v197);
																	v206 = lda_u32(add64(v204, splat64(24u64 as u64)), v197);
																	v207 = lda_u64(v84, v197);
																	v211 = ceq_r(v206, (lo::<1, 2>(shr64(v207, (32u64 as u32) % 64))));
																	v212 = and_r(v197, v211);
																	v213 = bic_r(v197, v211);
																	v214 = any(&v212);
																	if v214 {
																		v221 = lda_u64(add64(a0, splat64(32u64 as u64)), v212);
																		v222 = lda_u64(v80, v212);
																		v224 = lda_u32(add64(v222, splat64(28u64 as u64)), v212);
																		v226 = sub64(v221, cat_w(v224, R([vdupq_n_u32(0); 1])));
																		v229 = v226;
																		break 'b35;
																	} else {
																		v229 = splat64(v27 as u64);
																		break 'b35;
																	}
																}
																'b40: {
																	v230 = any(&v213);
																	if v230 {
																		'b43: {
																			v232 = lda_u64(v80, v213);
																			v234 = lda_u32(add64(v232, splat64(24u64 as u64)), v213);
																			v236 = ceq_r(v234, splat(0u32 as u32));
																			v237 = bic_r(v213, v236);
																			v238 = any(&v237);
																			if v238 {
																				'b44: {
																					v244 = lda_u64(v80, v237);
																					v246 = lda_u32(add64(v244, splat64(32u64 as u64)), v237);
																					v247 = lda_u64(v84, v237);
																					v251 = ceq_r(v246, (lo::<1, 2>(shr64(v247, (32u64 as u32) % 64))));
																					v252 = and_r(v237, v251);
																					v253 = bic_r(v237, v251);
																					v254 = any(&v252);
																					if v254 {
																						v261 = lda_u64(add64(a0, splat64(40u64 as u64)), v252);
																						v262 = lda_u64(v80, v252);
																						v264 = lda_u32(add64(v262, splat64(36u64 as u64)), v252);
																						v266 = sub64(v261, cat_w(v264, R([vdupq_n_u32(0); 1])));
																						v269 = v266;
																						break 'b44;
																					} else {
																						v269 = splat64(v27 as u64);
																						break 'b44;
																					}
																				}
																				'b49: {
																					v270 = any(&v253);
																					if v270 {
																						'b52: {
																							v272 = lda_u64(v80, v253);
																							v274 = lda_u32(add64(v272, splat64(32u64 as u64)), v253);
																							v276 = ceq_r(v274, splat(0u32 as u32));
																							v277 = bic_r(v253, v276);
																							v278 = any(&v277);
																							if v278 {
																								'b53: {
																									v284 = lda_u64(v80, v277);
																									v286 = lda_u32(add64(v284, splat64(40u64 as u64)), v277);
																									v287 = lda_u64(v84, v277);
																									v291 = ceq_r(v286, (lo::<1, 2>(shr64(v287, (32u64 as u32) % 64))));
																									v292 = and_r(v277, v291);
																									v293 = bic_r(v277, v291);
																									v294 = any(&v292);
																									if v294 {
																										v301 = lda_u64(add64(a0, splat64(48u64 as u64)), v292);
																										v302 = lda_u64(v80, v292);
																										v304 = lda_u32(add64(v302, splat64(44u64 as u64)), v292);
																										v306 = sub64(v301, cat_w(v304, R([vdupq_n_u32(0); 1])));
																										v309 = v306;
																										break 'b53;
																									} else {
																										v309 = splat64(v27 as u64);
																										break 'b53;
																									}
																								}
																								'b58: {
																									v310 = any(&v293);
																									if v310 {
																										'b61: {
																											v312 = lda_u64(v80, v293);
																											v314 = lda_u32(add64(v312, splat64(40u64 as u64)), v293);
																											v316 = ceq_r(v314, splat(0u32 as u32));
																											v317 = bic_r(v293, v316);
																											v318 = any(&v317);
																											if v318 {
																												'b62: {
																													v324 = lda_u64(v80, v317);
																													v326 = lda_u32(add64(v324, splat64(48u64 as u64)), v317);
																													v327 = lda_u64(v84, v317);
																													v331 = ceq_r(v326, (lo::<1, 2>(shr64(v327, (32u64 as u32) % 64))));
																													v332 = and_r(v317, v331);
																													v333 = bic_r(v317, v331);
																													v334 = any(&v332);
																													if v334 {
																														v341 = lda_u64(add64(a0, splat64(56u64 as u64)), v332);
																														v342 = lda_u64(v80, v332);
																														v344 = lda_u32(add64(v342, splat64(52u64 as u64)), v332);
																														v346 = sub64(v341, cat_w(v344, R([vdupq_n_u32(0); 1])));
																														v349 = v346;
																														break 'b62;
																													} else {
																														v349 = splat64(v27 as u64);
																														break 'b62;
																													}
																												}
																												'b67: {
																													v350 = any(&v333);
																													if v350 {
																														'b70: {
																															v352 = lda_u64(v80, v333);
																															v354 = lda_u32(add64(v352, splat64(48u64 as u64)), v333);
																															v356 = ceq_r(v354, splat(0u32 as u32));
																															v357 = bic_r(v333, v356);
																															v358 = any(&v357);
																															if v358 {
																																'b71: {
																																	v364 = lda_u64(v80, v357);
																																	v366 = lda_u32(add64(v364, splat64(56u64 as u64)), v357);
																																	v367 = lda_u64(v84, v357);
																																	v371 = ceq_r(v366, (lo::<1, 2>(shr64(v367, (32u64 as u32) % 64))));
																																	v372 = and_r(v357, v371);
																																	v373 = bic_r(v357, v371);
																																	v374 = any(&v372);
																																	if v374 {
																																		v381 = lda_u64(add64(a0, splat64(64u64 as u64)), v372);
																																		v382 = lda_u64(v80, v372);
																																		v384 = lda_u32(add64(v382, splat64(60u64 as u64)), v372);
																																		v386 = sub64(v381, cat_w(v384, R([vdupq_n_u32(0); 1])));
																																		v389 = v386;
																																		break 'b71;
																																	} else {
																																		v389 = splat64(v27 as u64);
																																		break 'b71;
																																	}
																																}
																																'b76: {
																																	v390 = any(&v373);
																																	if v390 {
																																		'b79: {
																																			v392 = lda_u64(v80, v373);
																																			v394 = lda_u32(add64(v392, splat64(56u64 as u64)), v373);
																																			v396 = ceq_r(v394, splat(0u32 as u32));
																																			v397 = bic_r(v373, v396);
																																			v398 = any(&v397);
																																			if v398 {
																																				'b80: {
																																					v404 = lda_u64(v80, v397);
																																					v406 = lda_u32(add64(v404, splat64(64u64 as u64)), v397);
																																					v407 = lda_u64(v84, v397);
																																					v411 = ceq_r(v406, (lo::<1, 2>(shr64(v407, (32u64 as u32) % 64))));
																																					v412 = and_r(v397, v411);
																																					v413 = bic_r(v397, v411);
																																					v414 = any(&v412);
																																					if v414 {
																																						v421 = lda_u64(add64(a0, splat64(72u64 as u64)), v412);
																																						v422 = lda_u64(v80, v412);
																																						v424 = lda_u32(add64(v422, splat64(68u64 as u64)), v412);
																																						v426 = sub64(v421, cat_w(v424, R([vdupq_n_u32(0); 1])));
																																						v429 = v426;
																																						break 'b80;
																																					} else {
																																						v429 = splat64(v27 as u64);
																																						break 'b80;
																																					}
																																				}
																																				'b85: {
																																					v430 = any(&v413);
																																					if v430 {
																																						'b88: {
																																							v432 = lda_u64(v80, v413);
																																							v434 = lda_u32(add64(v432, splat64(64u64 as u64)), v413);
																																							v436 = ceq_r(v434, splat(0u32 as u32));
																																							v437 = bic_r(v413, v436);
																																							v438 = any(&v437);
																																							if v438 {
																																								'b89: {
																																									v444 = lda_u64(v80, v437);
																																									v446 = lda_u32(add64(v444, splat64(72u64 as u64)), v437);
																																									v447 = lda_u64(v84, v437);
																																									v451 = ceq_r(v446, (lo::<1, 2>(shr64(v447, (32u64 as u32) % 64))));
																																									v452 = and_r(v437, v451);
																																									v453 = bic_r(v437, v451);
																																									v454 = any(&v452);
																																									if v454 {
																																										v461 = lda_u64(add64(a0, splat64(80u64 as u64)), v452);
																																										v462 = lda_u64(v80, v452);
																																										v464 = lda_u32(add64(v462, splat64(76u64 as u64)), v452);
																																										v466 = sub64(v461, cat_w(v464, R([vdupq_n_u32(0); 1])));
																																										v469 = v466;
																																										break 'b89;
																																									} else {
																																										v469 = splat64(v27 as u64);
																																										break 'b89;
																																									}
																																								}
																																								'b94: {
																																									v470 = any(&v453);
																																									if v470 {
																																										'b97: {
																																											v472 = lda_u64(v80, v453);
																																											v474 = lda_u32(add64(v472, splat64(72u64 as u64)), v453);
																																											v476 = ceq_r(v474, splat(0u32 as u32));
																																											v477 = bic_r(v453, v476);
																																											v478 = any(&v477);
																																											if v478 {
																																												'b98: {
																																													v484 = lda_u64(v80, v477);
																																													v486 = lda_u32(add64(v484, splat64(80u64 as u64)), v477);
																																													v487 = lda_u64(v84, v477);
																																													v491 = ceq_r(v486, (lo::<1, 2>(shr64(v487, (32u64 as u32) % 64))));
																																													v492 = and_r(v477, v491);
																																													v493 = bic_r(v477, v491);
																																													v494 = any(&v492);
																																													if v494 {
																																														v501 = lda_u64(add64(a0, splat64(88u64 as u64)), v492);
																																														v502 = lda_u64(v80, v492);
																																														v504 = lda_u32(add64(v502, splat64(84u64 as u64)), v492);
																																														v506 = sub64(v501, cat_w(v504, R([vdupq_n_u32(0); 1])));
																																														v509 = v506;
																																														break 'b98;
																																													} else {
																																														v509 = splat64(v27 as u64);
																																														break 'b98;
																																													}
																																												}
																																												'b103: {
																																													v510 = any(&v493);
																																													if v510 {
																																														'b106: {
																																															v512 = lda_u64(v80, v493);
																																															v514 = lda_u32(add64(v512, splat64(80u64 as u64)), v493);
																																															v516 = ceq_r(v514, splat(0u32 as u32));
																																															v517 = bic_r(v493, v516);
																																															v518 = any(&v517);
																																															if v518 {
																																																'b107: {
																																																	v524 = lda_u64(v80, v517);
																																																	v526 = lda_u32(add64(v524, splat64(88u64 as u64)), v517);
																																																	v527 = lda_u64(v84, v517);
																																																	v531 = ceq_r(v526, (lo::<1, 2>(shr64(v527, (32u64 as u32) % 64))));
																																																	v532 = and_r(v517, v531);
																																																	v533 = bic_r(v517, v531);
																																																	v534 = any(&v532);
																																																	if v534 {
																																																		v541 = lda_u64(add64(a0, splat64(96u64 as u64)), v532);
																																																		v542 = lda_u64(v80, v532);
																																																		v544 = lda_u32(add64(v542, splat64(92u64 as u64)), v532);
																																																		v546 = sub64(v541, cat_w(v544, R([vdupq_n_u32(0); 1])));
																																																		v549 = v546;
																																																		break 'b107;
																																																	} else {
																																																		v549 = splat64(v27 as u64);
																																																		break 'b107;
																																																	}
																																																}
																																																'b112: {
																																																	v550 = any(&v533);
																																																	if v550 {
																																																		'b115: {
																																																			v552 = lda_u64(v80, v533);
																																																			v554 = lda_u32(add64(v552, splat64(88u64 as u64)), v533);
																																																			v556 = ceq_r(v554, splat(0u32 as u32));
																																																			v557 = bic_r(v533, v556);
																																																			v558 = any(&v557);
																																																			if v558 {
																																																				'b116: {
																																																					v564 = lda_u64(v80, v557);
																																																					v566 = lda_u32(add64(v564, splat64(96u64 as u64)), v557);
																																																					v567 = lda_u64(v84, v557);
																																																					v571 = ceq_r(v566, (lo::<1, 2>(shr64(v567, (32u64 as u32) % 64))));
																																																					v572 = and_r(v557, v571);
																																																					v573 = bic_r(v557, v571);
																																																					v574 = any(&v572);
																																																					if v574 {
																																																						v581 = lda_u64(add64(a0, splat64(104u64 as u64)), v572);
																																																						v582 = lda_u64(v80, v572);
																																																						v584 = lda_u32(add64(v582, splat64(100u64 as u64)), v572);
																																																						v586 = sub64(v581, cat_w(v584, R([vdupq_n_u32(0); 1])));
																																																						v589 = v586;
																																																						break 'b116;
																																																					} else {
																																																						v589 = splat64(v27 as u64);
																																																						break 'b116;
																																																					}
																																																				}
																																																				'b121: {
																																																					v590 = any(&v573);
																																																					if v590 {
																																																						'b124: {
																																																							v592 = lda_u64(v80, v573);
																																																							v594 = lda_u32(add64(v592, splat64(96u64 as u64)), v573);
																																																							v596 = ceq_r(v594, splat(0u32 as u32));
																																																							v597 = bic_r(v573, v596);
																																																							v598 = any(&v597);
																																																							if v598 {
																																																								'b125: {
																																																									v604 = lda_u64(v80, v597);
																																																									v606 = lda_u32(add64(v604, splat64(104u64 as u64)), v597);
																																																									v607 = lda_u64(v84, v597);
																																																									v611 = ceq_r(v606, (lo::<1, 2>(shr64(v607, (32u64 as u32) % 64))));
																																																									v612 = and_r(v597, v611);
																																																									v613 = bic_r(v597, v611);
																																																									v614 = any(&v612);
																																																									if v614 {
																																																										v621 = lda_u64(add64(a0, splat64(112u64 as u64)), v612);
																																																										v622 = lda_u64(v80, v612);
																																																										v624 = lda_u32(add64(v622, splat64(108u64 as u64)), v612);
																																																										v626 = sub64(v621, cat_w(v624, R([vdupq_n_u32(0); 1])));
																																																										v629 = v626;
																																																										break 'b125;
																																																									} else {
																																																										v629 = splat64(v27 as u64);
																																																										break 'b125;
																																																									}
																																																								}
																																																								'b130: {
																																																									v630 = any(&v613);
																																																									if v630 {
																																																										'b133: {
																																																											v632 = lda_u64(v80, v613);
																																																											v634 = lda_u32(add64(v632, splat64(104u64 as u64)), v613);
																																																											v636 = ceq_r(v634, splat(0u32 as u32));
																																																											v637 = bic_r(v613, v636);
																																																											v638 = any(&v637);
																																																											if v638 {
																																																												'b134: {
																																																													v644 = lda_u64(v80, v637);
																																																													v646 = lda_u32(add64(v644, splat64(112u64 as u64)), v637);
																																																													v647 = lda_u64(v84, v637);
																																																													v651 = ceq_r(v646, (lo::<1, 2>(shr64(v647, (32u64 as u32) % 64))));
																																																													v652 = and_r(v637, v651);
																																																													v653 = bic_r(v637, v651);
																																																													v654 = any(&v652);
																																																													if v654 {
																																																														v661 = lda_u64(add64(a0, splat64(120u64 as u64)), v652);
																																																														v662 = lda_u64(v80, v652);
																																																														v664 = lda_u32(add64(v662, splat64(116u64 as u64)), v652);
																																																														v666 = sub64(v661, cat_w(v664, R([vdupq_n_u32(0); 1])));
																																																														v669 = v666;
																																																														break 'b134;
																																																													} else {
																																																														v669 = splat64(v27 as u64);
																																																														break 'b134;
																																																													}
																																																												}
																																																												'b139: {
																																																													v670 = any(&v653);
																																																													if v670 {
																																																														'b142: {
																																																															v672 = lda_u64(v80, v653);
																																																															v674 = lda_u32(add64(v672, splat64(112u64 as u64)), v653);
																																																															v676 = ceq_r(v674, splat(0u32 as u32));
																																																															v677 = bic_r(v653, v676);
																																																															v678 = any(&v677);
																																																															if v678 {
																																																																'b143: {
																																																																	v684 = lda_u64(v80, v677);
																																																																	v686 = lda_u32(add64(v684, splat64(120u64 as u64)), v677);
																																																																	v687 = lda_u64(v84, v677);
																																																																	v691 = ceq_r(v686, (lo::<1, 2>(shr64(v687, (32u64 as u32) % 64))));
																																																																	v692 = and_r(v677, v691);
																																																																	v693 = bic_r(v677, v691);
																																																																	v694 = any(&v692);
																																																																	if v694 {
																																																																		v701 = lda_u64(add64(a0, splat64(128u64 as u64)), v692);
																																																																		v702 = lda_u64(v80, v692);
																																																																		v704 = lda_u32(add64(v702, splat64(124u64 as u64)), v692);
																																																																		v706 = sub64(v701, cat_w(v704, R([vdupq_n_u32(0); 1])));
																																																																		v709 = v706;
																																																																		break 'b143;
																																																																	} else {
																																																																		v709 = splat64(v27 as u64);
																																																																		break 'b143;
																																																																	}
																																																																}
																																																																'b148: {
																																																																	v710 = any(&v693);
																																																																	if v710 {
																																																																		'b151: {
																																																																			v712 = lda_u64(v80, v693);
																																																																			v714 = lda_u32(add64(v712, splat64(120u64 as u64)), v693);
																																																																			v716 = ceq_r(v714, splat(0u32 as u32));
																																																																			v717 = bic_r(v693, v716);
																																																																			v718 = any(&v717);
																																																																			if v718 {
																																																																				'b152: {
																																																																					v724 = lda_u64(v80, v717);
																																																																					v726 = lda_u32(add64(v724, splat64(128u64 as u64)), v717);
																																																																					v727 = lda_u64(v84, v717);
																																																																					v731 = ceq_r(v726, (lo::<1, 2>(shr64(v727, (32u64 as u32) % 64))));
																																																																					v732 = and_r(v717, v731);
																																																																					v733 = bic_r(v717, v731);
																																																																					v734 = any(&v732);
																																																																					if v734 {
																																																																						v741 = lda_u64(add64(a0, splat64(136u64 as u64)), v732);
																																																																						v742 = lda_u64(v80, v732);
																																																																						v744 = lda_u32(add64(v742, splat64(132u64 as u64)), v732);
																																																																						v746 = sub64(v741, cat_w(v744, R([vdupq_n_u32(0); 1])));
																																																																						v749 = v746;
																																																																						break 'b152;
																																																																					} else {
																																																																						v749 = splat64(v27 as u64);
																																																																						break 'b152;
																																																																					}
																																																																				}
																																																																				'b157: {
																																																																					v750 = any(&v733);
																																																																					if v750 {
																																																																						'b160: {
																																																																							v752 = lda_u64(v80, v733);
																																																																							v754 = lda_u32(add64(v752, splat64(128u64 as u64)), v733);
																																																																							v756 = ceq_r(v754, splat(0u32 as u32));
																																																																							v757 = bic_r(v733, v756);
																																																																							v758 = any(&v757);
																																																																							if v758 {
																																																																								'b161: {
																																																																									v764 = lda_u64(v80, v757);
																																																																									v766 = lda_u32(add64(v764, splat64(136u64 as u64)), v757);
																																																																									v767 = lda_u64(v84, v757);
																																																																									v771 = ceq_r(v766, (lo::<1, 2>(shr64(v767, (32u64 as u32) % 64))));
																																																																									v772 = and_r(v757, v771);
																																																																									v773 = bic_r(v757, v771);
																																																																									v774 = any(&v772);
																																																																									if v774 {
																																																																										v781 = lda_u64(add64(a0, splat64(144u64 as u64)), v772);
																																																																										v782 = lda_u64(v80, v772);
																																																																										v784 = lda_u32(add64(v782, splat64(140u64 as u64)), v772);
																																																																										v786 = sub64(v781, cat_w(v784, R([vdupq_n_u32(0); 1])));
																																																																										v789 = v786;
																																																																										break 'b161;
																																																																									} else {
																																																																										v789 = splat64(v27 as u64);
																																																																										break 'b161;
																																																																									}
																																																																								}
																																																																								'b166: {
																																																																									v790 = any(&v773);
																																																																									if v790 {
																																																																										'b169: {
																																																																											v792 = lda_u64(v80, v773);
																																																																											v794 = lda_u32(add64(v792, splat64(136u64 as u64)), v773);
																																																																											v796 = ceq_r(v794, splat(0u32 as u32));
																																																																											v797 = bic_r(v773, v796);
																																																																											v798 = any(&v797);
																																																																											if v798 {
																																																																												'b170: {
																																																																													v804 = lda_u64(v80, v797);
																																																																													v806 = lda_u32(add64(v804, splat64(144u64 as u64)), v797);
																																																																													v807 = lda_u64(v84, v797);
																																																																													v811 = ceq_r(v806, (lo::<1, 2>(shr64(v807, (32u64 as u32) % 64))));
																																																																													v812 = and_r(v797, v811);
																																																																													v813 = bic_r(v797, v811);
																																																																													v814 = any(&v812);
																																																																													if v814 {
																																																																														v821 = lda_u64(add64(a0, splat64(152u64 as u64)), v812);
																																																																														v822 = lda_u64(v80, v812);
																																																																														v824 = lda_u32(add64(v822, splat64(148u64 as u64)), v812);
																																																																														v826 = sub64(v821, cat_w(v824, R([vdupq_n_u32(0); 1])));
																																																																														v829 = v826;
																																																																														break 'b170;
																																																																													} else {
																																																																														v829 = splat64(v27 as u64);
																																																																														break 'b170;
																																																																													}
																																																																												}
																																																																												'b175: {
																																																																													v830 = any(&v813);
																																																																													if v830 {
																																																																														'b178: {
																																																																															v832 = lda_u64(v80, v813);
																																																																															v834 = lda_u32(add64(v832, splat64(144u64 as u64)), v813);
																																																																															v836 = ceq_r(v834, splat(0u32 as u32));
																																																																															v837 = bic_r(v813, v836);
																																																																															v838 = any(&v837);
																																																																															if v838 {
																																																																																'b179: {
																																																																																	v844 = lda_u64(v80, v837);
																																																																																	v846 = lda_u32(add64(v844, splat64(152u64 as u64)), v837);
																																																																																	v847 = lda_u64(v84, v837);
																																																																																	v851 = ceq_r(v846, (lo::<1, 2>(shr64(v847, (32u64 as u32) % 64))));
																																																																																	v852 = and_r(v837, v851);
																																																																																	v853 = bic_r(v837, v851);
																																																																																	v854 = any(&v852);
																																																																																	if v854 {
																																																																																		v861 = lda_u64(add64(a0, splat64(160u64 as u64)), v852);
																																																																																		v862 = lda_u64(v80, v852);
																																																																																		v864 = lda_u32(add64(v862, splat64(156u64 as u64)), v852);
																																																																																		v866 = sub64(v861, cat_w(v864, R([vdupq_n_u32(0); 1])));
																																																																																		v869 = v866;
																																																																																		break 'b179;
																																																																																	} else {
																																																																																		v869 = splat64(v27 as u64);
																																																																																		break 'b179;
																																																																																	}
																																																																																}
																																																																																'b182: {
																																																																																	v870 = any(&v853);
																																																																																	if v870 {
																																																																																		v872 = bsl_w(v853, splat64(0u64 as u64), v869);
																																																																																		v875 = v872;
																																																																																		break 'b182;
																																																																																	} else {
																																																																																		v875 = v869;
																																																																																		break 'b182;
																																																																																	}
																																																																																}
																																																																																v876 = bsl_w(v837, v875, splat64(0u64 as u64));
																																																																																v857 = v876;
																																																																																break 'b178;
																																																																															} else {
																																																																																v857 = splat64(0u64 as u64);
																																																																																break 'b178;
																																																																															}
																																																																														}
																																																																														v858 = bsl_w(v813, v857, v829);
																																																																														v841 = v858;
																																																																														break 'b175;
																																																																													} else {
																																																																														v841 = v829;
																																																																														break 'b175;
																																																																													}
																																																																												}
																																																																												v842 = bsl_w(v797, v841, splat64(0u64 as u64));
																																																																												v817 = v842;
																																																																												break 'b169;
																																																																											} else {
																																																																												v817 = splat64(0u64 as u64);
																																																																												break 'b169;
																																																																											}
																																																																										}
																																																																										v818 = bsl_w(v773, v817, v789);
																																																																										v801 = v818;
																																																																										break 'b166;
																																																																									} else {
																																																																										v801 = v789;
																																																																										break 'b166;
																																																																									}
																																																																								}
																																																																								v802 = bsl_w(v757, v801, splat64(0u64 as u64));
																																																																								v777 = v802;
																																																																								break 'b160;
																																																																							} else {
																																																																								v777 = splat64(0u64 as u64);
																																																																								break 'b160;
																																																																							}
																																																																						}
																																																																						v778 = bsl_w(v733, v777, v749);
																																																																						v761 = v778;
																																																																						break 'b157;
																																																																					} else {
																																																																						v761 = v749;
																																																																						break 'b157;
																																																																					}
																																																																				}
																																																																				v762 = bsl_w(v717, v761, splat64(0u64 as u64));
																																																																				v737 = v762;
																																																																				break 'b151;
																																																																			} else {
																																																																				v737 = splat64(0u64 as u64);
																																																																				break 'b151;
																																																																			}
																																																																		}
																																																																		v738 = bsl_w(v693, v737, v709);
																																																																		v721 = v738;
																																																																		break 'b148;
																																																																	} else {
																																																																		v721 = v709;
																																																																		break 'b148;
																																																																	}
																																																																}
																																																																v722 = bsl_w(v677, v721, splat64(0u64 as u64));
																																																																v697 = v722;
																																																																break 'b142;
																																																															} else {
																																																																v697 = splat64(0u64 as u64);
																																																																break 'b142;
																																																															}
																																																														}
																																																														v698 = bsl_w(v653, v697, v669);
																																																														v681 = v698;
																																																														break 'b139;
																																																													} else {
																																																														v681 = v669;
																																																														break 'b139;
																																																													}
																																																												}
																																																												v682 = bsl_w(v637, v681, splat64(0u64 as u64));
																																																												v657 = v682;
																																																												break 'b133;
																																																											} else {
																																																												v657 = splat64(0u64 as u64);
																																																												break 'b133;
																																																											}
																																																										}
																																																										v658 = bsl_w(v613, v657, v629);
																																																										v641 = v658;
																																																										break 'b130;
																																																									} else {
																																																										v641 = v629;
																																																										break 'b130;
																																																									}
																																																								}
																																																								v642 = bsl_w(v597, v641, splat64(0u64 as u64));
																																																								v617 = v642;
																																																								break 'b124;
																																																							} else {
																																																								v617 = splat64(0u64 as u64);
																																																								break 'b124;
																																																							}
																																																						}
																																																						v618 = bsl_w(v573, v617, v589);
																																																						v601 = v618;
																																																						break 'b121;
																																																					} else {
																																																						v601 = v589;
																																																						break 'b121;
																																																					}
																																																				}
																																																				v602 = bsl_w(v557, v601, splat64(0u64 as u64));
																																																				v577 = v602;
																																																				break 'b115;
																																																			} else {
																																																				v577 = splat64(0u64 as u64);
																																																				break 'b115;
																																																			}
																																																		}
																																																		v578 = bsl_w(v533, v577, v549);
																																																		v561 = v578;
																																																		break 'b112;
																																																	} else {
																																																		v561 = v549;
																																																		break 'b112;
																																																	}
																																																}
																																																v562 = bsl_w(v517, v561, splat64(0u64 as u64));
																																																v537 = v562;
																																																break 'b106;
																																															} else {
																																																v537 = splat64(0u64 as u64);
																																																break 'b106;
																																															}
																																														}
																																														v538 = bsl_w(v493, v537, v509);
																																														v521 = v538;
																																														break 'b103;
																																													} else {
																																														v521 = v509;
																																														break 'b103;
																																													}
																																												}
																																												v522 = bsl_w(v477, v521, splat64(0u64 as u64));
																																												v497 = v522;
																																												break 'b97;
																																											} else {
																																												v497 = splat64(0u64 as u64);
																																												break 'b97;
																																											}
																																										}
																																										v498 = bsl_w(v453, v497, v469);
																																										v481 = v498;
																																										break 'b94;
																																									} else {
																																										v481 = v469;
																																										break 'b94;
																																									}
																																								}
																																								v482 = bsl_w(v437, v481, splat64(0u64 as u64));
																																								v457 = v482;
																																								break 'b88;
																																							} else {
																																								v457 = splat64(0u64 as u64);
																																								break 'b88;
																																							}
																																						}
																																						v458 = bsl_w(v413, v457, v429);
																																						v441 = v458;
																																						break 'b85;
																																					} else {
																																						v441 = v429;
																																						break 'b85;
																																					}
																																				}
																																				v442 = bsl_w(v397, v441, splat64(0u64 as u64));
																																				v417 = v442;
																																				break 'b79;
																																			} else {
																																				v417 = splat64(0u64 as u64);
																																				break 'b79;
																																			}
																																		}
																																		v418 = bsl_w(v373, v417, v389);
																																		v401 = v418;
																																		break 'b76;
																																	} else {
																																		v401 = v389;
																																		break 'b76;
																																	}
																																}
																																v402 = bsl_w(v357, v401, splat64(0u64 as u64));
																																v377 = v402;
																																break 'b70;
																															} else {
																																v377 = splat64(0u64 as u64);
																																break 'b70;
																															}
																														}
																														v378 = bsl_w(v333, v377, v349);
																														v361 = v378;
																														break 'b67;
																													} else {
																														v361 = v349;
																														break 'b67;
																													}
																												}
																												v362 = bsl_w(v317, v361, splat64(0u64 as u64));
																												v337 = v362;
																												break 'b61;
																											} else {
																												v337 = splat64(0u64 as u64);
																												break 'b61;
																											}
																										}
																										v338 = bsl_w(v293, v337, v309);
																										v321 = v338;
																										break 'b58;
																									} else {
																										v321 = v309;
																										break 'b58;
																									}
																								}
																								v322 = bsl_w(v277, v321, splat64(0u64 as u64));
																								v297 = v322;
																								break 'b52;
																							} else {
																								v297 = splat64(0u64 as u64);
																								break 'b52;
																							}
																						}
																						v298 = bsl_w(v253, v297, v269);
																						v281 = v298;
																						break 'b49;
																					} else {
																						v281 = v269;
																						break 'b49;
																					}
																				}
																				v282 = bsl_w(v237, v281, splat64(0u64 as u64));
																				v257 = v282;
																				break 'b43;
																			} else {
																				v257 = splat64(0u64 as u64);
																				break 'b43;
																			}
																		}
																		v258 = bsl_w(v213, v257, v229);
																		v241 = v258;
																		break 'b40;
																	} else {
																		v241 = v229;
																		break 'b40;
																	}
																}
																v242 = bsl_w(v197, v241, splat64(0u64 as u64));
																v217 = v242;
																break 'b34;
															} else {
																v217 = splat64(0u64 as u64);
																break 'b34;
															}
														}
														v218 = bsl_w(v173, v217, v189);
														v201 = v218;
														break 'b31;
													} else {
														v201 = v189;
														break 'b31;
													}
												}
												v202 = bsl_w(v157, v201, splat64(0u64 as u64));
												v177 = v202;
												break 'b25;
											} else {
												v177 = splat64(0u64 as u64);
												break 'b25;
											}
										}
										v178 = bsl_w(v133, v177, v149);
										v161 = v178;
										break 'b22;
									} else {
										v161 = v149;
										break 'b22;
									}
								}
								v162 = bsl_w(v112, v161, splat64(0u64 as u64));
								v137 = v162;
								break 'b16;
							} else {
								v137 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						v138 = bsl_w(v91, v137, v104);
						v116 = v138;
						break 'b13;
					} else {
						v116 = v104;
						break 'b13;
					}
				}
				v117 = lda_u64(v84, v73);
				v122 = bsl_w(v73, add64(add64(v116, cat_w((lo::<1, 2>(v117)), R([vdupq_n_u32(0); 1]))), splat64(320u64 as u64)), splat64(0u64 as u64));
				v78 = v122;
				break 'b5;
			} else {
				v78 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v76 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v51);
			v78 = splat64(v76 as u64);
			break 'b5;
		}
	}
	return v78;
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12c8bbe52615613f(cx: Cx) {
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
	i9c750402a5abd0a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i130b396d22fed359(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v29: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v72: R<1>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v6 as u32), a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v23);
					if v29 {
						v38 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v40 = clt_r(v24, v38);
						v41 = and_r(v23, v40);
						v42 = any(&v41);
						if v42 {
							v46 = add_r(splat(64u32 as u32), mul_r(v24, splat(16u32 as u32)));
							v49 = lda_u32(add64(a0, cat_w(v46, R([vdupq_n_u32(0); 1]))), v41);
							v50 = bsl_r(v41, v49, v25);
							v51 = ceq_r(v50, splat(32u32 as u32));
							v52 = v51;
							v53 = and_r(v41, v52);
							v55 = bsl_r(v53, sub_r(v26, splat(1u32 as u32)), v26);
							v58 = bsl_r(v53, ceq_r(v26, splat(0u32 as u32)), v51);
							v59 = and_r(v41, v58);
							v63 = lda_u8(add64(a0, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v59);
							v65 = bsl_r(v59, v63, v27);
							v66 = orr_r(v28, v59);
							v67 = bic_r(v41, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26, v27, v28) = (v67, v72, v50, v55, v65, v66);
								continue 'l3;
							} else {
								(v31, v32, v33) = (v66, v55, v65);
								break 'b9;
							}
						} else {
							(v31, v32, v33) = (v28, v26, v27);
							break 'b9;
						}
					} else {
						(v31, v32, v33) = (v28, v26, v27);
						break 'b9;
					}
				}
				v34 = bic_r(v1, v31);
				v35 = bsl_r(v34, v32, v33);
				v21 = v35;
				break 'b4;
			}
		} else {
			v19 = ic13463d04c5ad273(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i131407c22659f3bd(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i276d68b534486f17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

