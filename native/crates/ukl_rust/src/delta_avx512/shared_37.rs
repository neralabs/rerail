//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e1a399fd022d0ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v55: R<1>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	'b3: {
		v1 = k;
		v18 = 0u32;
		v22 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a10), splat(0u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v30 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v29, a11);
		v31 = ibe14e65ffb0b2d41(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v32 = ceq_r(v31, a9);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(v30, splat(8u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v37), 1);
			v41 = add_r(a8, splat(8u32 as u32));
			v44 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v41), 1);
			v46 = bsl_r(v34, ceq_r(v40, v44), v32);
			(v49, v50, v51, v52) = (v1, splat(0u32 as u32), splat(v18 as u32), v46);
			break 'b3;
		} else {
			(v49, v50, v51, v52) = (v1, splat(0u32 as u32), splat(v18 as u32), v32);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v53 = any(&v49);
			if v53 {
				v57 = add_r(a8, splat(8u32 as u32));
				v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v49, v57), 1);
				v61 = bsl_r(v49, v60, v51);
				v64 = and_r(clt_r(v50, v61), v52);
				v65 = and_r(v49, v64);
				v66 = any(&v65);
				if v66 {
					v69 = (words1(v50)[first(&v65) & 15] as u32);
					v70 = idcccce009428c129(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, a3, a4, a5, a6, a7, a8, v69);
					v71 = idcccce009428c129(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, a3, a4, a5, a6, a10, v30, v69);
					v73 = bsl_r(v65, eq64(v70, v71), v52);
					if v66 {
						v77 = bsl_r(v65, add_r(v50, splat(1u32 as u32)), v50);
						(v49, v50, v51, v52) = (v65, v77, v61, v73);
						continue 'l3;
					} else {
						v55 = v73;
						break 'b8;
					}
				} else {
					v55 = v52;
					break 'b8;
				}
			} else {
				v55 = v52;
				break 'b8;
			}
		}
		return v55;
	}
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e784666f5ef6c68(cx: Cx) {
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
	i43c92acadd586cac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e99a96fa2f7e9fd(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v379: bool;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<2>;
	let mut v439: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v469: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v404: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: u64;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v515: R<2>;
	let mut v519: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v428: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v219: bool;
	let mut v530: bool;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v599: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v635: R<1>;
	let mut v675: bool;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v690: R<2>;
	let mut v691: u64;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v699: R<2>;
	let mut v703: R<2>;
	let mut v711: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v657: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v725: bool;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: u64;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v846: bool;
	let mut v747: R<2>;
	let mut v751: R<2>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: bool;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v762: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v871: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v767: R<1>;
	let mut v768: R<2>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v787: R<2>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v891: R<1>;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v804: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v913: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v836: R<1>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = (l64(a0)[first(&v2) & 15] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v2, v33);
		v35 = (l64(a3)[first(&v2) & 15] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v2, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v2);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v2);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v50 = ie8e579b2d0c171e0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v2, v52);
			v54 = bic_r(v2, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v94 = i59b811ee9e547e45(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = i4b0785911263206c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = ifadf5eb84efa67df(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v11 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = id16fd08e41e6cb1f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v11 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = i4b0785911263206c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b58: {
									v195 = fla((cx.fp as u64).wrapping_add(11520), 352);
									v196 = fla((cx.fp as u64).wrapping_add(22784), 352);
									v197 = (l64(a0)[first(&v150) & 15] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										ica1d6aaa567de251(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla((cx.fp as u64).wrapping_add(68096), 352);
										cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v150, 352);
										break 'b58;
									} else {
										icc93b30fd53f32f5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla((cx.fp as u64).wrapping_add(68096), 352);
										cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v150, 352);
										break 'b58;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v150, 352);
								v212 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v195);
								(v214, v215, v216, v217, v218) = (v150, v212, v149, splat(0u32 as u32), v148);
								'l64: loop {
									'b74: {
										v219 = any(&v214);
										if v219 {
											v228 = cne_r(v215, splat(4294967295u32 as u32));
											v229 = and_r(v214, v228);
											v230 = any(&v229);
											if v230 {
												'b91: {
													v233 = and_r(v229, v154);
													v234 = any(&v233);
													if v234 {
														'b99: {
															v237 = cge_r(v215, v164);
															v238 = v237;
															v239 = bic_r(v233, v238);
															v240 = any(&v239);
															if v240 {
																v250 = i18a603bf0eb5d494(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v239, a0, v143, v215);
																v252 = bsl_r(v239, ceq_r(v250, R([vdupq_n_u32(0); 1])), v237);
																v255 = v252;
																break 'b99;
															} else {
																v255 = v237;
																break 'b99;
															}
														}
														v256 = bsl_r(v233, v255, v135);
														v243 = v256;
														break 'b91;
													} else {
														v243 = v135;
														break 'b91;
													}
												}
												'b110: {
													v244 = v243;
													v245 = and_r(v229, v244);
													v246 = bic_r(v229, v245);
													v247 = bic_r(v246, v216);
													v248 = any(&v247);
													if v248 {
														v258 = ice03342c2e6e3d88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, a0, a1, v50, v94, v215);
														v260 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
														v261 = and_r(v247, v260);
														v262 = orr_r(v245, v261);
														v263 = bic_r(v247, v262);
														v264 = bic_r(v263, v216);
														v265 = any(&v264);
														if v265 {
															'b126: {
																v274 = cne_r(v166, splat(4294967295u32 as u32));
																v275 = v274;
																v276 = and_r(v264, v275);
																v277 = any(&v276);
																if v277 {
																	v280 = lda_u64(v42, v276);
																	v281 = ied732c716874caad(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v276, a0, v280, v96, v50, v166, v94, v215, v194);
																	v283 = bsl_r(v276, ceq_r(v281, R([vdupq_n_u32(0); 1])), v274);
																	v286 = v283;
																	break 'b126;
																} else {
																	v286 = v274;
																	break 'b126;
																}
															}
															v287 = v286;
															v288 = and_r(v264, v287);
															v289 = orr_r(v262, v288);
															v290 = bic_r(v264, v289);
															v291 = bic_r(v290, v216);
															v292 = any(&v291);
															if v292 {
																v294 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v291, a0, a1, v215, splat((1i64 as i32) as u32), a3, a4, v217);
																v295 = bsl_r(v291, v294, v217);
																if a2 {
																	v298 = bsl_r(v291, v294, v218);
																	v299 = orr_r(v216, v291);
																	(v268, v269, v270) = (v299, v295, v298);
																	break 'b110;
																} else {
																	(v268, v269, v270) = (v216, v295, v218);
																	break 'b110;
																}
															} else {
																(v268, v269, v270) = (v216, v217, v218);
																break 'b110;
															}
														} else {
															(v268, v269, v270) = (v216, v217, v218);
															break 'b110;
														}
													} else {
														(v268, v269, v270) = (v216, v217, v218);
														break 'b110;
													}
												}
												v271 = bic_r(v229, v268);
												v272 = any(&v271);
												if v272 {
													v302 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v271, v195);
													v303 = bsl_r(v271, v302, v215);
													(v214, v215, v216, v217, v218) = (v271, v303, v268, v269, v270);
													continue 'l64;
												} else {
													(v221, v222, v223) = (v268, v269, v270);
													break 'b74;
												}
											} else {
												(v221, v222, v223) = (v216, v217, v218);
												break 'b74;
											}
										} else {
											(v221, v222, v223) = (v216, v217, v218);
											break 'b74;
										}
									}
									v224 = bic_r(v150, v221);
									v225 = any(&v224);
									if v225 {
										'b102: {
											v307 = cne_r(v166, splat(4294967295u32 as u32));
											v308 = and_r(v224, v307);
											v309 = bic_r(v224, v307);
											v310 = any(&v308);
											if v310 {
												v313 = ifadf5eb84efa67df(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v308, a0, a1, v166, a2, a3, a4, v222);
												v316 = v313;
												break 'b102;
											} else {
												v316 = splat(v11 as u32);
												break 'b102;
											}
										}
										v318 = bsl_r(v224, bsl_r(v309, v222, v316), v223);
										v319 = orr_r(v221, v224);
										(v104, v105, v106) = (v319, v318, v222);
										break 'b10;
									} else {
										(v104, v105, v106) = (v221, v223, v222);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v321 = lda_u64(v42, v107);
						v322 = add64(a0, splat64(208u64 as u64));
						v323 = i159bdcc782ae4616(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v107, v321, v322, v50);
						v325 = cne_r(v323, splat(4294967295u32 as u32));
						v326 = and_r(v107, v325);
						v327 = any(&v326);
						if v327 {
							v330 = fla((cx.fp as u64).wrapping_add(35328), 48);
							cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v326, 48);
							v332 = fla((cx.fp as u64).wrapping_add(35336), 48);
							v333 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
							v335 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v323));
							v338 = lda_u32(add64(v333, cat_w(v335, R([vdupq_n_u32(0); 1]))), v326);
							cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v326, 48);
							v340 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
							v344 = lda_u32(add64(v340, cat_w(add_r(v335, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v326);
							v346 = cge_r(v338, v344);
							v347 = and_r(v326, v346);
							v348 = bsl_r(v347, splat(0u32 as u32), v105);
							v349 = orr_r(v104, v347);
							v350 = bic_r(v326, v349);
							v351 = any(&v350);
							if v351 {
								v360 = fla((cx.fp as u64).wrapping_add(40960), 48);
								cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v322), &v350, 48);
								v362 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
								v363 = fla((cx.fp as u64).wrapping_add(40984), 48);
								v364 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
								v369 = lda_u32(add64(v362, mul64(cat_w(add_r(v364, v323), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v350);
								v370 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v350, a0, v369);
								(v373, v374, v375, v376, v377, v378) = (v350, v338, v349, splat(v27 as u32), v106, v348);
								'l28: loop {
									'b40: {
										v379 = any(&v373);
										if v379 {
											v389 = clt_r(v374, v344);
											v390 = and_r(v373, v389);
											v391 = any(&v390);
											if v391 {
												'b53: {
													v394 = i4805ff3b6307929d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v390, a0, a1, v370, v374);
													v396 = ceq_r(v394, R([vdupq_n_u32(0); 1]));
													v397 = and_r(v390, v396);
													v398 = bic_r(v390, v397);
													v399 = bic_r(v398, v375);
													v400 = any(&v399);
													if v400 {
														v404 = lda_u64(add64(v370, splat64(600u64 as u64)), v399);
														v410 = lda_u32(add64(v370, add64(v404, cat_w(mul_r(splat(4u32 as u32), v374), R([vdupq_n_u32(0); 1])))), v399);
														v411 = bsl_r(v399, v410, v376);
														v412 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v399, a0, a1, v374, v411, a3, a4, v377);
														v413 = bsl_r(v399, v412, v377);
														if a2 {
															v423 = bsl_r(v399, v412, v378);
															v424 = orr_r(v375, v399);
															(v416, v417, v418, v419) = (v424, v411, v413, v423);
															break 'b53;
														} else {
															(v416, v417, v418, v419) = (v375, v411, v413, v378);
															break 'b53;
														}
													} else {
														(v416, v417, v418, v419) = (v375, v376, v377, v378);
														break 'b53;
													}
												}
												v420 = bic_r(v390, v416);
												v421 = any(&v420);
												if v421 {
													v428 = bsl_r(v420, add_r(v374, splat(1u32 as u32)), v374);
													(v373, v374, v375, v376, v377, v378) = (v420, v428, v416, v417, v418, v419);
													continue 'l28;
												} else {
													(v381, v382, v383) = (v416, v418, v419);
													break 'b40;
												}
											} else {
												(v381, v382, v383) = (v375, v377, v378);
												break 'b40;
											}
										} else {
											(v381, v382, v383) = (v375, v377, v378);
											break 'b40;
										}
									}
									v384 = bic_r(v350, v381);
									v385 = bsl_r(v384, v382, v383);
									v386 = orr_r(v381, v384);
									(v354, v355, v356) = (v386, v385, v382);
									break 'b25;
								}
							} else {
								(v354, v355, v356) = (v349, v348, v106);
								break 'b25;
							}
						} else {
							(v354, v355, v356) = (v104, v105, v106);
							break 'b25;
						}
					}
					v357 = bic_r(v107, v354);
					v358 = any(&v357);
					if v358 {
						v431 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v357, 48);
						v433 = fla((cx.fp as u64).wrapping_add(35360), 48);
						v434 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
						v435 = cle_r(v434, splat(1u32 as u32));
						v436 = v435;
						v437 = bic_r(v357, v436);
						v438 = fla((cx.fp as u64).wrapping_add(35364), 48);
						v439 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
						v443 = ceq_r(orr_r(v435, ceq_r(v439, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v444 = and_r(v357, v443);
						v445 = bsl_r(v444, splat(0u32 as u32), v355);
						v446 = orr_r(v354, v444);
						v447 = bic_r(v357, v446);
						v448 = any(&v447);
						if v448 {
							'b48: {
								v451 = lda_u64(v42, v447);
								v452 = mul_r(splat(8u32 as u32), v50);
								v458 = lda_u32(add64(v451, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v447);
								v459 = lda_u64(v42, v447);
								v465 = lda_u32(add64(v459, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v447);
								v466 = id16fd08e41e6cb1f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0, v458);
								v467 = lda_u64(v44, v447);
								v469 = lda_u32(add64(v467, v63), v447);
								v473 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v469.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v474 = bic_r(v447, v473);
								v476 = bsl_r(v474, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v477 = i0381029e4a5d70d9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0);
								v478 = v476;
								v479 = i323c276acf11c24d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v478, v477);
								v480 = sub_r(R([vdupq_n_u32(0); 1]), v478);
								v481 = i323c276acf11c24d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v480, v477);
								v483 = ceq_r(v465, splat(4294967295u32 as u32));
								v484 = and_r(v447, v483);
								v485 = any(&v484);
								if v485 {
									v488 = ceq_r(v458, splat(4294967295u32 as u32));
									v491 = orr_r(v488, ceq_r(v481, R([vdupq_n_u32(0); 1])));
									v492 = and_r(v484, v491);
									v493 = bsl_r(v492, splat(0u32 as u32), v445);
									v494 = orr_r(v446, v492);
									v495 = bic_r(v484, v494);
									v496 = any(&v495);
									if v496 {
										'b61: {
											v505 = fla((cx.fp as u64).wrapping_add(11776), 352);
											v506 = fla((cx.fp as u64).wrapping_add(23040), 352);
											v507 = (l64(a0)[first(&v495) & 15] as u64);
											v509 = eq64(a0, splat64(v507 as u64));
											v510 = bic_r(v495, v509);
											v511 = any(&v510);
											if v511 {
												i323494ad6e2f9389(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, a0, v458);
												v515 = fla((cx.fp as u64).wrapping_add(52736), 352);
												cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v495, 352);
												break 'b61;
											} else {
												i9148c3092aca6e5b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v507, v458);
												v519 = fla((cx.fp as u64).wrapping_add(52736), 352);
												cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v495, 352);
												break 'b61;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v495, 352);
										v523 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v505);
										(v525, v526, v527, v528, v529) = (v495, v523, v494, v356, v493);
										'l65: loop {
											'b77: {
												v530 = any(&v525);
												if v530 {
													v540 = cne_r(v526, splat(4294967295u32 as u32));
													v541 = and_r(v525, v540);
													v542 = any(&v541);
													if v542 {
														'b94: {
															v545 = ice03342c2e6e3d88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v541, a0, a1, v50, v458, v526);
															v546 = ceq_r(v545, R([vdupq_n_u32(0); 1]));
															v547 = v546;
															v548 = bic_r(v541, v547);
															v549 = any(&v548);
															if v549 {
																v552 = i7a4ba3d8f11c5cb1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, a1, v50, v526, (-1i64 as i32));
																v554 = bsl_r(v548, ceq_r(v552, R([vdupq_n_u32(0); 1])), v546);
																v557 = v554;
																break 'b94;
															} else {
																v557 = v546;
																break 'b94;
															}
														}
														'b113: {
															v558 = v557;
															v559 = and_r(v541, v558);
															v560 = bic_r(v541, v559);
															v561 = bic_r(v560, v527);
															v562 = any(&v561);
															if v562 {
																v564 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v561, a0, a1, v526, v480, a3, a4, v528);
																v565 = bsl_r(v561, v564, v528);
																if a2 {
																	v574 = bsl_r(v561, v564, v529);
																	v575 = orr_r(v527, v561);
																	(v568, v569, v570) = (v575, v565, v574);
																	break 'b113;
																} else {
																	(v568, v569, v570) = (v527, v565, v529);
																	break 'b113;
																}
															} else {
																(v568, v569, v570) = (v527, v528, v529);
																break 'b113;
															}
														}
														v571 = bic_r(v541, v568);
														v572 = any(&v571);
														if v572 {
															v578 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, v505);
															v579 = bsl_r(v571, v578, v526);
															(v525, v526, v527, v528, v529) = (v571, v579, v568, v569, v570);
															continue 'l65;
														} else {
															(v532, v533, v534) = (v568, v569, v570);
															break 'b77;
														}
													} else {
														(v532, v533, v534) = (v527, v528, v529);
														break 'b77;
													}
												} else {
													(v532, v533, v534) = (v527, v528, v529);
													break 'b77;
												}
											}
											v535 = bic_r(v495, v532);
											v536 = bsl_r(v535, v533, v534);
											v537 = orr_r(v532, v535);
											(v499, v500, v501) = (v537, v533, v536);
											break 'b48;
										}
									} else {
										(v499, v500, v501) = (v494, v356, v493);
										break 'b48;
									}
								} else {
									(v499, v500, v501) = (v446, v356, v445);
									break 'b48;
								}
							}
							v502 = bic_r(v447, v499);
							v503 = any(&v502);
							if v503 {
								'b66: {
									v582 = v479;
									v583 = and_r(v502, v582);
									v584 = bic_r(v502, v582);
									v585 = any(&v583);
									if v585 {
										v588 = id16fd08e41e6cb1f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, a0, v465);
										v591 = v588;
										break 'b66;
									} else {
										v591 = splat(v11 as u32);
										break 'b66;
									}
								}
								v592 = bsl_r(v584, v466, v591);
								(v594, v595, v596, v597, v598) = (v502, v466, v499, v500, v501);
								'l71: loop {
									'b88: {
										v599 = any(&v594);
										if v599 {
											v608 = clt_r(v595, v592);
											v609 = and_r(v594, v608);
											v610 = any(&v609);
											if v610 {
												'b105: {
													v613 = i18a603bf0eb5d494(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v609, a0, v465, v595);
													v614 = ceq_r(v613, R([vdupq_n_u32(0); 1]));
													v615 = v614;
													v616 = bic_r(v609, v615);
													v617 = any(&v616);
													if v617 {
														v620 = ice03342c2e6e3d88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v616, a0, a1, v50, v465, v595);
														v622 = bsl_r(v616, ceq_r(v620, R([vdupq_n_u32(0); 1])), v614);
														v625 = v622;
														break 'b105;
													} else {
														v625 = v614;
														break 'b105;
													}
												}
												'b123: {
													v626 = v625;
													v627 = bic_r(v609, v626);
													v628 = any(&v627);
													if v628 {
														v630 = i7a4ba3d8f11c5cb1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v627, a0, a1, v50, v595, (1i64 as i32));
														v632 = bsl_r(v627, ceq_r(v630, R([vdupq_n_u32(0); 1])), v625);
														v635 = v632;
														break 'b123;
													} else {
														v635 = v625;
														break 'b123;
													}
												}
												'b136: {
													v636 = v635;
													v637 = and_r(v609, v636);
													v638 = bic_r(v609, v637);
													v639 = bic_r(v638, v596);
													v640 = any(&v639);
													if v640 {
														v642 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v639, a0, a1, v595, v478, a3, a4, v597);
														v643 = bsl_r(v639, v642, v597);
														if a2 {
															v652 = bsl_r(v639, v642, v598);
															v653 = orr_r(v596, v639);
															(v646, v647, v648) = (v653, v643, v652);
															break 'b136;
														} else {
															(v646, v647, v648) = (v596, v643, v598);
															break 'b136;
														}
													} else {
														(v646, v647, v648) = (v596, v597, v598);
														break 'b136;
													}
												}
												v649 = bic_r(v609, v646);
												v650 = any(&v649);
												if v650 {
													v657 = bsl_r(v649, add_r(v595, splat(1u32 as u32)), v595);
													(v594, v595, v596, v597, v598) = (v649, v657, v646, v647, v648);
													continue 'l71;
												} else {
													(v601, v602, v603) = (v646, v647, v648);
													break 'b88;
												}
											} else {
												(v601, v602, v603) = (v596, v597, v598);
												break 'b88;
											}
										} else {
											(v601, v602, v603) = (v596, v597, v598);
											break 'b88;
										}
									}
									v604 = bic_r(v502, v601);
									v605 = any(&v604);
									if v605 {
										v660 = ceq_r(v458, splat(4294967295u32 as u32));
										v663 = orr_r(v660, ceq_r(v481, R([vdupq_n_u32(0); 1])));
										v664 = and_r(v604, v663);
										v665 = bsl_r(v664, v602, v603);
										v666 = orr_r(v601, v664);
										v667 = bic_r(v604, v666);
										v668 = any(&v667);
										if v668 {
											(v673, v674) = (v667, v465);
											'l116: loop {
												'b131: {
													v675 = any(&v673);
													if v675 {
														v682 = cne_r(v674, splat(4294967295u32 as u32));
														v685 = and_r(v682, cne_r(v674, v458));
														v686 = and_r(v673, v685);
														v687 = any(&v686);
														if v687 {
															'b145: {
																v690 = fla((cx.fp as u64).wrapping_add(12032), 80);
																v691 = (l64(a0)[first(&v686) & 15] as u64);
																v693 = eq64(a0, splat64(v691 as u64));
																v694 = bic_r(v686, v693);
																v695 = any(&v694);
																if v695 {
																	i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, a0, v674);
																	v699 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v686, 80);
																	break 'b145;
																} else {
																	idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, v691, v674);
																	v703 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v686, 80);
																	break 'b145;
																}
															}
															v707 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v708 = bsl_r(v686, v707, v674);
															v709 = bic_r(v686, v666);
															(v673, v674) = (v709, v708);
															continue 'l116;
														} else {
															break 'b131;
														}
													} else {
														break 'b131;
													}
												}
												'b147: {
													v678 = ceq_r(v674, v458);
													v679 = and_r(v667, v678);
													v680 = any(&v679);
													if v680 {
														v711 = bsl_r(v679, v465, v674);
														(v720, v721, v722, v723, v724) = (v679, v711, v666, v602, v665);
														'l146: loop {
															'b154: {
																v725 = any(&v720);
																if v725 {
																	v732 = cne_r(v721, v458);
																	v733 = and_r(v720, v732);
																	v734 = any(&v733);
																	if v734 {
																		'b160: {
																			v737 = fla((cx.fp as u64).wrapping_add(12032), 80);
																			v738 = fla((cx.fp as u64).wrapping_add(14592), 80);
																			v739 = (l64(a0)[first(&v733) & 15] as u64);
																			v741 = eq64(a0, splat64(v739 as u64));
																			v742 = bic_r(v733, v741);
																			v743 = any(&v742);
																			if v743 {
																				i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, a0, v721);
																				v747 = fla((cx.fp as u64).wrapping_add(44032), 80);
																				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v733, 80);
																				break 'b160;
																			} else {
																				idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v739, v721);
																				v751 = fla((cx.fp as u64).wrapping_add(44032), 80);
																				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v733, 80);
																				break 'b160;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v733, 80);
																		v755 = i59e1472cc10d892e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v737);
																		(v757, v758, v759, v760, v761) = (v733, splat(0u32 as u32), v722, v723, v724);
																		'l164: loop {
																			'b172: {
																				v762 = any(&v757);
																				if v762 {
																					v773 = clt_r(v758, v755);
																					v774 = and_r(v757, v773);
																					v775 = any(&v774);
																					if v775 {
																						'b178: {
																							v778 = i00f058c66f1bbd18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v774, a0, v737, v758);
																							v779 = ceq_r(v778, splat(4294967295u32 as u32));
																							v781 = orr_r(v779, cge_r(v778, v466));
																							v782 = v781;
																							v783 = bic_r(v774, v782);
																							v784 = any(&v783);
																							if v784 {
																								v787 = fla((cx.fp as u64).wrapping_add(12084), 80);
																								v788 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																								v789 = i18a603bf0eb5d494(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v783, a0, v788, v778);
																								v791 = bsl_r(v783, ceq_r(v789, R([vdupq_n_u32(0); 1])), v781);
																								v794 = v791;
																								break 'b178;
																							} else {
																								v794 = v781;
																								break 'b178;
																							}
																						}
																						'b184: {
																							v795 = v794;
																							v796 = bic_r(v774, v795);
																							v797 = any(&v796);
																							if v797 {
																								v799 = ice03342c2e6e3d88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v796, a0, a1, v50, v458, v778);
																								v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 1])), v794);
																								v804 = v801;
																								break 'b184;
																							} else {
																								v804 = v794;
																								break 'b184;
																							}
																						}
																						'b192: {
																							v805 = v804;
																							v806 = bic_r(v774, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = i7a4ba3d8f11c5cb1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v806, a0, a1, v50, v778, (-1i64 as i32));
																								v811 = bsl_r(v806, ceq_r(v809, R([vdupq_n_u32(0); 1])), v804);
																								v814 = v811;
																								break 'b192;
																							} else {
																								v814 = v804;
																								break 'b192;
																							}
																						}
																						'b199: {
																							v815 = v814;
																							v816 = and_r(v774, v815);
																							v817 = bic_r(v774, v816);
																							v818 = bic_r(v817, v759);
																							v819 = any(&v818);
																							if v819 {
																								v821 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v818, a0, a1, v778, v480, a3, a4, v760);
																								v822 = bsl_r(v818, v821, v760);
																								if a2 {
																									v831 = bsl_r(v818, v821, v761);
																									v832 = orr_r(v759, v818);
																									(v825, v826, v827) = (v832, v822, v831);
																									break 'b199;
																								} else {
																									(v825, v826, v827) = (v759, v822, v761);
																									break 'b199;
																								}
																							} else {
																								(v825, v826, v827) = (v759, v760, v761);
																								break 'b199;
																							}
																						}
																						v828 = bic_r(v774, v825);
																						v829 = any(&v828);
																						if v829 {
																							v836 = bsl_r(v828, add_r(v758, splat(1u32 as u32)), v758);
																							(v757, v758, v759, v760, v761) = (v828, v836, v825, v826, v827);
																							continue 'l164;
																						} else {
																							(v764, v765, v766) = (v825, v826, v827);
																							break 'b172;
																						}
																					} else {
																						(v764, v765, v766) = (v759, v760, v761);
																						break 'b172;
																					}
																				} else {
																					(v764, v765, v766) = (v759, v760, v761);
																					break 'b172;
																				}
																			}
																			v767 = bic_r(v733, v764);
																			v768 = fla((cx.fp as u64).wrapping_add(12084), 80);
																			v769 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																			v770 = bsl_r(v767, v769, v721);
																			(v720, v721, v722, v723, v724) = (v767, v770, v764, v765, v766);
																			continue 'l146;
																		}
																	} else {
																		break 'b154;
																	}
																} else {
																	break 'b154;
																}
															}
															v727 = bic_r(v679, v722);
															v728 = bsl_r(v727, v723, v724);
															v729 = orr_r(v722, v727);
															(v714, v715, v716) = (v729, v723, v728);
															break 'b147;
														}
													} else {
														(v714, v715, v716) = (v666, v602, v665);
														break 'b147;
													}
												}
												v717 = bic_r(v667, v714);
												v718 = any(&v717);
												if v718 {
													(v841, v842, v843, v844, v845) = (v717, splat(0u32 as u32), v714, v715, v716);
													'l155: loop {
														'b163: {
															v846 = any(&v841);
															if v846 {
																v855 = clt_r(v842, v466);
																v856 = and_r(v841, v855);
																v857 = any(&v856);
																if v857 {
																	'b169: {
																		v860 = i18a603bf0eb5d494(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v856, a0, v458, v842);
																		v861 = ceq_r(v860, R([vdupq_n_u32(0); 1]));
																		v862 = v861;
																		v863 = bic_r(v856, v862);
																		v864 = any(&v863);
																		if v864 {
																			v867 = i18a603bf0eb5d494(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v863, a0, v465, v842);
																			v868 = bsl_r(v863, v867, v861);
																			v871 = v868;
																			break 'b169;
																		} else {
																			v871 = v861;
																			break 'b169;
																		}
																	}
																	'b177: {
																		v872 = v871;
																		v873 = bic_r(v856, v872);
																		v874 = any(&v873);
																		if v874 {
																			v876 = ice03342c2e6e3d88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v873, a0, a1, v50, v458, v842);
																			v878 = bsl_r(v873, ceq_r(v876, R([vdupq_n_u32(0); 1])), v871);
																			v881 = v878;
																			break 'b177;
																		} else {
																			v881 = v871;
																			break 'b177;
																		}
																	}
																	'b183: {
																		v882 = v881;
																		v883 = bic_r(v856, v882);
																		v884 = any(&v883);
																		if v884 {
																			v886 = i7a4ba3d8f11c5cb1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v883, a0, a1, v50, v842, (-1i64 as i32));
																			v888 = bsl_r(v883, ceq_r(v886, R([vdupq_n_u32(0); 1])), v881);
																			v891 = v888;
																			break 'b183;
																		} else {
																			v891 = v881;
																			break 'b183;
																		}
																	}
																	'b191: {
																		v892 = v891;
																		v893 = and_r(v856, v892);
																		v894 = bic_r(v856, v893);
																		v895 = bic_r(v894, v843);
																		v896 = any(&v895);
																		if v896 {
																			v898 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v895, a0, a1, v842, v480, a3, a4, v844);
																			v899 = bsl_r(v895, v898, v844);
																			if a2 {
																				v908 = bsl_r(v895, v898, v845);
																				v909 = orr_r(v843, v895);
																				(v902, v903, v904) = (v909, v899, v908);
																				break 'b191;
																			} else {
																				(v902, v903, v904) = (v843, v899, v845);
																				break 'b191;
																			}
																		} else {
																			(v902, v903, v904) = (v843, v844, v845);
																			break 'b191;
																		}
																	}
																	v905 = bic_r(v856, v902);
																	v906 = any(&v905);
																	if v906 {
																		v913 = bsl_r(v905, add_r(v842, splat(1u32 as u32)), v842);
																		(v841, v842, v843, v844, v845) = (v905, v913, v902, v903, v904);
																		continue 'l155;
																	} else {
																		(v848, v849, v850) = (v902, v903, v904);
																		break 'b163;
																	}
																} else {
																	(v848, v849, v850) = (v843, v844, v845);
																	break 'b163;
																}
															} else {
																(v848, v849, v850) = (v843, v844, v845);
																break 'b163;
															}
														}
														v851 = bic_r(v717, v848);
														v852 = bsl_r(v851, v849, v850);
														v59 = v852;
														break 'b5;
													}
												} else {
													v59 = v716;
													break 'b5;
												}
											}
										} else {
											v59 = v665;
											break 'b5;
										}
									} else {
										v59 = v603;
										break 'b5;
									}
								}
							} else {
								v59 = v501;
								break 'b5;
							}
						} else {
							v59 = v445;
							break 'b5;
						}
					} else {
						v59 = v355;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = i8002cbfd0c74df40(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eb468b8e71a2500(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v118: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v147: R<1>;
	let mut v199: bool;
	let mut v164: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v201: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v249: R<1>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			if ((a11 != 0u64)) {
				if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v43, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v49, v50) = (v43, 1u32);
				break 'b5;
			} else {
				(v49, v50) = (v43, 1u32);
				break 'b5;
			}
		} else {
			(v49, v50) = (v19, v20);
			break 'b5;
		}
	}
	'b10: {
		v51 = bic_r(v5, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v57 = a7.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v58 as u32), a8), splat(0u32 as u32))));
				v65 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v51, v62), 1);
				v66 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v51, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v51, v68);
				v70 = any(&v69);
				if v70 {
					v75 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), [(a0 as u64); 16], &v69, 176);
					v77 = fla((cx.fp as u64).wrapping_add(40112), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v79 = fla((cx.fp as u64).wrapping_add(40120), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v81 = fla((cx.fp as u64).wrapping_add(40128), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v83 = fla((cx.fp as u64).wrapping_add(40136), 256);
					{ let i = words1(iota(0)); stj_u32(v69, a8, |j| (((cx.fp as u64).wrapping_add(40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 16], &v69, 48);
					v87 = fla((cx.fp as u64).wrapping_add(48128), 256);
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(39936), &v69, 256);
					v89 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v69, 256);
					v91 = iefce095010e51dda(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v69, v89, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v92 = bsl_r(v69, v91, splat(v50 as u32));
					v93 = orr_r(v49, v69);
					(v96, v97) = (v93, v92);
					break 'b11;
				} else {
					(v96, v97) = (v49, splat(v50 as u32));
					break 'b11;
				}
			}
			v98 = bic_r(v51, v96);
			v99 = any(&v98);
			if v99 {
				'b16: {
					v101 = (((v57 as u64)) as *const u32).read_unaligned();
					v105 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v101 as u32), a8), splat(1u32 as u32))));
					v108 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v98, v105), 1);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v110 = fla((cx.fp as u64).wrapping_add(23808), 168);
					ibb85d01645621b28(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a0, a2, v108, a3);
					v112 = fla((cx.fp as u64).wrapping_add(43520), 168);
					cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v98, 168);
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v98, 168);
					v118 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v108), splat(0u32 as u32))));
					v121 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v98, v118), 1);
					v122 = v121;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v99 {
								'b30: {
									if ((a10 == 3u32)) {
										v182 = idea995dd6ede59e5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
										v183 = lo::<1, 2>(v182);
										v185 = lo::<1, 2>(shr64(v182, (32u64 as u32) % 64));
										v186 = if3530f56a1be08ef(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v185, v183);
										(v195, v196, v197, v198) = (v98, v186, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v199 = any(&v195);
												if v199 {
													v204 = cne_r(v196, splat(4294967295u32 as u32));
													v205 = and_r(v195, v204);
													v206 = any(&v205);
													if v206 {
														v209 = if95cc902a8c9ed00(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v205, a1, v109, v122, a7, a8, a9, v196);
														v210 = v209;
														v211 = and_r(v205, v210);
														v212 = bsl_r(v211, splat(if true { u32::MAX } else { 0 }), v197);
														v213 = orr_r(v198, v211);
														v214 = bic_r(v205, v213);
														v215 = bic_r(v214, v96);
														v216 = any(&v215);
														if v216 {
															v219 = ia4a88285ae1d0d68(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v215, v109, v185, v183, v196);
															v220 = bsl_r(v215, v219, v196);
															(v195, v196, v197, v198) = (v215, v220, v212, v213);
															continue 'l29;
														} else {
															v201 = v212;
															break 'b42;
														}
													} else {
														v201 = v197;
														break 'b42;
													}
												} else {
													v201 = v197;
													break 'b42;
												}
											}
											if v99 {
												v223 = and_r(v201, splat(1));
												v224 = add_r(a9, splat(12u32 as u32));
												v227 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v224), 1);
												v233 = cne_r(v223, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v227.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v234 = bic_r(v98, v233);
												v235 = bsl_r(v234, splat(0u32 as u32), splat(1u32 as u32));
												v193 = v235;
												break 'b30;
											} else {
												v193 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v188 = i10274aa2fc9c8451(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
										v189 = v188;
										v190 = bic_r(v98, v189);
										v191 = bsl_r(v190, splat(0u32 as u32), splat(1u32 as u32));
										v193 = v191;
										break 'b30;
									}
								}
								if v99 {
									'b52: {
										v238 = ceq_r(v193, splat(1u32 as u32));
										v241 = and_r(v238, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v242 = and_r(v98, v241);
										v243 = any(&v242);
										if v243 {
											if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v242, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v249 = bsl_r(v98, v193, v97);
									v73 = v249;
									break 'b10;
								} else {
									v73 = v97;
									break 'b10;
								}
							} else {
								v73 = v97;
								break 'b10;
							}
						}
					}
				}
				v126 = add_r(a9, splat(24u32 as u32));
				v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v126), 1);
				v130 = idea995dd6ede59e5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
				v131 = lo::<1, 2>(v130);
				v133 = lo::<1, 2>(shr64(v130, (32u64 as u32) % 64));
				v134 = if3530f56a1be08ef(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v133, v131);
				(v141, v142, v143) = (v98, v134, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v144 = any(&v141);
						if v144 {
							v150 = cne_r(v142, splat(4294967295u32 as u32));
							v151 = and_r(v141, v150);
							v152 = any(&v151);
							if v152 {
								'b39: {
									v155 = if95cc902a8c9ed00(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v151, a1, v109, v122, a7, a8, a9, v142);
									v156 = v155;
									v157 = and_r(v151, v156);
									v158 = any(&v157);
									if v158 {
										'b45: {
											if ((a11 != 0u64)) {
												ie7ae27ee368f393c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a7, a8, a11, add_r(a12, v143), (1i64 as i32), v129, v142);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v173 = bsl_r(v157, add_r(v143, splat(1u32 as u32)), v143);
										v164 = v173;
										break 'b39;
									} else {
										v164 = v143;
										break 'b39;
									}
								}
								v165 = bic_r(v151, v96);
								v166 = any(&v165);
								if v166 {
									v175 = ia4a88285ae1d0d68(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, v109, v133, v131, v142);
									v176 = bsl_r(v165, v175, v142);
									(v141, v142, v143) = (v165, v176, v164);
									continue 'l19;
								} else {
									v146 = v164;
									break 'b28;
								}
							} else {
								v146 = v143;
								break 'b28;
							}
						} else {
							v146 = v143;
							break 'b28;
						}
					}
					v147 = bsl_r(v98, v146, v97);
					v73 = v147;
					break 'b10;
				}
			} else {
				v73 = v97;
				break 'b10;
			}
		} else {
			v73 = splat(v50 as u32);
			break 'b10;
		}
	}
	return v73;
}

/// `wv_cout`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ee9949d1c85ce47(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v9 = ia2a3600b5cd87b57(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3, a4);
	v13 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v9), splat(4u32 as u32))));
	v16 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v13), 1);
	return and_r(v16, splat(7));
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f1776bc731537df(cx: Cx) {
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
	ibecc68ba560b0531(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f727261552290eb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ifdca3be6c4edccc0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id1aaa93b56d79941(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `house_probe_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f8bba82536603bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words1(v114)[first(&v53) & 15] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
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
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fa5a615e0408193(cx: Cx) {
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
	idc1bbfc4e16fd0fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `live_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fb3702e5efa2313(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v14: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla((cx.fp as u64).wrapping_add(7424), 80);
						v24 = fla((cx.fp as u64).wrapping_add(9984), 80);
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, a0, v9);
						v26 = fla((cx.fp as u64).wrapping_add(22016), 80);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v19, 80);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v19, 80);
						v29 = i59d36f04fae55d93(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, splat64(a0 as u64), v23, a2);
						v30 = cne_r(v29, splat(4294967295u32 as u32));
						v31 = v30;
						v32 = and_r(v19, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i0048afd47fb3751c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v29);
							v37 = bsl_r(v32, v36, v30);
							v40 = v37;
							break 'b9;
						} else {
							v40 = v30;
							break 'b9;
						}
					}
					v41 = v40;
					v42 = and_r(v19, v41);
					v43 = bsl_r(v42, v29, v10);
					v44 = orr_r(v11, v42);
					v45 = bic_r(v19, v44);
					v46 = fla((cx.fp as u64).wrapping_add(7476), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11) = (v45, v48, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fb4fb7b32640dc8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: i64;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, splat64(((v15 as u64)) as u64));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `wv_held_before`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia038868ea84a9875(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = iad2e0df5bdad27f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia04b5f1fd2bb1c81(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	v1 = k;
	v6 = (cx.fp as u64).wrapping_add(7424);
	v7 = (cx.fp as u64).wrapping_add(14080);
	i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v9 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 208);
	core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 208);
	v12 = (cx.fp as u64).wrapping_add(20736);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = (cx.fp as u64).wrapping_add(7628);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = (cx.fp as u64).wrapping_add(22784);
	i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
	core::ptr::copy((v18 as u64) as *const u8, (v12 as u64) as *mut u8, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = (cx.fp as u64).wrapping_add(20748);
	v26 = (((v25 as u64)) as *const u32).read_unaligned();
	return v26;
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0609c8b980c493c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = i09a90d647c5fc356(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = i19c2fcba88d821d3(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `clif_bloom_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia081d1de09991e14(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v53: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = ib07f444418e51258(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia08e8d4b64d6d2d5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `scan_gather`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0b6205a1cac3d0d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: u64;
	let mut v28: u32;
	let mut v35: u32;
	let mut v37: bool;
	let mut v58: bool;
	let mut v61: bool;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v54: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v113: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v139: u32;
	let mut v141: bool;
	let mut v143: bool;
	let mut v146: bool;
	let mut v149: bool;
	'b3: {
		v2 = k;
		v13 = 0u32;
		v18 = ceq_r(a6, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v27 = a8.wrapping_add(0u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		if v20 {
			(((v27 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v19)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v37 = (0u32 < a7);
		if v37 {
			v58 = (v28 < v35);
			v61 = v58;
			break 'b9;
		} else {
			v61 = v37;
			break 'b9;
		}
	}
	'b13: {
		if v61 {
			(v39, v40, v41, v42, v43) = (v28, splat(v13 as u32), 0u32, splat(v13 as u32), splat(v13 as u32));
			'l12: loop {
				'b16: {
					v44 = add_r(splat(v39 as u32), a6);
					v45 = clt_r(v44, a3);
					v46 = v45;
					v47 = and_r(v2, v46);
					v48 = any(&v47);
					if v48 {
						v65 = i59d6015a75006bd9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v47, a0, a1, a2, v44);
						v66 = bsl_r(v47, v65, v45);
						v69 = v66;
						break 'b16;
					} else {
						v69 = v45;
						break 'b16;
					}
				}
				'b19: {
					v70 = fla((cx.fp as u64).wrapping_add(3584), 8);
					v71 = v69;
					v72 = and_r(v2, v71);
					v73 = bic_r(v2, v71);
					v75 = bsl_r(v73, splat(0u32 as u32), bsl_r(v72, splat(1u32 as u32), v40));
					v76 = fla((cx.fp as u64).wrapping_add(3840), 8);
					iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v75, a6, a7, a8);
					v78 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(3840), &v2, 8);
					v81 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v85 = and_r(v69, clt_r(add_r(splat(v41 as u32), v81), splat(a7 as u32)));
					v86 = and_r(v2, v85);
					v87 = any(&v86);
					if v87 {
						v89 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v90 = add_r(splat(v41 as u32), v89);
						{ let i = words1(v90); stj_u32(v86, v44, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v97 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v101 = and_r(v69, cge_r(add_r(splat(v41 as u32), v97), splat(a7 as u32)));
					v102 = and_r(v2, v101);
					v103 = bic_r(v2, v101);
					v105 = bsl_r(v103, splat(4294967295u32 as u32), bsl_r(v102, v44, v42));
					v106 = i62caff7bb7d0bb39(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v105, a6, a7, a8);
					if ((v106 != 4294967295u32)) {
						v113 = v106;
						break 'b22;
					} else {
						v110 = v39.wrapping_add(a7);
						if ((v110 < v35)) {
							v113 = v110;
							break 'b22;
						} else {
							v113 = v35;
							break 'b22;
						}
					}
				}
				'b27: {
					if v20 {
						(((v27 as u64)) as *mut u32).write_unaligned(v113);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v121 = (((v27 as u64)) as *const u32).read_unaligned();
					v123 = fla((cx.fp as u64).wrapping_add(3588), 8);
					v124 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v127 = clt_r(add_r(splat(v41 as u32), v124), splat(a7 as u32));
					v128 = and_r(v2, v127);
					v129 = bic_r(v2, v127);
					v130 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v133 = bsl_r(v129, splat(a7 as u32), bsl_r(v128, add_r(splat(v41 as u32), v130), v43));
					if v20 {
						(((v27 as u64)) as *mut u32).write_unaligned((words1(v133)[last(&v19)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v139 = (((v27 as u64)) as *const u32).read_unaligned();
				v141 = any(&v2);
				if v141 {
					'b35: {
						v143 = (v139 < a7);
						if v143 {
							v146 = (v121 < v35);
							v149 = v146;
							break 'b35;
						} else {
							v149 = v143;
							break 'b35;
						}
					}
					if v149 {
						(v39, v40, v41, v42, v43) = (v121, v75, v139, v105, v133);
						continue 'l12;
					} else {
						(v50, v51) = (v121, v139);
						break 'b13;
					}
				} else {
					(v50, v51) = (v121, v139);
					break 'b13;
				}
			}
		} else {
			(v50, v51) = (v28, 0u32);
			break 'b13;
		}
	}
	v54 = ((v50 as u64)).wrapping_shl(32u64 as u32);
	return ((v54 | ((v51 as u64))));
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0f8a0730f11dd6c(cx: Cx) {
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
	i56e864f2d63f013f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0f933558d58a732(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (((v14 as u64)) as *const u64).read_unaligned();
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v30 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v30 < v28)) {
			v35 = v28;
			break 'b3;
		} else {
			v35 = 0u32;
			break 'b3;
		}
	}
	return v35;
}

/// `row_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia127f7bfba015299(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v62: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v3) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v27 = lda_u32(add64(v25, splat64(0u64 as u64)), v3);
			(v33, v34, v35, v36) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(v34, v27);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a1, a2, v34);
							v51 = ife02fd0861898cbd(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, a3, v34);
							v53 = ne64(v50, v51);
							v54 = and_r(v46, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v35);
							v56 = orr_r(v36, v54);
							v57 = bic_r(v46, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v39, v40) = (v56, v55);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v3, v39);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i1e85b760cb377022(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, a2, a3);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia13b1022ec0b00ac(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v18 = i60bb183acc81a06d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia185cd40426529e3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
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
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i268e7f65c3cb2213(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = ia3849b55a155d017(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = iafcc74ea0fe6a017(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia18eb487efc110d8(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v60: R<1>;
	v5 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v11 = 0u64;
	v16 = (((40u32 & ((!7u32)))) as i64);
	v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
	v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v5, splat(0u32 as u32), splat64(v11 as u64), v9);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v45 = mul_r(v29, splat(200u32 as u32));
					v47 = add64(splat64(v24 as u64), cat_w(v45, R([vdupq_n_u32(0); 1])));
					v49 = ld_u32((0u64.wrapping_add((v24 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v41, v45), 1);
					v51 = ceq_r(v49, a1);
					v52 = and_r(v41, v51);
					v53 = bsl_w(v52, v47, v30);
					v54 = orr_r(v31, v52);
					v55 = bic_r(v41, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31) = (v55, v60, v53, v54);
						continue 'l1;
					} else {
						(v34, v35) = (v54, v53);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v5, v34);
		return bsl_w(v36, splat64(0u64 as u64), v35);
	}
}

/// `wv_wave`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1ff9040af5c485e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v16: R<1>;
	v1 = k;
	v7 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
	v12 = lda_u32(add64(a0, cat_w(add_r(v7, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
	v16 = lda_u32(add64(a0, cat_w(add_r(v12, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	return v16;
}

