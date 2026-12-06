//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i419609445bc8874f(cx: Cx) {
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
	i6e3ddb6cb8d1fa82(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41fa32f59e47eb66(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v20: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v25, a0, v12);
					v31 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(splat(a2 as u32), v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(splat(a2 as u32), v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42161a53fd3567ce(cx: Cx) {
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
	iecbbe492ff740082(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42355eba171940d5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v48: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v161: R<1>;
	let mut v162: u32;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v225: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<2>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v371: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v283: R<2>;
	let mut v288: R<1>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v373: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v397: R<1>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v300: R<2>;
	let mut v305: R<1>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v312: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v418: R<1>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v431: R<1>;
	let mut v432: R<2>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v438: R<1>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v40 = lda_u32(add64(a0, splat64(284u64 as u64)), v3);
	(v42, v43, v44, v45) = (v3, v40, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v46 = any(&v42);
			if v46 {
				v55 = cgt_r(v43, splat(0u32 as u32));
				v56 = and_r(v42, v55);
				v57 = any(&v56);
				if v57 {
					'b13: {
						v60 = add64(a0, splat64(272u64 as u64));
						v61 = lda_u64(v60, v56);
						v62 = add64(a0, splat64(280u64 as u64));
						v63 = lda_u32(v62, v56);
						v66 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v63, splat(1u32 as u32))));
						v67 = lda_u64(v60, v56);
						v68 = lda_u32(v62, v56);
						v73 = lda_u32(add64(v67, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 1]))), v56);
						v75 = add_r(v66, mul_r(splat(36u32 as u32), v73));
						v76 = sub_r(v43, splat(1u32 as u32));
						v77 = mul_r(splat(2u32 as u32), v76);
						v83 = lda_u32(add64(v61, cat_w(add_r(v75, mul_r(splat(4u32 as u32), add_r(v77, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
						v85 = lda_u32(add64(a0, splat64(288u64 as u64)), v56);
						v87 = cne_r(v83, v85);
						v88 = and_r(v56, v87);
						v89 = orr_r(v44, v88);
						v90 = bic_r(v56, v89);
						v91 = any(&v90);
						if v91 {
							v94 = lda_u64(v60, v90);
							v95 = lda_u32(v62, v90);
							v98 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v95, splat(1u32 as u32))));
							v99 = lda_u64(v60, v90);
							v100 = lda_u32(v62, v90);
							v105 = lda_u32(add64(v99, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v100)), R([vdupq_n_u32(0); 1]))), v90);
							v107 = add_r(v98, mul_r(splat(36u32 as u32), v105));
							v113 = lda_u32(add64(v94, cat_w(add_r(v107, mul_r(splat(4u32 as u32), add_r(v77, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v90);
							v114 = icf74468344e87204(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v90, a0, v113);
							v115 = v114;
							v116 = and_r(v90, v115);
							v117 = bic_r(v90, v116);
							v118 = any(&v117);
							if v118 {
								v127 = lda_u64(add64(a0, splat64(24u64 as u64)), v117);
								v128 = add64(a0, splat64(8u64 as u64));
								v129 = lda_u64(v128, v117);
								v130 = add64(a0, splat64(40u64 as u64));
								v131 = lda_u64(v128, v117);
								v132 = ifaf4eaa7437f5ada(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v117, v129, v130, v131, v113);
								v137 = lda_u32(add64(v127, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v132)), R([vdupq_n_u32(0); 1]))), v117);
								v140 = ceq_r(and_r(v137, splat(65535u32 as u32)), splat(21u32 as u32));
								v141 = and_r(v117, v140);
								v142 = bsl_r(v141, v113, v45);
								v143 = orr_r(v89, v117);
								(v121, v122) = (v143, v142);
								break 'b13;
							} else {
								(v121, v122) = (v89, v45);
								break 'b13;
							}
						} else {
							(v121, v122) = (v89, v45);
							break 'b13;
						}
					}
					v123 = bic_r(v56, v121);
					v124 = any(&v123);
					if v124 {
						(v42, v43, v44, v45) = (v123, v76, v121, v122);
						continue 'l1;
					} else {
						v48 = v122;
						break 'b6;
					}
				} else {
					v48 = v45;
					break 'b6;
				}
			} else {
				v48 = v45;
				break 'b6;
			}
		}
		'b14: {
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = bic_r(v3, v50);
			v52 = any(&v51);
			if v52 {
				v148 = i23b6413898330232(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v51, a0, v48, 26u32);
				v149 = bsl_r(v51, v148, splat(4294967295u32 as u32));
				v152 = v149;
				break 'b14;
			} else {
				v152 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v154 = ceq_r(v152, splat(4294967295u32 as u32));
			v155 = and_r(v3, v154);
			v156 = any(&v155);
			if v156 {
				sta_u32(a3, v155, a2);
				(v161, v162) = (v155, 14u32);
				break 'b19;
			} else {
				(v161, v162) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v163 = bic_r(v3, v161);
			v164 = any(&v163);
			if v164 {
				v166 = fla((cx.fp as u64).wrapping_add(1536), 8);
				v167 = id438cbcff2b30987(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v163, a0, v152, v166, a3);
				v169 = cne_r(v167, splat(4294967295u32 as u32));
				v170 = and_r(v163, v169);
				v171 = bsl_r(v170, v167, splat(v162 as u32));
				v172 = orr_r(v161, v170);
				v173 = bic_r(v163, v172);
				v174 = any(&v173);
				if v174 {
					v179 = add64(a0, splat64(8u64 as u64));
					v180 = lda_u64(v179, v173);
					v181 = add64(a0, splat64(40u64 as u64));
					v182 = lda_u64(v179, v173);
					v183 = ibfc33cae6df884b6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v173, v180, v181, v182, a2);
					(v186, v187, v188, v189, v190, v191, v192) = (v173, v183, v172, v171, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v193 = any(&v186);
							if v193 {
								v204 = cne_r(v187, splat(4294967295u32 as u32));
								v205 = and_r(v186, v204);
								v206 = any(&v205);
								if v206 {
									'b35: {
										v209 = i4ebf81b98233b79d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v205, a0, v187);
										v210 = ceq_r(v209, R([vdupq_n_u32(0); 1]));
										v211 = v210;
										v212 = bic_r(v205, v211);
										v213 = any(&v212);
										if v213 {
											v217 = lda_u64(add64(a0, splat64(24u64 as u64)), v212);
											v218 = lda_u64(v179, v212);
											v219 = lda_u64(v179, v212);
											v220 = ifaf4eaa7437f5ada(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v212, v218, v181, v219, v187);
											v225 = lda_u32(add64(v217, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v220)), R([vdupq_n_u32(0); 1]))), v212);
											v230 = bsl_r(v212, cne_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v225, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v210);
											v233 = v230;
											break 'b35;
										} else {
											v233 = v210;
											break 'b35;
										}
									}
									'b43: {
										v234 = v233;
										v235 = and_r(v205, v234);
										v236 = bic_r(v205, v235);
										v237 = bic_r(v236, v188);
										v238 = any(&v237);
										if v238 {
											'b46: {
												v241 = lda_u64(add64(a0, splat64(24u64 as u64)), v237);
												v242 = lda_u64(v179, v237);
												v243 = lda_u64(v179, v237);
												v244 = ifaf4eaa7437f5ada(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v237, v242, v181, v243, v187);
												v249 = lda_u32(add64(v241, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v244)), R([vdupq_n_u32(0); 1]))), v237);
												v252 = cne_r(and_r(v249, splat(65535u32 as u32)), splat(41u32 as u32));
												v253 = and_r(v237, v252);
												v254 = any(&v253);
												if v254 {
													sta_u32(a3, v253, a2);
													v266 = bsl_r(v253, splat(15u32 as u32), v189);
													v267 = orr_r(v188, v253);
													(v270, v271) = (v267, v266);
													break 'b46;
												} else {
													(v270, v271) = (v188, v189);
													break 'b46;
												}
											}
											v272 = bic_r(v237, v235);
											v273 = bic_r(v272, v270);
											v274 = any(&v273);
											if v274 {
												'b59: {
													v277 = ceq_r(v190, splat(0u32 as u32));
													v278 = and_r(v273, v277);
													v279 = any(&v278);
													if v279 {
														v283 = lda_u64(add64(a0, splat64(16u64 as u64)), v278);
														v288 = lda_u32(add64(v283, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v278);
														v290 = bsl_w(v278, cat_w(v288, R([vdupq_n_u32(0); 1])), v191);
														v293 = v290;
														break 'b59;
													} else {
														v293 = v191;
														break 'b59;
													}
												}
												'b65: {
													v295 = ceq_r(v190, splat(1u32 as u32));
													v296 = and_r(v273, v295);
													v297 = any(&v296);
													if v297 {
														v300 = lda_u64(add64(a0, splat64(16u64 as u64)), v296);
														v305 = lda_u32(add64(v300, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v296);
														v307 = bsl_w(v296, cat_w(v305, R([vdupq_n_u32(0); 1])), v192);
														v310 = v307;
														break 'b65;
													} else {
														v310 = v192;
														break 'b65;
													}
												}
												v312 = bsl_r(v273, add_r(v190, splat(1u32 as u32)), v190);
												(v257, v258, v259, v260, v261) = (v270, v271, v312, v293, v310);
												break 'b43;
											} else {
												(v257, v258, v259, v260, v261) = (v270, v271, v190, v191, v192);
												break 'b43;
											}
										} else {
											(v257, v258, v259, v260, v261) = (v188, v189, v190, v191, v192);
											break 'b43;
										}
									}
									v262 = bic_r(v205, v257);
									v263 = any(&v262);
									if v263 {
										v314 = lda_u64(v179, v262);
										v315 = lda_u64(v179, v262);
										v316 = if5992bf6b31d0c95(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v262, v314, v181, v315, v187);
										v317 = lda_u64(v179, v262);
										v318 = lda_u64(v179, v262);
										v319 = if5992bf6b31d0c95(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v262, v317, v181, v318, a2);
										v321 = clt_r(v316, v319);
										v322 = bic_r(v262, v321);
										v323 = bsl_r(v322, splat(4294967295u32 as u32), v316);
										(v186, v187, v188, v189, v190, v191, v192) = (v262, v323, v257, v258, v259, v260, v261);
										continue 'l25;
									} else {
										(v195, v196, v197, v198, v199) = (v257, v261, v259, v258, v260);
										break 'b30;
									}
								} else {
									(v195, v196, v197, v198, v199) = (v188, v192, v190, v189, v191);
									break 'b30;
								}
							} else {
								(v195, v196, v197, v198, v199) = (v188, v192, v190, v189, v191);
								break 'b30;
							}
						}
						v200 = bic_r(v173, v195);
						v201 = any(&v200);
						if v201 {
							'b40: {
								v326 = add64(a0, splat64(232u64 as u64));
								v327 = lda_u64(v326, v200);
								v328 = eq64(v196, v327);
								v329 = v328;
								v330 = and_r(v200, v329);
								v331 = lda_u64(v326, v330);
								v333 = and_r(v328, ne64(v331, splat64((0i64 as i64) as u64)));
								v335 = and_r(v333, ceq_r(v197, splat(3u32 as u32)));
								v336 = add64(a0, splat64(240u64 as u64));
								v337 = lda_u64(v336, v200);
								v338 = eq64(v196, v337);
								v339 = v338;
								v340 = and_r(v200, v339);
								v341 = lda_u64(v336, v340);
								v343 = and_r(v338, ne64(v341, splat64((0i64 as i64) as u64)));
								v344 = clt_r(v197, splat(3u32 as u32));
								v348 = orr_r(v344, ceq_r(orr_r(v335, v343), R([vdupq_n_u32(0); 1])));
								v349 = and_r(v200, v348);
								v350 = any(&v349);
								if v350 {
									sta_u32(a3, v349, a2);
									v354 = bsl_r(v349, splat(15u32 as u32), v198);
									v355 = orr_r(v195, v349);
									(v358, v359) = (v355, v354);
									break 'b40;
								} else {
									(v358, v359) = (v195, v198);
									break 'b40;
								}
							}
							v360 = bic_r(v200, v358);
							v361 = any(&v360);
							if v361 {
								v363 = lda_u64(v179, v360);
								v364 = lda_u64(v179, v360);
								v365 = ibfc33cae6df884b6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v360, v363, v181, v364, a2);
								(v368, v369, v370) = (v360, v365, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v371 = any(&v368);
										if v371 {
											v376 = cne_r(v369, splat(4294967295u32 as u32));
											v377 = and_r(v368, v376);
											v378 = any(&v377);
											if v378 {
												'b64: {
													v381 = i4ebf81b98233b79d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v377, a0, v369);
													v382 = ceq_r(v381, R([vdupq_n_u32(0); 1]));
													v383 = v382;
													v384 = bic_r(v377, v383);
													v385 = any(&v384);
													if v385 {
														v389 = lda_u64(add64(a0, splat64(24u64 as u64)), v384);
														v390 = lda_u64(v179, v384);
														v391 = lda_u64(v179, v384);
														v392 = ifaf4eaa7437f5ada(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v384, v390, v181, v391, v369);
														v397 = lda_u32(add64(v389, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v392)), R([vdupq_n_u32(0); 1]))), v384);
														v402 = bsl_r(v384, cne_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v397, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v382);
														v405 = v402;
														break 'b64;
													} else {
														v405 = v382;
														break 'b64;
													}
												}
												'b70: {
													v406 = v405;
													v407 = and_r(v377, v406);
													v408 = bic_r(v377, v407);
													v409 = bic_r(v408, v358);
													v410 = any(&v409);
													if v410 {
														'b71: {
															v413 = cge_r(v370, splat(2u32 as u32));
															v414 = and_r(v409, v413);
															v415 = any(&v414);
															if v415 {
																v423 = lda_u64(add64(a0, splat64(176u64 as u64)), v414);
																v424 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
																v426 = lda_u64(add64(a0, splat64(16u64 as u64)), v414);
																v431 = lda_u32(add64(v426, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v369)), R([vdupq_n_u32(0); 1]))), v414);
																v432 = cat_w(v431, R([vdupq_n_u32(0); 1]));
																ie66ce0c0076601e0(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v414, a1, 8u32, v423, v424, v199, v196, v432, cat_w(a2, R([vdupq_n_u32(0); 1])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v438 = bsl_r(v409, add_r(v370, splat(1u32 as u32)), v370);
														v418 = v438;
														break 'b70;
													} else {
														v418 = v370;
														break 'b70;
													}
												}
												v419 = bic_r(v377, v358);
												v420 = any(&v419);
												if v420 {
													v440 = lda_u64(v179, v419);
													v441 = lda_u64(v179, v419);
													v442 = if5992bf6b31d0c95(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v419, v440, v181, v441, v369);
													v443 = lda_u64(v179, v419);
													v444 = lda_u64(v179, v419);
													v445 = if5992bf6b31d0c95(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v419, v443, v181, v444, a2);
													v447 = clt_r(v442, v445);
													v448 = bic_r(v419, v447);
													v449 = bsl_r(v448, splat(4294967295u32 as u32), v442);
													(v368, v369, v370) = (v419, v449, v418);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v373 = bsl_r(v360, splat(4294967295u32 as u32), v359);
									v177 = v373;
									break 'b24;
								}
							} else {
								v177 = v359;
								break 'b24;
							}
						} else {
							v177 = v198;
							break 'b24;
						}
					}
				} else {
					v177 = v171;
					break 'b24;
				}
			} else {
				v177 = splat(v162 as u32);
				break 'b24;
			}
		}
		return v177;
	}
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42889ee4f4922355(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v90: u32;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v252: u32;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v26 = fla((cx.fp as u64).wrapping_add(256), 480);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 480), l64(a1), &v2, 480);
	(v29, v30, v31) = (v2, 0u32, v7);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 480);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = ifd4fde3dcdd79661(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, splat64(a0 as u64), v26, splat(v30 as u32));
				v42 = add64(v26, splat64(16u64 as u64));
				v43 = (v30 as u64);
				v44 = v43.wrapping_mul(4u64);
				v46 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
				v47 = add_r(v41, splat(0u32 as u32));
				{ let i = words1(v47); stj_u32(v37, v46, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v53, v54) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v55 = any(&v53);
						if v55 {
							v66 = clt_r(splat(v54 as u32), v46);
							v67 = and_r(v53, v66);
							v68 = any(&v67);
							if v68 {
								v73 = add64(add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v75 = (2u32.wrapping_mul(v54) as u64);
								v76 = add64(v73, splat64(v75 as u64));
								v77 = add64(v26, splat64(56u64 as u64));
								v78 = v43.wrapping_mul(32u64);
								v79 = add64(v77, splat64(v78 as u64));
								v81 = ((v54 as u64)).wrapping_mul(4u64);
								v83 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v78 as u64)).wrapping_add((v81 as u64))) as *const u8, iota(0), 480);
								{ let i = words1(v41); stj_u16(v67, and_r(v83, splat(0xffff)), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v75 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v86 = bic_r(v67, v31);
								v87 = any(&v86);
								if v87 {
									v90 = v54.wrapping_add(1u32);
									(v53, v54) = (v86, v90);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v57 = bic_r(v37, v31);
						v58 = fla((cx.fp as u64).wrapping_add(260), 480);
						v59 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 480);
						v61 = cge_r(splat(v30 as u32), v59);
						v62 = and_r(v57, v61);
						v63 = any(&v62);
						if v63 {
							'b19: {
								v95 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(36u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
								v98 = cne_r(and_r(v95, splat(2u32 as u32)), splat(0u32 as u32));
								v99 = and_r(v62, v98);
								v100 = bic_r(v62, v98);
								v101 = any(&v99);
								if v101 {
									v110 = fla((cx.fp as u64).wrapping_add(476), 480);
									v111 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v114 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(sub_r(add_r(v111, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
									v117 = v114;
									break 'b19;
								} else {
									v117 = splat(v17 as u32);
									break 'b19;
								}
							}
							v118 = bsl_r(v100, splat(0u32 as u32), v117);
							v121 = cne_r(and_r(v95, splat(4u32 as u32)), splat(0u32 as u32));
							v122 = and_r(v62, v121);
							v123 = bic_r(v62, v121);
							v124 = fla((cx.fp as u64).wrapping_add(476), 480);
							v125 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v126 = bsl_r(v123, splat(0u32 as u32), v125);
							v127 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v129 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(4u32 as u32), v127), 8u32);
							v131 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(8u32 as u32), v118), 8u32);
							v132 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, v126, 8u32);
							v133 = ceq_r(v129, splat(4294967295u32 as u32));
							v135 = orr_r(v133, ceq_r(v131, splat(4294967295u32 as u32)));
							v138 = orr_r(v135, ceq_r(v132, splat(4294967295u32 as u32)));
							v139 = and_r(v62, v138);
							v140 = orr_r(v31, v139);
							v141 = bic_r(v62, v140);
							v142 = any(&v141);
							if v142 {
								v144 = add_r(v41, splat(4u32 as u32));
								{ let i = words1(v144); stj_u32(v141, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v148 = add_r(v41, splat(40u32 as u32));
								v149 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, v148, v129, v149, 4u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(56u32 as u32)), v131, v118, 8u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(72u32 as u32)), v132, v126, 1u32);
								(v104, v105) = (v141, v140);
								break 'b18;
							} else {
								(v104, v105) = (v7, v140);
								break 'b18;
							}
						} else {
							(v104, v105) = (v7, v31);
							break 'b18;
						}
					}
					'b26: {
						v106 = bic_r(v57, v104);
						v107 = bic_r(v106, v105);
						v108 = any(&v107);
						if v108 {
							'b27: {
								v157 = ceq_r(v46, splat(1u32 as u32));
								v158 = v157;
								v159 = and_r(v107, v158);
								v160 = fla((cx.fp as u64).wrapping_add(472), 480);
								v161 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v162 = add_r(v161, splat(32u32 as u32));
								v165 = ld_u32(base_on(&v159, 0u64.wrapping_add((a0 as u64))), ix_on(v159, v162), 1);
								v167 = and_r(v157, ceq_r(v165, splat(1u32 as u32)));
								v168 = v167;
								v169 = and_r(v107, v168);
								v170 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v174 = ld_u16(base_on(&v169, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v169, v170), 1);
								v175 = v174;
								v176 = add64(v26, splat64(56u64 as u64));
								v177 = v43.wrapping_mul(32u64);
								v180 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v177 as u64)).wrapping_add(0u64)) as *const u8, iota(0), 480);
								v183 = and_r(v167, ceq_r(v175, v180));
								v184 = and_r(v107, v183);
								v185 = any(&v184);
								if v185 {
									v192 = add_r(v41, splat(4u32 as u32));
									{ let i = words1(v192); stj_u32(v184, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v196 = orr_r(v104, v184);
									v199 = v196;
									break 'b27;
								} else {
									v199 = v104;
									break 'b27;
								}
							}
							v200 = bic_r(v107, v199);
							v201 = bic_r(v200, v105);
							v202 = any(&v201);
							if v202 {
								v204 = fla((cx.fp as u64).wrapping_add(484), 480);
								v205 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
								v208 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v205, splat(1u32 as u32))), 8u32);
								v209 = fla((cx.fp as u64).wrapping_add(476), 480);
								v210 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v212 = cgt_r(v210, splat(1u32 as u32));
								v213 = and_r(v201, v212);
								v214 = bic_r(v201, v212);
								v215 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v218 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v214, splat(1u32 as u32), v215)), 8u32);
								v219 = ceq_r(v208, splat(4294967295u32 as u32));
								v222 = orr_r(v219, ceq_r(v218, splat(4294967295u32 as u32)));
								v223 = and_r(v201, v222);
								v224 = orr_r(v105, v223);
								v225 = bic_r(v201, v199);
								v226 = bic_r(v225, v224);
								v227 = any(&v226);
								if v227 {
									v230 = add_r(v41, splat(24u32 as u32));
									v232 = add64(splat64(a0 as u64), cat_w(v230, R([vdupq_n_u32(0); 1])));
									v233 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									{ let i = words1(v230); stj_u64(v226, cat_w(sub_r(v233, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v237 = add_r(v41, splat(32u32 as u32));
									v238 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v237, v208, add_r(v238, splat(1u32 as u32)), 4u32);
									v241 = add_r(v41, splat(40u32 as u32));
									v242 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v241, v218, v242, 4u32);
									v244 = add_r(v41, splat(48u32 as u32));
									v245 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v247 = add_r(v218, mul_r(splat(4u32 as u32), v245));
									v248 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v244, v247, v248, 4u32);
									v188 = v224;
									break 'b26;
								} else {
									v188 = v224;
									break 'b26;
								}
							} else {
								v188 = v105;
								break 'b26;
							}
						} else {
							v188 = v105;
							break 'b26;
						}
					}
					v189 = bic_r(v37, v188);
					v190 = any(&v189);
					if v190 {
						v252 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v189, v252, v188);
						continue 'l1;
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

/// `po_line_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42de616984f61b82(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) {
	let mut v3: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v99: R<1>;
	let mut v127: R<1>;
	let mut v100: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: u64;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	'b3: {
		v3 = k;
		v32 = lda_u32(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 1]))), v3);
		v34 = sx64(v32);
		v38 = lda_u32(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v40 = sx64(v38);
		v41 = add64(a0, splat64(176u64 as u64));
		v42 = lda_u32(v41, v3);
		v44 = ceq_r(v42, splat(4294967295u32 as u32));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v41, v45);
			v49 = (words1(v48)[first(&v45) & 7] as u32);
			v50 = i74deb1fd35f3221b(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v45, a0, v49, v34, v40);
			v51 = bsl_r(v45, v50, splat(4294967295u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			'b9: {
				v60 = lda_u32(v41, v57);
				v61 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v57, a0, v60, v54);
				v62 = fla((cx.fp as u64).wrapping_add(19200), 80);
				v63 = (l64(a0)[first(&v57) & 7] as u64);
				v65 = eq64(a0, splat64(v63 as u64));
				v66 = bic_r(v57, v65);
				v67 = any(&v66);
				if v67 {
					i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v57, a0, v61);
					v84 = fla((cx.fp as u64).wrapping_add(31232), 80);
					cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v57, 80);
					break 'b9;
				} else {
					i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v57, v63, v61);
					v88 = fla((cx.fp as u64).wrapping_add(31232), 80);
					cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v57, 80);
					break 'b9;
				}
			}
			v91 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v57, v62, v54, splat(2u32 as u32));
			v92 = bsl_w(v57, v91, splat64((0i64 as i64) as u64));
			v70 = v92;
			break 'b8;
		} else {
			v70 = splat64((0i64 as i64) as u64);
			break 'b8;
		}
	}
	v74 = lda_u32(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v76 = ceq_r(v74, splat(2u32 as u32));
	v77 = bic_r(v3, v76);
	v78 = bsl_r(v77, splat(0u32 as u32), splat(1u32 as u32));
	v80 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v81 = iea9525a66f92aad2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v34, v40, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
	(v94, v95, v96) = (v3, v81, splat(0u32 as u32));
	'l10: loop {
		'b15: {
			v97 = any(&v94);
			if v97 {
				v121 = cne_r(v95, splat(4294967295u32 as u32));
				v122 = and_r(v94, v121);
				v123 = any(&v122);
				if v123 {
					v127 = bsl_r(v122, add_r(v96, splat(1u32 as u32)), v96);
					if v123 {
						'b20: {
							v130 = add64(a0, splat64(180u64 as u64));
							v131 = lda_u32(v130, v122);
							v132 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, a0, v131, v95);
							v133 = fla((cx.fp as u64).wrapping_add(26880), 80);
							v134 = (l64(a0)[first(&v122) & 7] as u64);
							v136 = eq64(a0, splat64(v134 as u64));
							v137 = bic_r(v122, v136);
							v138 = any(&v137);
							if v138 {
								i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, a0, v132);
								v142 = fla((cx.fp as u64).wrapping_add(38912), 80);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v122, 80);
								break 'b20;
							} else {
								i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, v134, v132);
								v146 = fla((cx.fp as u64).wrapping_add(38912), 80);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v122, 80);
								break 'b20;
							}
						}
						'b23: {
							v149 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, v133, v95, splat(2u32 as u32));
							v150 = lda_u32(v130, v122);
							v151 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, a0, v150, v95);
							if v138 {
								i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, a0, v151);
								v154 = fla((cx.fp as u64).wrapping_add(38912), 80);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v122, 80);
								break 'b23;
							} else {
								i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, v134, v151);
								v158 = fla((cx.fp as u64).wrapping_add(38912), 80);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v122, 80);
								break 'b23;
							}
						}
						v161 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, v133, v95, splat(3u32 as u32));
						v162 = iea9525a66f92aad2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v122, a0, v34, v40, splat(if false { u32::MAX } else { 0 }), v149, v161);
						(v94, v95, v96) = (v122, v162, v127);
						continue 'l10;
					} else {
						v99 = v127;
						break 'b15;
					}
				} else {
					v99 = v96;
					break 'b15;
				}
			} else {
				v99 = v96;
				break 'b15;
			}
		}
		v100 = fla((cx.fp as u64).wrapping_add(10752), 64);
		{ let i = words1(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, a3, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, v34, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, v40, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, v70, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v3, v78, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v3, v99, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v3, v80, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		return ;
	}
}

/// `ch_maps_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4303372a4970c113(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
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

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i430598392aad5543(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<1>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<1>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<1>;
	let mut v421: u32;
	let mut v427: u32;
	let mut v428: u64;
	let mut v430: u32;
	let mut v431: u32;
	let mut v433: u32;
	let mut v435: u32;
	let mut v438: u32;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: u64;
	let mut v450: u32;
	let mut v452: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(16u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(20u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(24u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(28u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v280 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(32u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v317 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(36u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v354 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(40u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v391 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			'b58: {
				v403 = clt_r(v92, splat(v401 as u32));
				v404 = and_r(v111, v403);
				v405 = any(&v404);
				if v405 {
					v407 = v78.wrapping_add(44u64);
					v408 = (((v407 as u64)) as *const u32).read_unaligned();
					v409 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
					v410 = (((v407 as u64)) as *const u32).read_unaligned();
					v411 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
					v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b58;
				} else {
					break 'b58;
				}
			}
			'b61: {
				v421 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v421.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
					v427 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v428 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v427);
					v430 = (((v428.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v431 = 320u32.wrapping_add(v430);
					v433 = (((v428.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v435 = v431.wrapping_sub(v433).checked_div(4u32).unwrap_or(0);
					v438 = v435;
					break 'b61;
				} else {
					v438 = 0u32;
					break 'b61;
				}
			}
			v440 = clt_r(v92, splat(v438 as u32));
			v441 = and_r(v111, v440);
			v442 = any(&v441);
			if v442 {
				v444 = v78.wrapping_add(48u64);
				v445 = (((v444 as u64)) as *const u32).read_unaligned();
				v446 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v64, v445);
				v447 = (((v444 as u64)) as *const u32).read_unaligned();
				v448 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v64, v447);
				v450 = (((v448.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v452 = add_r(splat(v450 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words1(v452); stj_u32(v441, splat(0u32 as u32), |j| ((0u64.wrapping_add((v446 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i430d7d31e62192ce(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v5 = lda_u32(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let a = l64(a0); let xs = words1(v8); let ys = words1(sub_r(v8, splat(1u32 as u32))); let b = bits(&v14); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i431a9aa6d533e8a7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v60: bool;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v203: u32;
	let mut v204: u32;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v333: u64;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v344: bool;
	let mut v254: R<1>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v259: u32;
	let mut v260: u32;
	let mut v262: R<1>;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v350: u32;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v363: R<1>;
	let mut v273: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v369: u64;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v378: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v511: u32;
	let mut v515: R<1>;
	let mut v288: u32;
	let mut v289: R<1>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v298: u32;
	let mut v319: u32;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v409: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v423: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v426: R<2>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v424: bool;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<2>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v509: R<1>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v464: R<1>;
	let mut v466: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v17, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v17, v121);
		v123 = bic_r(v17, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				'b17: {
					v171 = (((v93 as u64)) as *const u32).read_unaligned();
					v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v174 = i947d719fa98979b9(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171);
					v175 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v175 as u32), v104), splat(0u32 as u32))));
					v182 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v179), 1);
					v183 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v182, v171);
					v184 = v152.wrapping_add(320u64);
					v185 = (((v184 as u64)) as *const u32).read_unaligned();
					v186 = v185.wrapping_sub(1u32);
					v187 = (cx.fp as u64).wrapping_add(22784);
					v189 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v190 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v189);
					v192 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v193 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v192);
					v195 = (((v90.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v195);
					v197 = (cx.fp as u64).wrapping_add(24576);
					i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v90, v190, v193, 5u32, v173, 2u32, v196);
					v199 = (cx.fp as u64).wrapping_add(37376);
					core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 56);
					core::ptr::copy((v197 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
					v203 = (((v197.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v204 = (((v153 as u64)) as *const u32).read_unaligned();
					v208 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v204 as u32), v104), splat(2u32 as u32))));
					v211 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v208), 1);
					v212 = v211;
					v213 = i5135ffdeafc697a5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171);
					v214 = cne_r(v213, splat(4294967295u32 as u32));
					v215 = i9a3c6f7a0e9c84d3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171, v173);
					v216 = i7d04bce12bb93cbc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v137, v140, v143, v146, v187, v149, v104, v183, v215);
					v217 = and_r(v216, splat(v186 as u32));
					if v168 {
						if ((0u32 <= v186)) {
							(v220, v221, v222, v223, v224) = (v167, v217, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
							'l18: loop {
								'b25: {
									v225 = v152.wrapping_add(384u64);
									v226 = mul_r(splat(16u32 as u32), v221);
									v228 = add64(splat64(v225 as u64), cat_w(v226, R([vdupq_n_u32(0); 1])));
									v229 = { let a = at(0u64.wrapping_add((v225 as u64)), v226, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v220); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v231 = ceq_r(v229, splat(0u32 as u32));
									v232 = and_r(v220, v231);
									v233 = any(&v232);
									if v233 {
										v244 = { let a = at(0u64.wrapping_add((v225 as u64)), v226, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v104, splat(1u32 as u32))); let b = bits(&v232); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v245 = bsl_r(v232, v244, v229);
										v248 = v245;
										break 'b25;
									} else {
										v248 = v229;
										break 'b25;
									}
								}
								'b32: {
									v250 = ceq_r(v248, splat(0u32 as u32));
									v251 = and_r(v220, v250);
									v252 = any(&v251);
									if v252 {
										v254 = bsl_r(v251, splat(if true { u32::MAX } else { 0 }), v222);
										v255 = (((v184 as u64)) as *const u32).read_unaligned();
										v257 = 384u32.wrapping_add(16u32.wrapping_mul(v255));
										v259 = (((v152.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v260 = 8u32.wrapping_mul(v259);
										v262 = add_r(splat(v257 as u32), mul_r(splat(v260 as u32), v221));
										(v271, v272) = (v251, 0u32);
										'l31: loop {
											'b45: {
												v273 = any(&v271);
												if v273 {
													v278 = add_r(v183, splat(8u32 as u32));
													v281 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v271, v278), 1);
													v283 = clt_r(splat(v272 as u32), v281);
													v284 = and_r(v271, v283);
													v285 = any(&v284);
													if v285 {
														v288 = 8u32.wrapping_mul(v272);
														v289 = add_r(v262, splat(v288 as u32));
														v291 = add64(splat64(v152 as u64), cat_w(v289, R([vdupq_n_u32(0); 1])));
														v292 = ibf6730ade56ccab8(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v284, v76, v137, v140, v143, v146, v187, v149, v104, v183, v272);
														{ let i = words1(v289); stj_u64(v284, v292, |j| ((0u64.wrapping_add((v152 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v294 = bic_r(v284, v166);
														v295 = any(&v294);
														if v295 {
															v298 = v272.wrapping_add(1u32);
															(v271, v272) = (v294, v298);
															continue 'l31;
														} else {
															break 'b45;
														}
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											v275 = bic_r(v251, v166);
											v276 = orr_r(v223, v275);
											(v265, v266) = (v276, v254);
											break 'b32;
										}
									} else {
										(v265, v266) = (v223, v222);
										break 'b32;
									}
								}
								'b46: {
									v267 = bic_r(v220, v265);
									v268 = bic_r(v267, v166);
									v269 = any(&v268);
									if v269 {
										v302 = i24a7b785743dd78c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v268, v76, v137, v140, v143, v146, v187, v149, v104, v183, v215, sub_r(v248, splat(1u32 as u32)), v171, v173);
										v303 = v302;
										v304 = and_r(v268, v303);
										v305 = orr_r(v265, v304);
										v306 = bic_r(v268, v305);
										v307 = bic_r(v306, v166);
										v310 = bsl_r(v307, and_r(add_r(v221, splat(1u32 as u32)), splat(v186 as u32)), v221);
										(v313, v314) = (v305, v310);
										break 'b46;
									} else {
										(v313, v314) = (v265, v221);
										break 'b46;
									}
								}
								v315 = bic_r(v220, v313);
								v316 = bic_r(v315, v166);
								v317 = any(&v316);
								if v317 {
									v319 = v224.wrapping_add(1u32);
									if v317 {
										if ((v319 <= v186)) {
											(v220, v221, v222, v223, v224) = (v316, v314, v266, v313, v319);
											continue 'l18;
										} else {
											(v235, v236) = (v314, v266);
											break 'b17;
										}
									} else {
										(v235, v236) = (v314, v266);
										break 'b17;
									}
								} else {
									(v235, v236) = (v314, v266);
									break 'b17;
								}
							}
						} else {
							(v235, v236) = (v217, splat(if false { u32::MAX } else { 0 }));
							break 'b17;
						}
					} else {
						(v235, v236) = (v217, splat(if false { u32::MAX } else { 0 }));
						break 'b17;
					}
				}
				if v168 {
					'b26: {
						v327 = v214;
						v328 = and_r(v167, v327);
						v329 = bic_r(v167, v327);
						v330 = any(&v328);
						if v330 {
							v333 = v152.wrapping_add(384u64);
							v336 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v235), splat(1u32 as u32)));
							v338 = add64(splat64(v333 as u64), cat_w(v336, R([vdupq_n_u32(0); 1])));
							{ let a = at(0u64.wrapping_add((v333 as u64)), v336, 1); let xs = words1(v212); let ys = [0; 8]; let b = bits(&v328); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v343 = v236;
							break 'b26;
						} else {
							v343 = splat(if v60 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b35: {
						v344 = any(&v329);
						if v344 {
							'b40: {
								v346 = and_r(v215, splat(2147483647u32 as u32));
								v348 = add_r(splat(v173.wrapping_mul(8u32) as u32), v346);
								v350 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v353 = add_r(add_r(splat(v350 as u32), mul_r(splat(128u32 as u32), v348)), splat(8u32 as u32));
								v356 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v329, v353), 1);
								v357 = cne_r(v356, splat(0u32 as u32));
								v358 = v357;
								v359 = and_r(v329, v358);
								v360 = any(&v359);
								if v360 {
									v369 = v152.wrapping_add(384u64);
									v372 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v235), splat(2u32 as u32)));
									v374 = add64(splat64(v369 as u64), cat_w(v372, R([vdupq_n_u32(0); 1])));
									v375 = i814209c204849b94(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v359, v76, v137, v146, v187, v149, v104);
									{ let a = at(0u64.wrapping_add((v369 as u64)), v372, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v375)))); let ys = [0; 8]; let b = bits(&v359); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									break 'b40;
								} else {
									break 'b40;
								}
							}
							v382 = ceq_r(v236, R([vdupq_n_u32(0); 1]));
							v383 = and_r(v329, v382);
							v384 = bic_r(v329, v382);
							v385 = bsl_r(v383, splat(if false { u32::MAX } else { 0 }), v343);
							v386 = any(&v384);
							if v386 {
								'b59: {
									v390 = and_r(v357, splat(if ((v203 != 0u32)) { u32::MAX } else { 0 }));
									v391 = and_r(v384, v390);
									v392 = bic_r(v384, v390);
									v393 = any(&v391);
									if v393 {
										v396 = fla((cx.fp as u64).wrapping_add(28416), 128);
										v397 = if80b8fc8ed6515da(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v391, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), splat64(v187 as u64), splat64(v149 as u64), v104, v183, v396);
										v398 = ibf727de76cd6d694(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v391, splat64(v76 as u64), splat64(v146 as u64), splat64(v187 as u64), v346, v396, v397);
										v400 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v401 = and_r(v391, v400);
										v402 = bic_r(v391, v400);
										v403 = ceq_r(v398, splat(0u32 as u32));
										v404 = bsl_r(v401, v403, v385);
										v405 = any(&v402);
										if v405 {
											'b68: {
												v411 = v403;
												v412 = and_r(v402, v411);
												v413 = bic_r(v402, v411);
												v414 = any(&v412);
												if v414 {
													'b71: {
														v417 = ceq_r(v174, splat(4294967295u32 as u32));
														v418 = v417;
														v419 = bic_r(v412, v418);
														v420 = any(&v419);
														if v420 {
															v426 = fla((cx.fp as u64).wrapping_add(33792), 176);
															cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v419, 176);
															v431 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
															v434 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v419, v431), 1);
															v435 = i984a07a457a6c968(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v419, v426, splat64(v152 as u64), v235, v397, v434);
															v437 = bsl_r(v419, ceq_r(v435, splat(4294967295u32 as u32)), v417);
															v440 = v437;
															break 'b71;
														} else {
															v440 = v417;
															break 'b71;
														}
													}
													v441 = bsl_r(v412, v440, v404);
													v423 = v441;
													break 'b68;
												} else {
													v423 = v404;
													break 'b68;
												}
											}
											v424 = any(&v413);
											if v424 {
												'b77: {
													v444 = ceq_r(and_r(v398, splat(2147483648u32 as u32)), splat(0u32 as u32));
													v445 = v444;
													v446 = and_r(v413, v445);
													v447 = any(&v446);
													if v447 {
														v450 = fla((cx.fp as u64).wrapping_add(33792), 176);
														cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v446, 176);
														v452 = fla((cx.fp as u64).wrapping_add(39424), 56);
														cpy(at((cx.fp as u64).wrapping_add(39424), iota(0), 56), [(v187 as u64); 8], &v446, 56);
														v454 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
														v455 = fla((cx.fp as u64).wrapping_add(39456), 56);
														v456 = ld_u32(((cx.fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
														v461 = lda_u32(add64(v454, mul64(cat_w(add_r(v456, v346), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v446);
														v462 = i7cb11c82cca49967(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v446, v450, v461);
														v464 = sub_r(and_r(v398, splat(268435455u32 as u32)), splat(1u32 as u32));
														v466 = lda_u64(add64(v462, splat64(600u64 as u64)), v446);
														v472 = lda_u32(add64(v462, add64(v466, cat_w(mul_r(splat(4u32 as u32), v464), R([vdupq_n_u32(0); 1])))), v446);
														v474 = bsl_r(v446, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v472.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v444);
														v477 = v474;
														break 'b77;
													} else {
														v477 = v444;
														break 'b77;
													}
												}
												v478 = bsl_r(v413, v477, v423);
												v408 = v478;
												break 'b59;
											} else {
												v408 = v423;
												break 'b59;
											}
										} else {
											v408 = v404;
											break 'b59;
										}
									} else {
										v408 = v385;
										break 'b59;
									}
								}
								v409 = any(&v392);
								if v409 {
									'b74: {
										v480 = ceq_r(v174, splat(4294967295u32 as u32));
										v481 = v480;
										v482 = bic_r(v392, v481);
										v483 = any(&v482);
										if v483 {
											v486 = add_r(v183, splat(8u32 as u32));
											v489 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v482, v486), 1);
											v490 = fla((cx.fp as u64).wrapping_add(33792), 176);
											cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v482, 176);
											v495 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
											v498 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v482, v495), 1);
											v499 = i984a07a457a6c968(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v482, v490, splat64(v152 as u64), v235, v489, v498);
											v500 = cne_r(v499, splat(4294967295u32 as u32));
											v501 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v502 = and_r(v500, splat(1));
											v505 = bsl_r(v482, ceq_r(v502, and_r(v501, splat(1))), v480);
											v508 = v505;
											break 'b74;
										} else {
											v508 = v480;
											break 'b74;
										}
									}
									v509 = bsl_r(v392, v508, v408);
									v363 = v509;
									break 'b35;
								} else {
									v363 = v408;
									break 'b35;
								}
							} else {
								v363 = v385;
								break 'b35;
							}
						} else {
							v363 = v343;
							break 'b35;
						}
					}
					v365 = ceq_r(v363, R([vdupq_n_u32(0); 1]));
					v366 = and_r(v167, v365);
					v367 = any(&v366);
					if v367 {
						v511 = (((v153 as u64)) as *const u32).read_unaligned();
						v515 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v511 as u32), v104), splat(3u32 as u32))));
						{ let i = words1(v515); stj_u32(v366, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i436b803cd86bcb1b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43a216a25fc8dd35(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i52d7c6354943fd68(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43ad1967d3bca6fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43ce94a15c4c44e6(cx: Cx) {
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
	i9fe2946435180121(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43f679dbb30e3b07(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v94: R<1>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v13 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v15 = add64(a3, splat64(8u64 as u64));
	sta_u64(v15, v1, splat64(0u64 as u64));
	v17 = add64(a3, splat64(16u64 as u64));
	sta_u64(v17, v1, splat64(0u64 as u64));
	(v20, v21, v22, v23, v24) = (v1, a1, splat(v13 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		v25 = any(&v20);
		if v25 {
			v28 = cne_r(v21, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = any(&v29);
			if v30 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 80);
					v34 = fla((cx.fp as u64).wrapping_add(9216), 80);
					v35 = (l64(a0)[first(&v29) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v21);
						v43 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					} else {
						i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v21);
						v47 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v29, 80);
					v52 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9216).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v55 = bsl_r(v29, v52, v22);
					v56 = bsl_r(v29, v54, v23);
					v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
					v59 = and_r(v29, v58);
					v60 = any(&v59);
					if v60 {
						'b14: {
							v62 = fla((cx.fp as u64).wrapping_add(12288), 80);
							cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6656), &v59, 80);
							v64 = fla((cx.fp as u64).wrapping_add(15360), 4);
							v65 = fla((cx.fp as u64).wrapping_add(15616), 4);
							v66 = i71060f28e01162c1(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v59, v62, a2, v64, v65);
							v67 = v66;
							v68 = and_r(v59, v67);
							v69 = any(&v68);
							if v69 {
								v76 = ld_u64(((cx.fp as u64).wrapping_add(12288)) as *const u8, iota(0), 80);
								v77 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
								v78 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(8 * r))));
								v79 = i27a51c3af0746a51(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v68, v76, v77, v78, a3);
								v80 = bsl_r(v68, v79, v66);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v66;
								break 'b14;
							}
						}
						'b17: {
							v85 = ceq_r(v83, R([vdupq_n_u32(0); 1]));
							v86 = and_r(v59, v85);
							v87 = any(&v86);
							if v87 {
								sta_u64(a3, v86, splat64(0u64 as u64));
								sta_u64(v15, v86, splat64(0u64 as u64));
								sta_u64(v17, v86, splat64(0u64 as u64));
								break 'b17;
							} else {
								break 'b17;
							}
						}
						v94 = orr_r(v24, v59);
						v72 = v94;
						break 'b13;
					} else {
						v72 = v24;
						break 'b13;
					}
				}
				v73 = bic_r(v29, v72);
				v74 = bsl_r(v73, v55, v21);
				(v20, v21, v22, v23, v24) = (v73, v74, v55, v56, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

