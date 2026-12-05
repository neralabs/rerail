//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `change_rows_change_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i001d86c1e62ce068(cx: Cx) {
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
	i77b90edef2f2ca05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i002a1e15ec7d22af(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v30: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v61: u32;
	let mut v55: bool;
	let mut v56: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27, v28) = (v1, v23, v16, v7);
	'l1: loop {
		'b4: {
			v30 = a1.wrapping_add(8u32.wrapping_mul(v26));
			v32 = a0.wrapping_add(((v30 as u64)));
			v33 = (((base_on(&v25, (v32 as u64)) as u64)) as *const u32).read_unaligned();
			v36 = a0.wrapping_add(((v30.wrapping_add(4u32) as u64)));
			v37 = (((base_on(&v25, (v36 as u64)) as u64)) as *const u32).read_unaligned();
			if ((v33 == 0u32)) {
				if any(&v25) { (((v32 as u64)) as *mut u32).write_unaligned(a3); }
				if any(&v25) { (((v36 as u64)) as *mut u32).write_unaligned(a4); }
				v42 = if any(&v25) { true } else { v27 };
				v43 = orr_r(v28, v25);
				(v47, v48) = (v43, v42);
				break 'b4;
			} else {
				if ((v33 == a3)) {
					if ((v37 == a4)) {
						v55 = if any(&v25) { false } else { v27 };
						v56 = orr_r(v28, v25);
						(v47, v48) = (v56, v55);
						break 'b4;
					} else {
						(v47, v48) = (v28, v27);
						break 'b4;
					}
				} else {
					(v47, v48) = (v28, v27);
					break 'b4;
				}
			}
		}
		v49 = bic_r(v25, v47);
		v50 = any(&v49);
		if v50 {
			v61 = if any(&v49) { ((v26.wrapping_add(1u32) & v22)) } else { v26 };
			if v50 {
				(v25, v26, v27, v28) = (v49, v61, v48, v47);
				continue 'l1;
			} else {
				return v48;
			}
		} else {
			return v48;
		}
	}
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i003c953370d74518(cx: Cx) {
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
	id2b0078f08a0ed10(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i004bab336c07177d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v57: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v133: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v155: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v222: R<1>;
	let mut v224: u32;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v277: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v302: bool;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v457: u32;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: u64;
	let mut v472: u32;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v346: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v359: R<1>;
	let mut v360: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v315: u32;
	let mut v316: R<2>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v369: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v323: R<1>;
	let mut v326: R<2>;
	let mut v377: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v490: u32;
	let mut v491: u64;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v499: R<2>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v511: R<1>;
	let mut v517: R<1>;
	let mut v523: R<1>;
	let mut v529: R<1>;
	let mut v531: R<2>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v537: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v336: R<2>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v559: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v401: u32;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v379: R<1>;
	let mut v381: u32;
	let mut v383: R<2>;
	let mut v388: R<2>;
	let mut v389: i32;
	let mut v393: R<1>;
	let mut v418: bool;
	let mut v414: R<1>;
	let mut v564: R<1>;
	let mut v566: R<2>;
	let mut v571: R<1>;
	let mut v577: R<1>;
	let mut v594: R<1>;
	let mut v598: R<1>;
	let mut v599: R<2>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v409: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v582: u32;
	let mut v583: u64;
	let mut v584: R<2>;
	let mut v586: R<1>;
	let mut v604: bool;
	let mut v438: u32;
	let mut v439: R<2>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v592: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v446: R<1>;
	let mut v615: u32;
	let mut v616: R<2>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v623: R<1>;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v638: R<1>;
	let mut v640: R<2>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v652: u32;
	let mut v653: u64;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v678: u32;
	let mut v679: u64;
	let mut v680: u32;
	let mut v681: u64;
	let mut v683: u32;
	v14 = k;
	v57 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64).wrapping_add(7936);
	v78 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v105 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(8u32) as u32), a28);
			v110 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v105, splat(v110 as u32));
			v112 = v111;
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b8: {
					v117 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v118 = (v117 != 0u32);
					if v118 {
						v133 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v129 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v131 = bsl_r(v113, splat(if ((v129 != 0u32)) { u32::MAX } else { 0 }), splat(if v118 { u32::MAX } else { 0 }));
						v133 = v131;
						break 'b8;
					}
				}
				v134 = bsl_r(v113, v133, v111);
				v121 = v134;
				break 'b7;
			} else {
				v121 = v111;
				break 'b7;
			}
		}
		v122 = v121;
		v123 = and_r(v14, v122);
		v124 = bic_r(v14, v123);
		v125 = any(&v124);
		if v125 {
			v137 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v137);
			v140 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v140);
			v143 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v143);
			v146 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v146);
			v149 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v149);
			v152 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v152);
			v154 = v150.wrapping_add(324u64);
			v155 = (((v154 as u64)) as *const u32).read_unaligned();
			v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v155 as u32), v105), splat(3u32 as u32))));
			v162 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v124, v159), 1);
			v165 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v166 = and_r(v124, v165);
			v167 = orr_r(v123, v166);
			v168 = bic_r(v124, v167);
			v169 = any(&v168);
			if v169 {
				v172 = (((v94 as u64)) as *const u32).read_unaligned();
				v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = i4b73c8475ffcb7fc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v138, v147, v150, v105, v172);
				v176 = iac82cab901217f9f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v138, v147, v150, v105, v172, v174);
				v177 = cne_r(v176, splat(4294967295u32 as u32));
				v179 = and_r(v177, cne_r(v176, splat(4294967294u32 as u32)));
				v181 = and_r(v179, cne_r(v176, splat(4294967293u32 as u32)));
				v185 = ceq_r(and_r(v181, cne_r(v176, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v186 = and_r(v168, v185);
				v187 = orr_r(v167, v186);
				v188 = bic_r(v168, v187);
				v189 = any(&v188);
				if v189 {
					'b19: {
						v192 = (((v154 as u64)) as *const u32).read_unaligned();
						v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v105), splat(0u32 as u32))));
						v199 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v188, v196), 1);
						v200 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v138, v199, v172);
						v201 = and_r(v162, splat(268435455u32 as u32));
						v202 = add_r(v200, splat(8u32 as u32));
						v205 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v202), 1);
						v206 = (cx.fp as u64).wrapping_add(23552);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v77, v208);
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v77, v211);
						v214 = (((v91.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v77, v214);
						v216 = (cx.fp as u64).wrapping_add(25344);
						iadbe811e8bd759e5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32, v215);
						v218 = (cx.fp as u64).wrapping_add(36864);
						core::ptr::copy((v218 as u64) as *const u8, (v216 as u64) as *mut u8, 56);
						core::ptr::copy((v216 as u64) as *const u8, (v206 as u64) as *mut u8, 56);
						v222 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v224 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v227 = add_r(add_r(splat(v224 as u32), mul_r(splat(128u32 as u32), v222)), splat(8u32 as u32));
						v230 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v227), 1);
						v231 = cne_r(v230, splat(0u32 as u32));
						v232 = iedf780082279d425(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v138, v147, v150, v105, v172);
						v234 = cne_r(v232, splat(4294967295u32 as u32));
						v235 = and_r(v188, v234);
						v236 = any(&v235);
						if v236 {
							v239 = i109d4d0b14963ded(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v235, v77, v138, v141, v144, v147, v206, v150, v153, v105, v172, v174);
							v241 = ceq_r(v239, splat(4294967295u32 as u32));
							v242 = and_r(v235, v241);
							v243 = orr_r(v187, v242);
							v244 = bic_r(v235, v243);
							v245 = any(&v244);
							if v245 {
								'b25: {
									v252 = mul_r(splat(4u32 as u32), v239);
									v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(2u32 as u32))));
									v258 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v244, v255), 1);
									v259 = cat_w(v258, R([vdupq_n_u32(0); 1]));
									v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(1u32 as u32))));
									v265 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v244, v262), 1);
									v268 = add64(v259, sx64(v265));
									v269 = cne_r(v201, splat(268435455u32 as u32));
									v272 = and_r(v269, cne_r(v201, splat(268435454u32 as u32)));
									v273 = and_r(v244, v272);
									v274 = any(&v273);
									if v274 {
										v277 = add_r(splat(5u32 as u32), v176);
										v281 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v273, v277), 4);
										v282 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v273, v77, v281);
										(v300, v301) = (v273, splat(0u32 as u32));
										'l24: loop {
											'b36: {
												v302 = any(&v300);
												if v302 {
													v310 = clt_r(v301, v205);
													v311 = and_r(v300, v310);
													v312 = any(&v311);
													if v312 {
														v315 = (words1(v301)[first(&v311) & 7] as u32);
														v316 = i60fab9acfd7a0e09(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v311, v77, v138, v141, v144, v147, v206, v150, v105, v200, v315);
														id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v311, v282, v201, v301, v316);
														v318 = bic_r(v311, v243);
														v319 = any(&v318);
														if v319 {
															v323 = bsl_r(v318, add_r(v301, splat(1u32 as u32)), v301);
															(v300, v301) = (v318, v323);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v304 = bic_r(v273, v243);
												v305 = v231;
												v306 = and_r(v304, v305);
												v307 = any(&v306);
												if v307 {
													v326 = iec4606c206b55a54(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v306, v77, v138, v147, v206, v150, v105);
													id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v306, v282, v201, v205, v326);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v331 = eq64(v259, splat64((0i64 as i64) as u64));
											v332 = bic_r(v304, v331);
											v334 = bsl_r(v332, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v336 = lda_u64(add64(v282, splat64(600u64 as u64)), v304);
											v341 = add64(v282, add64(v336, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
											v342 = v334;
											sta_u32(v341, v304, v342);
											i71cade3e6c1af1eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v304, v282, v201, v342);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v287 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(3u32 as u32))));
								v290 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v244, v287), 1);
								v291 = eq64(v259, v268);
								v294 = orr_r(v291, ceq_r(v290, splat(268435455u32 as u32)));
								v295 = and_r(v244, v294);
								v296 = orr_r(v243, v295);
								v297 = bic_r(v244, v296);
								v298 = any(&v297);
								if v298 {
									'b45: {
										v346 = iedf780082279d425(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v297, v138, v147, v150, v105, v172);
										v350 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v346), splat(4u32 as u32))));
										v353 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v297, v350), 1);
										v355 = add_r(splat(5u32 as u32), and_r(v353, splat(7)));
										v359 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v297, v355), 4);
										v360 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v297, v77, v359);
										v362 = lt64s(splat64((0i64 as i64) as u64), v259);
										v363 = and_r(v297, v362);
										v364 = any(&v363);
										if v364 {
											(v375, v376) = (v363, splat(0u32 as u32));
											'l44: loop {
												'b58: {
													v377 = any(&v375);
													if v377 {
														v396 = clt_r(v376, v205);
														v397 = and_r(v375, v396);
														v398 = any(&v397);
														if v398 {
															v401 = (words1(v376)[first(&v397) & 7] as u32);
															v402 = i60fab9acfd7a0e09(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v397, v77, v138, v141, v144, v147, v206, v150, v105, v200, v401);
															id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v397, v360, v290, v376, v402);
															v404 = bic_r(v397, v296);
															v405 = any(&v404);
															if v405 {
																v409 = bsl_r(v404, add_r(v376, splat(1u32 as u32)), v376);
																(v375, v376) = (v404, v409);
																continue 'l44;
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
												v379 = bic_r(v363, v296);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v379, v360, v290, v205, v259);
												v381 = ((-1i64 as i32) as u32);
												v383 = lda_u64(add64(v360, splat64(600u64 as u64)), v379);
												v388 = add64(v360, add64(v383, cat_w(mul_r(splat(4u32 as u32), v290), R([vdupq_n_u32(0); 1]))));
												v389 = (v381 as i32);
												sta_u32(v388, v379, splat(v389 as u32));
												i71cade3e6c1af1eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v379, v360, v290, splat(v389 as u32));
												v393 = bsl_r(v379, add_r(v290, splat(1u32 as u32)), v290);
												v369 = v393;
												break 'b45;
											}
										} else {
											v369 = v290;
											break 'b45;
										}
									}
									'b60: {
										v371 = lt64s(splat64((0i64 as i64) as u64), v268);
										v372 = and_r(v297, v371);
										v373 = any(&v372);
										if v373 {
											(v416, v417) = (v372, splat(0u32 as u32));
											'l59: loop {
												'b73: {
													v418 = any(&v416);
													if v418 {
														v433 = clt_r(v417, v205);
														v434 = and_r(v416, v433);
														v435 = any(&v434);
														if v435 {
															v438 = (words1(v417)[first(&v434) & 7] as u32);
															v439 = i60fab9acfd7a0e09(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v434, v77, v138, v141, v144, v147, v206, v150, v105, v200, v438);
															id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v434, v360, v369, v417, v439);
															v441 = bic_r(v434, v296);
															v442 = any(&v441);
															if v442 {
																v446 = bsl_r(v441, add_r(v417, splat(1u32 as u32)), v417);
																(v416, v417) = (v441, v446);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v420 = bic_r(v372, v296);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v420, v360, v369, v205, v268);
												v423 = lda_u64(add64(v360, splat64(600u64 as u64)), v420);
												sta_u32(add64(v360, add64(v423, cat_w(mul_r(splat(4u32 as u32), v369), R([vdupq_n_u32(0); 1])))), v420, splat((1i64 as i32) as u32));
												i71cade3e6c1af1eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v420, v360, v369, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v414 = orr_r(v296, v297);
									v248 = v414;
									break 'b19;
								} else {
									v248 = v296;
									break 'b19;
								}
							} else {
								v248 = v243;
								break 'b19;
							}
						} else {
							v248 = v187;
							break 'b19;
						}
					}
					v249 = bic_r(v188, v248);
					v250 = any(&v249);
					if v250 {
						v450 = ceq_r(v201, splat(268435455u32 as u32));
						v451 = and_r(v249, v450);
						v452 = orr_r(v248, v451);
						v453 = bic_r(v249, v452);
						v454 = any(&v453);
						if v454 {
							'b39: {
								v457 = (((v154 as u64)) as *const u32).read_unaligned();
								v461 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v457 as u32), v105), splat(2u32 as u32))));
								v464 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v453, v461), 1);
								v466 = v464;
								v467 = idf69d48dfc05bccb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v453, v138, v147, v150, v105, v172, v174);
								v468 = i0ea2926d57f50227(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v453, v77, v138, v141, v144, v147, v206, v150, v153, v105, v200, v467, v172, v174);
								v469 = v231;
								v470 = and_r(v453, v469);
								v471 = (cx.fp as u64).wrapping_add(23592);
								v472 = (((base_on(&v470, (v471 as u64)) as u64)) as *const u32).read_unaligned();
								v474 = and_r(v231, splat(if ((v472 != 0u32)) { u32::MAX } else { 0 }));
								v475 = v474;
								v476 = and_r(v453, v475);
								v477 = any(&v476);
								if v477 {
									v480 = fla((cx.fp as u64).wrapping_add(28160), 128);
									v481 = i26a78f58fef95fed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v476, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v150 as u64), v105, v200, v480);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v484 = v466;
								v486 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v487 = and_r(v453, v486);
								v488 = any(&v487);
								if v488 {
									'b61: {
										v490 = (((v207 as u64)) as *const u32).read_unaligned();
										v491 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v487, v77, v490);
										v492 = fla((cx.fp as u64).wrapping_add(33280), 176);
										cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v77 as u64); 8], &v487, 176);
										v494 = mul_r(splat(8u32 as u32), v175);
										v497 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(2u32 as u32))));
										v499 = add64(splat64(v147 as u64), cat_w(v497, R([vdupq_n_u32(0); 1])));
										v500 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v487, v497), 1);
										v501 = i9b0a959611412897(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v487, v492, splat64(v153 as u64), v468, v205, v500);
										v502 = mul_r(splat(8u32 as u32), v201);
										v505 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(0u32 as u32))));
										{ let i = words1(v505); stj_u32(v487, v175, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v511 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(1u32 as u32))));
										{ let i = words1(v511); stj_u32(v487, v501, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v517 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(2u32 as u32))));
										{ let i = words1(v517); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v523 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(3u32 as u32))));
										{ let i = words1(v523); stj_u32(v487, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v529 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(4u32 as u32))));
										v531 = add64(splat64(v491 as u64), cat_w(v529, R([vdupq_n_u32(0); 1])));
										v532 = and_r(v487, v475);
										v533 = bic_r(v487, v475);
										v534 = any(&v532);
										if v534 {
											v541 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v532, v497), 1);
											v544 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(1u32 as u32))));
											v547 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v532, v544), 1);
											v548 = sub_r(v547, splat(1u32 as u32));
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v77 as u64); 8], &v532, 176);
											v550 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v532, v492, v541, v501);
											v551 = fla((cx.fp as u64).wrapping_add(39680), 80);
											if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v532, v492, v550);
											v553 = fla((cx.fp as u64).wrapping_add(51712), 80);
											cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v532, 80);
											v555 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v532, v551, v501, v548);
											v556 = lo::<1, 2>(v555);
											v559 = v556;
											break 'b61;
										} else {
											v559 = splat(v57 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v529); stj_u32(v487, bsl_r(v533, splat(0u32 as u32), v559), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v564 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(5u32 as u32))));
										v566 = add64(splat64(v491 as u64), cat_w(v564, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v564); stj_u32(v487, bsl_r(v533, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v571 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(6u32 as u32))));
										{ let i = words1(v571); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v577 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(7u32 as u32))));
										{ let i = words1(v577); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v534 {
											v582 = (((v210 as u64)) as *const u32).read_unaligned();
											v583 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v532, v77, v582);
											v584 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v586 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											iebc9f9bc986d62eb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v532, splat64(v77 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v583 as u64), v176, v584, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v586, add_r(v201, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v592 = orr_r(v452, v487);
									v537 = v592;
									break 'b55;
								} else {
									v537 = v452;
									break 'b55;
								}
							}
							v538 = bic_r(v453, v537);
							v539 = any(&v538);
							if v539 {
								v594 = add_r(splat(5u32 as u32), v176);
								v598 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v538, v594), 4);
								v599 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v538, v77, v598);
								(v602, v603) = (v538, splat(0u32 as u32));
								'l70: loop {
									'b81: {
										v604 = any(&v602);
										if v604 {
											v610 = clt_r(v603, v205);
											v611 = and_r(v602, v610);
											v612 = any(&v611);
											if v612 {
												v615 = (words1(v603)[first(&v611) & 7] as u32);
												v616 = i60fab9acfd7a0e09(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v611, v77, v138, v141, v144, v147, v206, v150, v105, v200, v615);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v611, v599, v201, v603, v616);
												v618 = bic_r(v611, v537);
												v619 = any(&v618);
												if v619 {
													v623 = bsl_r(v618, add_r(v603, splat(1u32 as u32)), v603);
													(v602, v603) = (v618, v623);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v606 = and_r(v538, v469);
										v607 = any(&v606);
										if v607 {
											v629 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v468), splat(2u32 as u32))));
											v632 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v606, v629), 1);
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v606, v599, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v632), R([vdupq_n_u32(0); 1])));
											break 'b86;
										} else {
											break 'b86;
										}
									}
									'b89: {
										v638 = v484;
										v640 = lda_u64(add64(v599, splat64(600u64 as u64)), v538);
										v645 = add64(v599, add64(v640, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
										v646 = v638;
										sta_u32(v645, v538, v646);
										i71cade3e6c1af1eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v538, v599, v201, v646);
										v649 = and_r(v538, v475);
										v650 = any(&v649);
										if v650 {
											v652 = (((v210 as u64)) as *const u32).read_unaligned();
											v653 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v649, v77, v652);
											v654 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v655 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v77 as u64); 8], &v649, 176);
											v660 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v175), splat(2u32 as u32))));
											v663 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v649, v660), 1);
											v664 = i9b0a959611412897(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v649, v655, splat64(v153 as u64), v468, v205, v663);
											v665 = cne_r(v664, splat(4294967295u32 as u32));
											v666 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											iebc9f9bc986d62eb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v649, splat64(v77 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v653 as u64), v176, v654, v205, v665, orr_r(v666, add_r(v201, splat(1u32 as u32))));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									v674 = and_r(v474, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v675 = and_r(v538, v674);
									v676 = any(&v675);
									if v676 {
										v678 = (((v210 as u64)) as *const u32).read_unaligned();
										v679 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v675, v77, v678);
										v680 = (((v207 as u64)) as *const u32).read_unaligned();
										v681 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v675, v77, v680);
										v683 = (((v681.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i0e71185977bd6791(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v675, splat64(v679 as u64), splat(v683 as u32), v176, v599, v201);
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

/// `po_kind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i005818b548d32ec8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = ia81b5224ae3d4b7d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v9, v14);
	v16 = fla((cx.fp as u64).wrapping_add(16128), 80);
	ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v15);
	v18 = fla((cx.fp as u64).wrapping_add(28160), 80);
	cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
	v20 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v16, v14, splat(4u32 as u32));
	return v20;
}

/// `runs_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i007cecaafe7f562f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = (l64(a0)[first(&v3) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
							v42 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, v25);
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v53 = bsl_r(v48, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v48, v53, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = i4475bf45dfdfd5ad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `probe_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00e0e66ecc561dc1(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v12: R<1>;
	let mut v24: u64;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v166: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v168: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v169: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v263: bool;
	let mut v202: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v307: R<1>;
	let mut v322: bool;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v324: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v387: bool;
	let mut v347: bool;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v389: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v399: u32;
	let mut v400: R<2>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v416: bool;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v418: R<1>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v505: R<1>;
	let mut v433: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: R<2>;
	let mut v447: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: u64;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v543: bool;
	let mut v534: R<2>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v545: R<1>;
	let mut v464: R<1>;
	let mut v561: u32;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v578: bool;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v580: R<1>;
	let mut v595: R<2>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v602: R<2>;
	let mut v609: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v613: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<2>;
	let mut v618: R<1>;
	let mut v623: bool;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v625: R<2>;
	let mut v652: R<1>;
	let mut v639: R<2>;
	let mut v640: u32;
	let mut v641: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v626: R<2>;
	let mut v627: u32;
	let mut v628: R<2>;
	let mut v630: R<1>;
	let mut v648: R<1>;
	'b4: {
		v12 = k;
		v24 = 0u64;
		v31 = (l64(a0)[first(&v12) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v12, v33);
		v35 = any(&v34);
		if v35 {
			v38 = lda_u32(add64(a0, splat64(308u64 as u64)), v12);
			(v44, v45, v46) = (v12, v38, splat(0u32 as u32));
			'l3: loop {
				v47 = any(&v44);
				if v47 {
					v50 = cne_r(v45, splat(4294967295u32 as u32));
					v51 = and_r(v44, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = fla((cx.fp as u64).wrapping_add(768), 80);
							v56 = fla((cx.fp as u64).wrapping_add(3328), 80);
							v57 = (l64(a0)[first(&v51) & 7] as u64);
							v59 = eq64(a0, splat64(v57 as u64));
							v60 = bic_r(v51, v59);
							v61 = any(&v60);
							if v61 {
								if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v51, a0, v45);
								v65 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v51, 80);
								break 'b11;
							} else {
								ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v51, v57, v45);
								v69 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v51, 80);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v51, 80);
						v73 = fla((cx.fp as u64).wrapping_add(816), 80);
						v74 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
						v75 = fla((cx.fp as u64).wrapping_add(812), 80);
						v76 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
						v77 = sub_r(v74, v76);
						v78 = fla((cx.fp as u64).wrapping_add(820), 80);
						v79 = ld_u32(((cx.fp as u64).wrapping_add(820)) as *const u8, iota(0), 80);
						v80 = bsl_r(v51, v79, v45);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(768), iota(0), 80), &v51, 80);
						v84 = ceq_r(v77, splat(0u32 as u32));
						v85 = and_r(v51, v84);
						v86 = bic_r(v51, v85);
						v87 = any(&v86);
						if v87 {
							'b18: {
								v89 = fla((cx.fp as u64).wrapping_add(832), 80);
								v90 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v91 = v90;
								v92 = and_r(v86, v91);
								v93 = any(&v92);
								if v93 {
									'b19: {
										v96 = add64(a0, splat64(304u64 as u64));
										v97 = lda_u32(v96, v92);
										v99 = cne_r(v97, splat(0u32 as u32));
										v100 = and_r(v92, v99);
										v101 = bic_r(v92, v99);
										v102 = any(&v100);
										if v102 {
											v110 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
											v112 = lda_u64(add64(a0, splat64(280u64 as u64)), v100);
											v120 = lda_u64(add64(v110, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v112, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
											v123 = v120;
											break 'b19;
										} else {
											v123 = splat64(v24 as u64);
											break 'b19;
										}
									}
									v124 = bsl_w(v101, splat64(0u64 as u64), v123);
									v126 = eq64(v124, splat64(0u64 as u64));
									v127 = and_r(v92, v126);
									v129 = bsl_r(v127, add_r(v46, v77), v46);
									v130 = orr_r(v85, v127);
									v131 = bic_r(v92, v130);
									v132 = any(&v131);
									if v132 {
										v134 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
										v136 = lda_u32(add64(v134, splat64(632u64 as u64)), v131);
										v138 = v124;
										v145 = mul64(shr64(add64(add64(v138, mul64(splat64(4u64 as u64), add64(cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v146 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
										v147 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v131, a0, 0u32);
										v160 = lda_u32(add64(v146, add64(v124, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v136)), R([vdupq_n_u32(0); 1])))), v131);
										(v163, v164, v165) = (v131, v160, v129);
										'l26: loop {
											'b34: {
												v166 = any(&v163);
												if v166 {
													v172 = cne_r(v164, splat(0u32 as u32));
													v173 = and_r(v163, v172);
													v174 = any(&v173);
													if v174 {
														'b41: {
															v177 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
															v179 = sub_r(add_r(v177, v164), splat(1u32 as u32));
															v180 = lda_u32(v96, v173);
															v181 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v173, a0, v55, v179, v180);
															v182 = ceq_r(v181, splat((0i64 as i32) as u32));
															v183 = v182;
															v184 = and_r(v173, v183);
															v185 = any(&v184);
															if v185 {
																v188 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
																v191 = i0246c7d0b814d9a0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v184, a0, v55, sub_r(add_r(v188, v164), splat(1u32 as u32)));
																v193 = bsl_r(v184, ceq_r(v191, R([vdupq_n_u32(0); 1])), v182);
																v196 = v193;
																break 'b41;
															} else {
																v196 = v182;
																break 'b41;
															}
														}
														v197 = v196;
														v198 = and_r(v173, v197);
														v200 = bsl_r(v198, add_r(v165, splat(1u32 as u32)), v165);
														if v174 {
															v202 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
															v209 = lda_u32(add64(v202, add64(v145, cat_w(mul_r(splat(4u32 as u32), sub_r(v164, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v173);
															v210 = bsl_r(v173, v209, v164);
															(v163, v164, v165) = (v173, v210, v200);
															continue 'l26;
														} else {
															v168 = v200;
															break 'b34;
														}
													} else {
														v168 = v165;
														break 'b34;
													}
												} else {
													v168 = v165;
													break 'b34;
												}
											}
											v169 = orr_r(v130, v131);
											(v105, v106) = (v169, v168);
											break 'b18;
										}
									} else {
										(v105, v106) = (v130, v129);
										break 'b18;
									}
								} else {
									(v105, v106) = (v85, v46);
									break 'b18;
								}
							}
							v107 = bic_r(v86, v105);
							v108 = any(&v107);
							if v108 {
								'b27: {
									v213 = add64(a0, splat64(304u64 as u64));
									v214 = lda_u32(v213, v107);
									v215 = cne_r(v214, splat(0u32 as u32));
									v216 = v215;
									v217 = and_r(v107, v216);
									v218 = any(&v217);
									if v218 {
										v221 = i822007044823e84f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v217, a0, v45);
										v223 = bsl_r(v217, ceq_r(v221, R([vdupq_n_u32(0); 1])), v215);
										v226 = v223;
										break 'b27;
									} else {
										v226 = v215;
										break 'b27;
									}
								}
								v227 = v226;
								v228 = and_r(v107, v227);
								v229 = orr_r(v105, v228);
								v230 = bic_r(v107, v229);
								v231 = any(&v230);
								if v231 {
									v233 = ibb0f333e1aa561c9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v230, a0, v55);
									v234 = v233;
									v235 = and_r(v230, v234);
									v236 = add64(a0, splat64(332u64 as u64));
									v237 = lda_u32(v236, v235);
									v238 = add64(a0, splat64(328u64 as u64));
									v239 = lda_u32(v238, v235);
									v242 = bsl_r(v235, add_r(v106, sub_r(v237, v239)), v106);
									v243 = orr_r(v229, v235);
									v244 = bic_r(v230, v243);
									v245 = any(&v244);
									if v245 {
										v248 = lda_u32(v213, v244);
										v250 = ceq_r(v248, splat(0u32 as u32));
										v251 = and_r(v244, v250);
										v253 = bsl_r(v251, add_r(v242, v77), v242);
										v254 = orr_r(v243, v251);
										v255 = bic_r(v244, v254);
										v256 = any(&v255);
										if v256 {
											(v261, v262) = (v255, splat(0u32 as u32));
											'l42: loop {
												'b49: {
													v263 = any(&v261);
													if v263 {
														'b50: {
															v271 = lda_u32(v213, v261);
															v272 = clt_r(v262, v271);
															v273 = v272;
															v274 = and_r(v261, v273);
															v275 = fla((cx.fp as u64).wrapping_add(824), 80);
															v276 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 80);
															v278 = and_r(v272, clt_r(v262, v276));
															v279 = v278;
															v280 = and_r(v261, v279);
															v281 = any(&v280);
															if v281 {
																v284 = fla((cx.fp as u64).wrapping_add(792), 80);
																v285 = ld_u64(((cx.fp as u64).wrapping_add(792)) as *const u8, iota(0), 80);
																v288 = lda_u8(add64(v285, cat_w(v262, R([vdupq_n_u32(0); 1]))), v280);
																v289 = v288;
																v291 = lda_u64(add64(a0, splat64(280u64 as u64)), v280);
																v298 = bsl_r(v280, ceq_r(v289, and_r((lo::<1, 2>(shrv64(v291, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v262), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v278);
																v301 = v298;
																break 'b50;
															} else {
																v301 = v278;
																break 'b50;
															}
														}
														v302 = v301;
														v303 = and_r(v261, v302);
														v304 = any(&v303);
														if v304 {
															v307 = bsl_r(v303, add_r(v262, splat(1u32 as u32)), v262);
															(v261, v262) = (v303, v307);
															continue 'l42;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												}
												'b56: {
													v265 = lda_u32(v213, v255);
													v267 = ceq_r(v262, v265);
													v268 = and_r(v255, v267);
													v269 = any(&v268);
													if v269 {
														v310 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
														v311 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
														(v319, v320, v321) = (v268, v310, v311);
														'l55: loop {
															'b63: {
																v322 = any(&v319);
																if v322 {
																	v327 = clt_r(v320, v321);
																	v328 = and_r(v319, v327);
																	v329 = any(&v328);
																	if v329 {
																		v333 = R(core::array::from_fn(|r| vshlq_u32(add_r(v320, v321).0[r], vdupq_n_s32(-1))));
																		v334 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v328, a0, v55, v333, v262);
																		v336 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v334.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v337 = and_r(v328, v336);
																		v338 = bic_r(v328, v336);
																		v340 = bsl_r(v337, add_r(v333, splat(1u32 as u32)), v320);
																		v341 = bsl_r(v338, v333, v321);
																		(v319, v320, v321) = (v328, v340, v341);
																		continue 'l55;
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															v324 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
															(v344, v345, v346) = (v268, v320, v324);
															'l65: loop {
																'b75: {
																	v347 = any(&v344);
																	if v347 {
																		v355 = clt_r(v345, v346);
																		v356 = and_r(v344, v355);
																		v357 = any(&v356);
																		if v357 {
																			v361 = R(core::array::from_fn(|r| vshlq_u32(add_r(v345, v346).0[r], vdupq_n_s32(-1))));
																			v362 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v356, a0, v55, v361, v262);
																			v364 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v362.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v365 = and_r(v356, v364);
																			v366 = bic_r(v356, v364);
																			v368 = bsl_r(v365, add_r(v361, splat(1u32 as u32)), v345);
																			v369 = bsl_r(v366, v361, v346);
																			(v344, v345, v346) = (v356, v368, v369);
																			continue 'l65;
																		} else {
																			break 'b75;
																		}
																	} else {
																		break 'b75;
																	}
																}
																v351 = bsl_r(v268, add_r(v253, sub_r(v345, v320)), v253);
																v352 = orr_r(v254, v268);
																(v314, v315) = (v352, v351);
																break 'b56;
															}
														}
													} else {
														(v314, v315) = (v254, v253);
														break 'b56;
													}
												}
												v316 = bic_r(v255, v314);
												v317 = any(&v316);
												if v317 {
													v372 = fla((cx.fp as u64).wrapping_add(9216), 80);
													cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v316, 80);
													v374 = fla((cx.fp as u64).wrapping_add(9280), 80);
													v375 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v376 = v375;
													v377 = bic_r(v316, v376);
													v378 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v380 = lda_u32(add64(v378, splat64(36u64 as u64)), v377);
													v381 = bsl_r(v377, v380, splat(0u32 as u32));
													(v384, v385, v386) = (v316, splat(0u32 as u32), splat(4294967295u32 as u32));
													'l64: loop {
														'b72: {
															v387 = any(&v384);
															if v387 {
																v391 = clt_r(v385, v381);
																v394 = and_r(v391, ceq_r(v386, splat(4294967295u32 as u32)));
																v395 = and_r(v384, v394);
																v396 = any(&v395);
																if v396 {
																	v399 = (words1(v385)[first(&v395) & 7] as u32);
																	v400 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v395, v55, v399);
																	v402 = lda_u32(add64(v400, splat64(4u64 as u64)), v395);
																	v403 = ceq_r(v402, splat(2u32 as u32));
																	v404 = v403;
																	v405 = and_r(v395, v404);
																	v407 = lda_u32(add64(v400, splat64(0u64 as u64)), v405);
																	v408 = lda_u32(v213, v405);
																	v410 = and_r(v403, cge_r(v407, v408));
																	(v413, v414, v415) = (v395, splat(0u32 as u32), v410);
																	'l76: loop {
																		'b85: {
																			v416 = any(&v413);
																			if v416 {
																				v425 = lda_u32(v213, v413);
																				v428 = and_r(clt_r(v414, v425), v415);
																				v429 = and_r(v413, v428);
																				v430 = any(&v429);
																				if v430 {
																					v433 = add64(v400, splat64(8u64 as u64));
																					v437 = lda_u16(add64(v433, cat_w(mul_r(splat(2u32 as u32), v414), R([vdupq_n_u32(0); 1]))), v429);
																					v438 = v437;
																					v440 = lda_u64(add64(a0, splat64(280u64 as u64)), v429);
																					v447 = bsl_r(v429, ceq_r(v438, and_r((lo::<1, 2>(shrv64(v440, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v414), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v415);
																					if v430 {
																						v451 = bsl_r(v429, add_r(v414, splat(1u32 as u32)), v414);
																						(v413, v414, v415) = (v429, v451, v447);
																						continue 'l76;
																					} else {
																						v418 = v447;
																						break 'b85;
																					}
																				} else {
																					v418 = v415;
																					break 'b85;
																				}
																			} else {
																				v418 = v415;
																				break 'b85;
																			}
																		}
																		'b96: {
																			v420 = ceq_r(v418, R([vdupq_n_u32(0); 1]));
																			v421 = and_r(v395, v420);
																			v422 = bic_r(v395, v421);
																			v423 = any(&v422);
																			if v423 {
																				i2c7007aee2417bd6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v422, a0, v400);
																				v455 = lda_u32(v236, v422);
																				v456 = lda_u32(v238, v422);
																				v458 = bsl_r(v422, sub_r(v455, v456), v386);
																				v461 = v458;
																				break 'b96;
																			} else {
																				v461 = v386;
																				break 'b96;
																			}
																		}
																		if v396 {
																			v464 = bsl_r(v395, add_r(v385, splat(1u32 as u32)), v385);
																			(v384, v385, v386) = (v395, v464, v461);
																			continue 'l64;
																		} else {
																			v389 = v461;
																			break 'b72;
																		}
																	}
																} else {
																	v389 = v386;
																	break 'b72;
																}
															} else {
																v389 = v386;
																break 'b72;
															}
														}
														if v317 {
															'b88: {
																v467 = ceq_r(v389, splat(4294967295u32 as u32));
																v468 = v467;
																v469 = and_r(v316, v468);
																v470 = lda_u32(v213, v469);
																v472 = and_r(v467, ceq_r(v470, splat(1u32 as u32)));
																v473 = v472;
																v474 = and_r(v316, v473);
																v475 = fla((cx.fp as u64).wrapping_add(800), 80);
																v476 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																v478 = and_r(v472, ne64(v476, splat64(0u64 as u64)));
																v479 = v478;
																v480 = and_r(v316, v479);
																v481 = fla((cx.fp as u64).wrapping_add(808), 80);
																v482 = ld_u32(((cx.fp as u64).wrapping_add(808)) as *const u8, iota(0), 80);
																v485 = and_r(v478, cne_r(v482, splat(2u32 as u32)));
																v486 = and_r(v316, v485);
																v487 = any(&v486);
																if v487 {
																	v490 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																	v492 = lda_u64(add64(a0, splat64(280u64 as u64)), v486);
																	v496 = i5296aa4eb0c132ee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v486, v490, and_r((lo::<1, 2>(shr64(v492, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v498 = v496;
																	v500 = ne64(v498, splat64(0u64 as u64));
																	v501 = and_r(v486, v500);
																	v502 = any(&v501);
																	if v502 {
																		'b97: {
																			v515 = fla((cx.fp as u64).wrapping_add(7168), 8);
																			v516 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, a0, 0u32);
																			v517 = fla((cx.fp as u64).wrapping_add(7424), 8);
																			v518 = (l64(v498)[first(&v501) & 7] as u64);
																			v520 = eq64(v498, splat64(v518 as u64));
																			v521 = bic_r(v501, v520);
																			v522 = any(&v521);
																			if v522 {
																				i24b9d1c835c8b5d1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, v498, v516);
																				v526 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v501, 8);
																				break 'b97;
																			} else {
																				i376bdd880cde7963(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, v518, v516);
																				v530 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v501, 8);
																				break 'b97;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v501, 8);
																		v534 = fla((cx.fp as u64).wrapping_add(7172), 8);
																		v535 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																		v536 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																		v538 = bsl_r(v501, sub_r(v535, v536), v389);
																		v505 = v538;
																		break 'b88;
																	} else {
																		v505 = v389;
																		break 'b88;
																	}
																} else {
																	v505 = v389;
																	break 'b88;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v316, 80);
															v507 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
															v508 = v507;
															v509 = bic_r(v316, v508);
															v510 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
															v512 = lda_u32(add64(v510, splat64(36u64 as u64)), v509);
															v513 = bsl_r(v509, v512, splat(0u32 as u32));
															(v540, v541, v542) = (v316, splat(0u32 as u32), v505);
															'l95: loop {
																'b104: {
																	v543 = any(&v540);
																	if v543 {
																		v553 = clt_r(v541, v513);
																		v556 = and_r(v553, ceq_r(v542, splat(4294967295u32 as u32)));
																		v557 = and_r(v540, v556);
																		v558 = any(&v557);
																		if v558 {
																			v561 = (words1(v541)[first(&v557) & 7] as u32);
																			v562 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v557, v55, v561);
																			v564 = lda_u32(add64(v562, splat64(4u64 as u64)), v557);
																			v565 = ceq_r(v564, splat(0u32 as u32));
																			v566 = v565;
																			v567 = and_r(v557, v566);
																			v569 = lda_u32(add64(v562, splat64(0u64 as u64)), v567);
																			v570 = lda_u32(v213, v567);
																			v572 = and_r(v565, ceq_r(v569, v570));
																			(v575, v576, v577) = (v557, splat(0u32 as u32), v572);
																			'l105: loop {
																				'b110: {
																					v578 = any(&v575);
																					if v578 {
																						v587 = lda_u32(v213, v575);
																						v590 = and_r(clt_r(v576, v587), v577);
																						v591 = and_r(v575, v590);
																						v592 = any(&v591);
																						if v592 {
																							v595 = add64(v562, splat64(8u64 as u64));
																							v599 = lda_u16(add64(v595, cat_w(mul_r(splat(2u32 as u32), v576), R([vdupq_n_u32(0); 1]))), v591);
																							v600 = v599;
																							v602 = lda_u64(add64(a0, splat64(280u64 as u64)), v591);
																							v609 = bsl_r(v591, ceq_r(v600, and_r((lo::<1, 2>(shrv64(v602, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v576), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v577);
																							if v592 {
																								v613 = bsl_r(v591, add_r(v576, splat(1u32 as u32)), v576);
																								(v575, v576, v577) = (v591, v613, v609);
																								continue 'l105;
																							} else {
																								v580 = v609;
																								break 'b110;
																							}
																						} else {
																							v580 = v577;
																							break 'b110;
																						}
																					} else {
																						v580 = v577;
																						break 'b110;
																					}
																				}
																				'b116: {
																					v582 = ceq_r(v580, R([vdupq_n_u32(0); 1]));
																					v583 = and_r(v557, v582);
																					v584 = bic_r(v557, v583);
																					v585 = any(&v584);
																					if v585 {
																						(v620, v621, v622) = (v584, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																						'l115: loop {
																							'b123: {
																								v623 = any(&v620);
																								if v623 {
																									v632 = lda_u32(v213, v620);
																									v634 = clt_r(v621, v632);
																									v635 = and_r(v620, v634);
																									v636 = any(&v635);
																									if v636 {
																										v639 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																										v640 = (words1(v621)[first(&v635) & 7] as u32);
																										v641 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v635, a0, v640);
																										v643 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v635, v639, 0u32, v622, v641);
																										v644 = bsl_w(v635, v643, v622);
																										if v636 {
																											v648 = bsl_r(v635, add_r(v621, splat(1u32 as u32)), v621);
																											(v620, v621, v622) = (v635, v648, v644);
																											continue 'l115;
																										} else {
																											v625 = v644;
																											break 'b123;
																										}
																									} else {
																										v625 = v622;
																										break 'b123;
																									}
																								} else {
																									v625 = v622;
																									break 'b123;
																								}
																							}
																							v626 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																							v627 = (words1(v541)[first(&v584) & 7] as u32);
																							v628 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v584, v626, 0u32, v627, v625);
																							v630 = bsl_r(v584, (lo::<1, 2>(v628)), v542);
																							v618 = v630;
																							break 'b116;
																						}
																					} else {
																						v618 = v542;
																						break 'b116;
																					}
																				}
																				if v558 {
																					v652 = bsl_r(v557, add_r(v541, splat(1u32 as u32)), v541);
																					(v540, v541, v542) = (v557, v652, v618);
																					continue 'l95;
																				} else {
																					v545 = v618;
																					break 'b104;
																				}
																			}
																		} else {
																			v545 = v542;
																			break 'b104;
																		}
																	} else {
																		v545 = v542;
																		break 'b104;
																	}
																}
																v547 = ceq_r(v545, splat(4294967295u32 as u32));
																v548 = bic_r(v316, v547);
																v551 = bsl_r(v316, add_r(v315, bsl_r(v548, v545, v77)), v315);
																(v44, v45, v46) = (v51, v80, v551);
																continue 'l3;
															}
														} else {
															(v44, v45, v46) = (v51, v80, v315);
															continue 'l3;
														}
													}
												} else {
													(v44, v45, v46) = (v51, v80, v315);
													continue 'l3;
												}
											}
										} else {
											(v44, v45, v46) = (v51, v80, v253);
											continue 'l3;
										}
									} else {
										(v44, v45, v46) = (v51, v80, v242);
										continue 'l3;
									}
								} else {
									(v44, v45, v46) = (v51, v80, v106);
									continue 'l3;
								}
							} else {
								(v44, v45, v46) = (v51, v80, v106);
								continue 'l3;
							}
						} else {
							(v44, v45, v46) = (v51, v80, v46);
							continue 'l3;
						}
					} else {
						v42 = v46;
						break 'b4;
					}
				} else {
					v42 = v46;
					break 'b4;
				}
			}
		} else {
			v40 = iac635ffda0bc4997(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, v31);
			v42 = v40;
			break 'b4;
		}
	}
	return v42;
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00f32ec67fc57d79(cx: Cx) {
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
	iffc55561eea16c3f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i012e0185cf55164c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v119: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v182: u32;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v194: u32;
	let mut v195: u32;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(57856);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v6, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(60928), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(60928), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v128 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v129 = v67.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, v53, v130);
			v132 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v133 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, v131, v133);
			v136 = fla((cx.fp as u64).wrapping_add(44032), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(44032), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v139 = (((v129 as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, v53, v139);
			(v142, v143, v144) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v147 = add_r(splat(v79.wrapping_mul(64u32).wrapping_add(v142) as u32), a30);
					v149 = clt_r(add_r(splat(v142 as u32), a30), splat(64u32 as u32));
					v150 = v149;
					v151 = and_r(v6, v150);
					v152 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
					v155 = and_r(v149, clt_r(v147, v152));
					v156 = and_r(v6, v155);
					v157 = bic_r(v6, v155);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 64);
					v159 = fla((cx.fp as u64).wrapping_add(34840), 64);
					v160 = ld_u32(((cx.fp as u64).wrapping_add(34840)) as *const u8, iota(0), 64);
					v165 = lda_u32(add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v156);
					v166 = bsl_r(v157, splat((0i64 as i32) as u32), v165);
					v168 = cne_r(v166, splat((0i64 as i32) as u32));
					v169 = bic_r(v6, v168);
					v171 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, bsl_r(v169, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v172 = v143.wrapping_add(v171);
					v174 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v166.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v175 = bic_r(v6, v174);
					v177 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v6, bsl_r(v175, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v178 = v144.wrapping_add(v177);
					v179 = any(&v6);
					if v179 {
						v182 = v142.wrapping_add(a31);
						if v179 {
							if ((v182 < 64u32)) {
								(v142, v143, v144) = (v182, v172, v178);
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
				if v83 {
					v190 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 64);
					v191 = (((cx.fp as u64).wrapping_add(34816).wrapping_add(first(&v82) as u64 * 64)) as *const u64).read_unaligned();
					v192 = fla((cx.fp as u64).wrapping_add(34844), 64);
					v193 = ld_u32(((cx.fp as u64).wrapping_add(34844)) as *const u8, iota(0), 64);
					v194 = (((cx.fp as u64).wrapping_add(34844).wrapping_add(first(&v82) as u64 * 64)) as *const u32).read_unaligned();
					v195 = 4u32.wrapping_mul(v79);
					(((v191.wrapping_add(((v194.wrapping_add(v195) as u64))) as u64)) as *mut u32).write_unaligned(v172);
					v200 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 64);
					v201 = (((cx.fp as u64).wrapping_add(34816).wrapping_add(first(&v82) as u64 * 64)) as *const u64).read_unaligned();
					v202 = fla((cx.fp as u64).wrapping_add(34848), 64);
					v203 = ld_u32(((cx.fp as u64).wrapping_add(34848)) as *const u8, iota(0), 64);
					v204 = (((cx.fp as u64).wrapping_add(34848).wrapping_add(first(&v82) as u64 * 64)) as *const u32).read_unaligned();
					(((v201.wrapping_add(((v204.wrapping_add(v195) as u64))) as u64)) as *mut u32).write_unaligned(v178);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01799f110b9c0336(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = i2d0e441889a7799d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i018eb7b0fa21b2fc(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ia6cdf9c215170f47(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01d91687fcfee677(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<2>, a8: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v157: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v177: R<2>;
	let mut v184: R<2>;
	let mut v191: R<2>;
	let mut v197: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v395: R<1>;
	let mut v399: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v387: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v390: R<1>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v36 = i2a5208dcafdd21d0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a6);
		v37 = ibe3becf3ef84e25b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a6);
		v39 = lda_u32(add64(a0, splat64(180u64 as u64)), v3);
		v40 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v39, a6);
		v41 = fla((cx.fp as u64).wrapping_add(22272), 80);
		v42 = (l64(a0)[first(&v3) & 7] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v40);
			v49 = fla((cx.fp as u64).wrapping_add(34304), 80);
			cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(34304), &v3, 80);
			break 'b3;
		} else {
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(34304), 80);
			cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(34304), &v3, 80);
			break 'b3;
		}
	}
	'b6: {
		v56 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v41, a6, splat(5u32 as u32));
		v57 = i1cd429b3901c7056(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a4, a5, v36, v37);
		v58 = fla((cx.fp as u64).wrapping_add(10496), 4);
		{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v60 = fla((cx.fp as u64).wrapping_add(9984), 4);
		v61 = fla((cx.fp as u64).wrapping_add(10240), 4);
		v62 = i301361f6c3d207b0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, a4, a5, a6, v57, v60, v61);
		v63 = v62;
		v64 = and_r(v3, v63);
		v65 = bic_r(v3, v63);
		v66 = any(&v64);
		if v66 {
			v68 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9984)) as *const u32).add(8 * r))));
			v69 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10240)) as *const u32).add(8 * r))));
			v70 = i76e2d786dcca5bb5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v64, a1, v56, v57, v68, v69, v58);
			v73 = v70;
			break 'b6;
		} else {
			v73 = splat(v17 as u32);
			break 'b6;
		}
	}
	'b9: {
		v74 = bsl_r(v65, splat(4294967295u32 as u32), v73);
		v76 = ceq_r(v74, splat(4294967295u32 as u32));
		v77 = and_r(v3, v76);
		v78 = any(&v77);
		if v78 {
			v81 = ceq_r(v57, splat(0u32 as u32));
			v82 = bic_r(v77, v81);
			v85 = icebc4ce56d51248c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v77, a1, v56, bsl_r(v82, sub_r(v57, splat(1u32 as u32)), splat(0u32 as u32)));
			v87 = ceq_r(v85, splat(4294967295u32 as u32));
			v88 = bic_r(v77, v87);
			v89 = bsl_r(v88, splat(11u32 as u32), splat(10u32 as u32));
			(v92, v93) = (v77, v89);
			break 'b9;
		} else {
			(v92, v93) = (v15, splat(v17 as u32));
			break 'b9;
		}
	}
	'b14: {
		v94 = bic_r(v3, v92);
		v95 = any(&v94);
		if v95 {
			'b15: {
				v97 = sub_r(v57, splat(1u32 as u32));
				v98 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
				v99 = i14a7a20937bf9c8b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v94, a1, v98);
				v100 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
				v106 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v100)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v94);
				v107 = and_r(v106, splat(255u32 as u32));
				v109 = cne_r(v74, splat(0u32 as u32));
				v110 = and_r(v94, v109);
				v111 = any(&v110);
				if v111 {
					v116 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
					v117 = add_r(splat(1u32 as u32), v74);
					v119 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v116));
					v124 = lda_u32(add64(a1, cat_w(add_r(v119, mul_r(splat(4u32 as u32), v117)), R([vdupq_n_u32(0); 1]))), v110);
					v127 = bsl_r(v110, and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v107);
					v130 = bsl_r(v110, and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v97);
					v132 = bsl_r(v110, R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v134 = and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v137 = and_r(v99, clt_r(v134, splat(2u32 as u32)));
					v138 = bic_r(v110, v137);
					v141 = bsl_r(v110, bsl_r(v138, v134, sub_r(splat(1u32 as u32), v134)), v97);
					(v144, v145, v146, v147) = (v130, v127, v132, v141);
					break 'b15;
				} else {
					(v144, v145, v146, v147) = (v97, v107, splat(528u32 as u32), v97);
					break 'b15;
				}
			}
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v94, splat(9u32 as u32));
			v157 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v157, v94, (lo::<1, 2>(v56)));
			v164 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v165 = add_r(v144, splat(1u32 as u32));
			sta_u32(v164, v94, v165);
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v94, v145);
			v177 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v177, v94, (lo::<1, 2>(v36)));
			v184 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v184, v94, (lo::<1, 2>(v37)));
			v191 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v191, v94, splat(4294967295u32 as u32));
			v197 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v197, v94, splat(0u32 as u32));
			(v200, v201, v202, v203, v204, v205) = (v94, splat(0u32 as u32), splat(4294967295u32 as u32), v93, v92, splat(0u32 as u32));
			'l16: loop {
				'b21: {
					v206 = any(&v200);
					if v206 {
						v216 = cle_r(v201, v144);
						v217 = and_r(v200, v216);
						v218 = any(&v217);
						if v218 {
							'b28: {
								v221 = add_r(a3, splat(8u32 as u32));
								v222 = mul_r(splat(4u32 as u32), v201);
								v223 = add_r(v221, v222);
								v227 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1])));
								sta_u32(v227, v217, splat(0u32 as u32));
								v230 = ceq_r(v201, v144);
								v231 = bic_r(v217, v230);
								v234 = bsl_r(v231, and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v222.0[r], vdupq_n_u32(31))))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v235 = fla((cx.fp as u64).wrapping_add(14336), 8);
								{ let i = words1(iota(0)); stj_u64(v217, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v238 = cne_r(v234, splat(15u32 as u32));
								v239 = and_r(v217, v238);
								v240 = any(&v239);
								if v240 {
									'b31: {
										v243 = bic_r(v239, v230);
										v244 = any(&v243);
										if v244 {
											'b34: {
												v255 = ceq_r(v234, splat(14u32 as u32));
												v256 = bic_r(v243, v255);
												v257 = any(&v256);
												if v257 {
													v269 = and_r(v99, clt_r(v234, splat(2u32 as u32)));
													v270 = bic_r(v256, v269);
													v273 = bsl_r(v256, bsl_r(v270, v234, sub_r(splat(1u32 as u32), v234)), v97);
													v276 = v273;
													break 'b34;
												} else {
													v276 = v97;
													break 'b34;
												}
											}
											v277 = bsl_r(v243, v276, v147);
											v260 = v277;
											break 'b31;
										} else {
											v260 = v147;
											break 'b31;
										}
									}
									'b40: {
										v261 = ica5a68d1930d0b27(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v239, a0, a1, a4, a5, a6, v260);
										v263 = ceq_r(v261, splat(4294967295u32 as u32));
										v264 = bic_r(v239, v263);
										v265 = any(&v264);
										if v265 {
											v280 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v264, a0, a4, cat_w(v261, R([vdupq_n_u32(0); 1])), v235);
											v281 = bsl_r(v264, v280, splat(0u32 as u32));
											v284 = v281;
											break 'b40;
										} else {
											v284 = splat(0u32 as u32);
											break 'b40;
										}
									}
									v285 = bsl_r(v239, v284, splat(7u32 as u32));
									v286 = and_r(v239, v263);
									{ let i = words1(iota(0)); stj_u64(v286, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v247 = v285;
									break 'b28;
								} else {
									v247 = splat(7u32 as u32);
									break 'b28;
								}
							}
							'b39: {
								v249 = ceq_r(v247, splat(1u32 as u32));
								v250 = and_r(v217, v249);
								v251 = bic_r(v217, v249);
								v252 = any(&v250);
								if v252 {
									v289 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v290 = i49c5511354424bdf(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v250, a1, a2, v223, v289);
									v292 = cne_r(v290, splat(4294967295u32 as u32));
									v293 = and_r(v250, v292);
									v294 = bic_r(v250, v292);
									v295 = bsl_r(v293, splat(2u32 as u32), v247);
									v301 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v290, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v293);
									v302 = bsl_r(v293, v301, splat(0u32 as u32));
									v303 = any(&v294);
									if v303 {
										'b45: {
											v328 = and_r(v294, v230);
											v329 = bic_r(v294, v230);
											v330 = any(&v328);
											if v330 {
												v333 = lda_u32(a7, v328);
												v334 = bsl_r(v328, v333, v202);
												v335 = lda_u32(a7, v328);
												sta_u32(a7, v328, add_r(v335, splat(1u32 as u32)));
												v340 = bsl_r(v328, orr_r(orr_r(v334, splat(64768u32 as u32)), splat(0u32 as u32)), v302);
												(v343, v344) = (v340, v334);
												break 'b45;
											} else {
												(v343, v344) = (v302, v202);
												break 'b45;
											}
										}
										v345 = bsl_r(v329, splat(11u32 as u32), v203);
										v346 = orr_r(v204, v329);
										(v306, v307, v308, v309, v310) = (v295, v345, v346, v343, v344);
										break 'b39;
									} else {
										(v306, v307, v308, v309, v310) = (v295, v203, v204, v302, v202);
										break 'b39;
									}
								} else {
									(v306, v307, v308, v309, v310) = (v247, v203, v204, splat(0u32 as u32), v202);
									break 'b39;
								}
							}
							'b46: {
								v312 = ceq_r(v306, splat(6u32 as u32));
								v313 = and_r(v251, v312);
								v314 = bic_r(v251, v312);
								v316 = cne_r(v201, v144);
								v317 = and_r(v313, v316);
								v318 = bsl_r(v317, splat(11u32 as u32), v307);
								v319 = orr_r(v308, v317);
								v321 = ceq_r(v306, splat(0u32 as u32));
								v322 = and_r(v314, v321);
								v323 = bsl_r(v322, splat(8u32 as u32), v318);
								v324 = orr_r(v319, v322);
								v325 = bic_r(v217, v324);
								v326 = any(&v325);
								if v326 {
									v348 = ceq_r(v306, splat(2u32 as u32));
									v350 = orr_r(v348, ceq_r(v306, splat(4u32 as u32)));
									v352 = orr_r(v350, ceq_r(v306, splat(5u32 as u32)));
									v355 = orr_r(v352, ceq_r(v306, splat(7u32 as u32)));
									v356 = and_r(v325, v355);
									v359 = bsl_r(v356, orr_r(v205, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v201.0[r], vdupq_n_u32(31))))))), v205);
									sta_u32(v227, v325, v306);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v325, v309);
									v371 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v372 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v371, v325, (lo::<1, 2>(v372)));
									v379 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v380 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v379, v325, (lo::<1, 2>(shr64(v380, (32u64 as u32) % 64))));
									v387 = v359;
									break 'b46;
								} else {
									v387 = v205;
									break 'b46;
								}
							}
							if v326 {
								v390 = bsl_r(v325, add_r(v201, splat(1u32 as u32)), v201);
								(v200, v201, v202, v203, v204, v205) = (v325, v390, v310, v323, v324, v387);
								continue 'l16;
							} else {
								(v208, v209, v210, v211) = (v324, v310, v387, v323);
								break 'b21;
							}
						} else {
							(v208, v209, v210, v211) = (v204, v202, v205, v203);
							break 'b21;
						}
					} else {
						(v208, v209, v210, v211) = (v204, v202, v205, v203);
						break 'b21;
					}
				}
				v212 = bic_r(v94, v208);
				v213 = any(&v212);
				if v213 {
					sta_u32(v191, v212, v209);
					sta_u32(v197, v212, v210);
					v395 = add_r(a3, splat(8u32 as u32));
					sta_u32(a8, v212, add_r(v395, mul_r(splat(4u32 as u32), v165)));
					v399 = bsl_r(v212, splat(0u32 as u32), v211);
					v114 = v399;
					break 'b14;
				} else {
					v114 = v211;
					break 'b14;
				}
			}
		} else {
			v114 = v93;
			break 'b14;
		}
	}
	return v114;
}

