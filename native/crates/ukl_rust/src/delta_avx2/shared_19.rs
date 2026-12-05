//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e86321eef5f59a5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(32u64 as u64));
			v18 = lda_u32(v17, v1);
			v20 = ceq_r(v18, splat(0u32 as u32));
			v21 = and_r(v1, v20);
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v17, v22);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v22, v31);
				v33 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v34 = v33;
				v35 = bic_r(v32, v34);
				v36 = add64(a0, splat64(36u64 as u64));
				v37 = lda_u32(v36, v35);
				v39 = orr_r(v33, cne_r(v37, splat(1u32 as u32)));
				v42 = bsl_r(v32, orr_r(v39, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), splat(if true { u32::MAX } else { 0 }));
				v43 = orr_r(v21, v32);
				v44 = bic_r(v22, v43);
				v45 = a2;
				v46 = and_r(v44, v45);
				v47 = lda_u32(v36, v46);
				v49 = and_r(a2, ceq_r(v47, splat(2u32 as u32)));
				v52 = bsl_r(v44, and_r(v49, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), v42);
				v27 = v52;
				break 'b5;
			} else {
				v27 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ea6514d3f43aca0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v14 = id37f7c7794429ad0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				ib4db91492f1caf4d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = iaddfa118efd5ac22(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i9f9b6532c8ab2133(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eb6d5c3fc8c54c4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `ch_lower`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ebd1b89e3250191(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
	let mut v23: R<1>;
	let mut v31: u32;
	let mut v33: i64;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: u64;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: i64;
	let mut v146: R<1>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v190: R<2>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v311: bool;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v489: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v343: R<2>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v393: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v432: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v1280: R<1>;
	let mut v1281: bool;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<1>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: u64;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1336: R<1>;
	let mut v1337: R<1>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v559: R<2>;
	let mut v563: R<2>;
	let mut v1338: R<1>;
	let mut v1339: bool;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v1389: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: bool;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
	let mut v623: bool;
	let mut v1403: R<1>;
	let mut v1405: R<1>;
	let mut v1406: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v1410: bool;
	let mut v1394: R<1>;
	let mut v1395: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<1>;
	let mut v1416: R<1>;
	let mut v1418: R<1>;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1422: R<1>;
	let mut v1423: bool;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1513: R<1>;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v1432: R<2>;
	let mut v1433: R<1>;
	let mut v1435: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1446: R<1>;
	let mut v1447: R<1>;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1453: R<1>;
	let mut v1429: R<1>;
	let mut v1430: bool;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v1455: R<1>;
	let mut v1456: R<1>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1461: R<1>;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1465: R<1>;
	let mut v1466: bool;
	let mut v1503: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v735: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v1470: R<1>;
	let mut v1486: R<2>;
	let mut v1487: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v678: R<1>;
	let mut v681: R<1>;
	let mut v691: R<1>;
	let mut v736: bool;
	let mut v1277: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v752: bool;
	let mut v773: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v754: R<1>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v785: R<2>;
	let mut v786: R<1>;
	let mut v788: R<2>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v795: R<1>;
	let mut v797: R<2>;
	let mut v799: R<1>;
	let mut v802: R<1>;
	let mut v803: R<2>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: bool;
	let mut v868: R<1>;
	let mut v904: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v894: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v811: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v901: R<1>;
	let mut v895: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v943: R<2>;
	let mut v956: R<2>;
	let mut v958: R<1>;
	let mut v966: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v902: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: bool;
	let mut v1130: bool;
	let mut v1014: R<2>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: bool;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: bool;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<1>;
	let mut v1040: R<1>;
	let mut v1043: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1155: R<2>;
	let mut v1156: R<1>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1162: R<1>;
	let mut v1166: R<2>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: bool;
	let mut v1143: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: bool;
	let mut v1111: R<1>;
	let mut v1114: R<1>;
	let mut v1174: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1187: R<2>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1190: bool;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: bool;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1124: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1240: bool;
	let mut v1196: R<1>;
	let mut v1198: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1205: R<1>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1231: R<1>;
	let mut v1232: bool;
	let mut v1062: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: bool;
	let mut v1244: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1250: bool;
	let mut v1273: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1096: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1253: R<1>;
	let mut v1256: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1257: bool;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1264: R<1>;
	let mut v1266: R<1>;
	let mut v1269: R<1>;
	'b5: {
		v23 = k;
		v31 = 0u32;
		v33 = 0i64;
		v50 = (l64(a0)[first(&v23) & 7] as u64);
		v52 = eq64(a0, splat64(v50 as u64));
		v53 = bic_r(v23, v52);
		v54 = (l64(a1)[first(&v23) & 7] as u64);
		v56 = eq64(a1, splat64(v54 as u64));
		v57 = bic_r(v23, v56);
		v58 = orr_r(v53, v57);
		v59 = any(&v58);
		if v59 {
			v61 = i0eea7ad6f17efa5f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
			v63 = ceq_r(v61, splat(4294967295u32 as u32));
			v64 = and_r(v23, v63);
			v65 = bic_r(v23, v64);
			v66 = any(&v65);
			if v66 {
				'b8: {
					v72 = add64(a0, splat64(176u64 as u64));
					v73 = lda_u32(v72, v65);
					v74 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, a0, v73, a2);
					v75 = fla((cx.fp as u64).wrapping_add(25856), 80);
					v76 = (l64(a0)[first(&v65) & 7] as u64);
					v78 = eq64(a0, splat64(v76 as u64));
					v79 = bic_r(v65, v78);
					v80 = any(&v79);
					if v80 {
						i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, a0, v74);
						v84 = fla((cx.fp as u64).wrapping_add(37888), 80);
						cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v65, 80);
						break 'b8;
					} else {
						i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, v76, v74);
						v88 = fla((cx.fp as u64).wrapping_add(37888), 80);
						cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v65, 80);
						break 'b8;
					}
				}
				'b11: {
					v91 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, v75, a2, splat(0u32 as u32));
					v92 = lda_u32(v72, v65);
					v93 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, a0, v92, a2);
					if v80 {
						i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, a0, v93);
						v96 = fla((cx.fp as u64).wrapping_add(37888), 80);
						cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v65, 80);
						break 'b11;
					} else {
						i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, v76, v93);
						v100 = fla((cx.fp as u64).wrapping_add(37888), 80);
						cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v65, 80);
						break 'b11;
					}
				}
				'b14: {
					v103 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, v75, a2, splat(1u32 as u32));
					v104 = lda_u32(v72, v65);
					v105 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, a0, v104, a2);
					if v80 {
						i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, a0, v105);
						v108 = fla((cx.fp as u64).wrapping_add(37888), 80);
						cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v65, 80);
						break 'b14;
					} else {
						i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, v76, v105);
						v112 = fla((cx.fp as u64).wrapping_add(37888), 80);
						cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v65, 80);
						break 'b14;
					}
				}
				v115 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v65, v75, a2, splat(2u32 as u32));
				v116 = ib91c1b579162061d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, a1, v91, v103);
				v118 = lda_u32(add64(a1, splat64(412u64 as u64)), v65);
				v119 = cat_w(v118, R([vdupq_n_u32(0); 1]));
				v121 = lda_u32(add64(a1, splat64(408u64 as u64)), v65);
				v122 = cat_w(v121, R([vdupq_n_u32(0); 1]));
				v123 = i800d7e2afbda7fb3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v91, v103, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				(v125, v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v65, v123, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v33 as u64), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v135 = any(&v125);
						if v135 {
							v212 = cne_r(v126, splat(4294967295u32 as u32));
							v213 = and_r(v125, v212);
							v214 = any(&v213);
							if v214 {
								'b25: {
									v217 = i38d3d8e237d2869e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v213, a0, v126);
									v218 = bsl_w(v213, v217, v127);
									v219 = i2c42377bc62f085e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v213, a0, v126);
									v220 = bsl_w(v213, v219, v128);
									v221 = bsl_r(v213, splat(if false { u32::MAX } else { 0 }), v129);
									v223 = lda_u32(add64(a0, splat64(180u64 as u64)), v213);
									v224 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v213, a0, v223, v126);
									v225 = (l64(a0)[first(&v213) & 7] as u64);
									v227 = eq64(a0, splat64(v225 as u64));
									v228 = bic_r(v213, v227);
									v229 = any(&v228);
									if v229 {
										i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v213, a0, v224);
										v233 = fla((cx.fp as u64).wrapping_add(37888), 80);
										cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v213, 80);
										break 'b25;
									} else {
										i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v213, v225, v224);
										v237 = fla((cx.fp as u64).wrapping_add(37888), 80);
										cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v213, 80);
										break 'b25;
									}
								}
								'b34: {
									v240 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v213, v75, v126, splat(4u32 as u32));
									v241 = bsl_w(v213, v240, v130);
									v243 = ne64(v241, v119);
									v244 = and_r(v213, v243);
									v246 = bsl_r(v244, add_r(v131, splat(1u32 as u32)), v131);
									v247 = (a3 > 0u32);
									if v247 {
										v250 = bsl_r(v244, ceq_r(v246, splat(a3 as u32)), splat(if v247 { u32::MAX } else { 0 }));
										v253 = v250;
										break 'b34;
									} else {
										v253 = splat(if v247 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v254 = v253;
								v255 = and_r(v244, v254);
								v256 = bsl_r(v255, v126, v132);
								v257 = bsl_r(v255, v133, v134);
								v259 = bsl_r(v213, add_r(v133, splat(1u32 as u32)), v133);
								v260 = bic_r(v213, v64);
								v261 = any(&v260);
								if v261 {
									v263 = i800d7e2afbda7fb3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v260, a0, v91, v103, v221, v218, v220);
									v264 = bsl_r(v260, v263, v126);
									(v125, v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v260, v264, v218, v220, v221, v241, v246, v256, v259, v257);
									continue 'l15;
								} else {
									(v137, v138, v139, v140) = (v246, v257, v259, v256);
									break 'b20;
								}
							} else {
								(v137, v138, v139, v140) = (v131, v134, v133, v132);
								break 'b20;
							}
						} else {
							(v137, v138, v139, v140) = (v131, v134, v133, v132);
							break 'b20;
						}
					}
					'b27: {
						v141 = ceq_r(v116, R([vdupq_n_u32(0); 1]));
						v144 = and_r(v141, ceq_r(splat(a3 as u32), add_r(v137, splat(1u32 as u32))));
						v145 = ((-1i64 as i32) as i64);
						v146 = i2e572fbcad90b1e7(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v91, v103, splat64(v145 as u64), splat64(v145 as u64));
						v149 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v149, v65, (lo::<1, 2>(v91)));
						v154 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v154, v65, (lo::<1, 2>(v103)));
						v159 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v160 = lo::<1, 2>(v115);
						sta_u32(v159, v65, v160);
						v164 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v165 = i0074b6de01adf99b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v91);
						sta_u32(v164, v65, v165);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, v138);
						v173 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v174 = v116;
						v175 = bic_r(v65, v174);
						v176 = v144;
						v177 = bic_r(v175, v176);
						sta_u32(v173, v65, bsl_r(v175, bsl_r(v177, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v183 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v184 = bic_r(v65, v176);
						sta_u32(v183, v65, add_r(v139, bsl_r(v184, splat(0u32 as u32), splat(1u32 as u32))));
						v190 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v190, v65, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, v146);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, splat(a3 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, splat(0u32 as u32));
						v208 = and_r(v65, v176);
						v209 = any(&v208);
						if v209 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v208, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v208, v160);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v208, v146);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v208, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v208, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v208, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v208, splat(0u32 as u32));
							(v306, v307, v308, v309, v310) = (v208, splat(0u32 as u32), splat(0u32 as u32), v64, splat(0u32 as u32));
							'l26: loop {
								'b37: {
									v311 = any(&v306);
									if v311 {
										v320 = clt_r(v307, v146);
										v321 = and_r(v306, v320);
										v322 = any(&v321);
										if v322 {
											'b49: {
												v325 = i618997da85b07cf2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v321, a0, v91, v103, splat64(v145 as u64), splat64(v145 as u64), v307);
												v327 = ceq_r(v325, splat(4294967295u32 as u32));
												v328 = and_r(v321, v327);
												v329 = bsl_r(v328, splat(8u32 as u32), v308);
												v330 = orr_r(v309, v328);
												v331 = bic_r(v321, v330);
												v332 = any(&v331);
												if v332 {
													'b55: {
														v335 = cat_w(v325, R([vdupq_n_u32(0); 1]));
														v336 = fla((cx.fp as u64).wrapping_add(13056), 8);
														v337 = i889eb8d45013828f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v331, a0, v91, v335, v336);
														v339 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v307));
														v343 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v339)), R([vdupq_n_u32(0); 1])));
														sta_u32(v343, v331, splat(0u32 as u32));
														v346 = ceq_r(v337, splat(1u32 as u32));
														v347 = and_r(v331, v346);
														v348 = bic_r(v331, v346);
														v349 = any(&v347);
														if v349 {
															v358 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															v359 = i02f5338b178da447(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v347, a1, a4, v339, v358);
															v361 = cne_r(v359, splat(4294967295u32 as u32));
															v362 = and_r(v347, v361);
															v363 = bic_r(v347, v361);
															v364 = bsl_r(v362, splat(3u32 as u32), v337);
															v370 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v359, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v362);
															v371 = bsl_r(v362, v370, splat(0u32 as u32));
															v372 = any(&v363);
															if v372 {
																v393 = bsl_r(v363, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v307.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v371);
																(v375, v376) = (v364, v393);
																break 'b55;
															} else {
																(v375, v376) = (v364, v371);
																break 'b55;
															}
														} else {
															(v375, v376) = (v337, splat(0u32 as u32));
															break 'b55;
														}
													}
													v378 = ceq_r(v375, splat(6u32 as u32));
													v379 = and_r(v348, v378);
													v380 = bic_r(v348, v378);
													v381 = bsl_r(v379, splat(6u32 as u32), v329);
													v382 = orr_r(v330, v379);
													v384 = ceq_r(v375, splat(0u32 as u32));
													v385 = and_r(v380, v384);
													v386 = bsl_r(v385, splat(8u32 as u32), v381);
													v387 = orr_r(v382, v385);
													v388 = bic_r(v331, v387);
													v389 = any(&v388);
													if v389 {
														v396 = ceq_r(v375, splat(4u32 as u32));
														v399 = orr_r(v396, ceq_r(v375, splat(5u32 as u32)));
														v400 = and_r(v388, v399);
														v403 = bsl_r(v400, orr_r(v310, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v307.0[r], vdupq_n_u32(31))))))), v310);
														sta_u32(v343, v388, v375);
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v339, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v388, v376);
														v415 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v339, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v416 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														sta_u32(v415, v388, (lo::<1, 2>(v416)));
														v423 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v339, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v424 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														sta_u32(v423, v388, (lo::<1, 2>(shr64(v424, (32u64 as u32) % 64))));
														(v352, v353, v354) = (v387, v386, v403);
														break 'b49;
													} else {
														(v352, v353, v354) = (v387, v386, v310);
														break 'b49;
													}
												} else {
													(v352, v353, v354) = (v330, v329, v310);
													break 'b49;
												}
											}
											v355 = bic_r(v321, v352);
											v356 = any(&v355);
											if v356 {
												v432 = bsl_r(v355, add_r(v307, splat(1u32 as u32)), v307);
												(v306, v307, v308, v309, v310) = (v355, v432, v353, v352, v354);
												continue 'l26;
											} else {
												(v313, v314, v315) = (v352, v354, v353);
												break 'b37;
											}
										} else {
											(v313, v314, v315) = (v309, v310, v308);
											break 'b37;
										}
									} else {
										(v313, v314, v315) = (v309, v310, v308);
										break 'b37;
									}
								}
								v316 = bic_r(v208, v313);
								v317 = any(&v316);
								if v317 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v316, v314);
									v442 = bsl_r(v316, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146))), splat(12u32 as u32));
									v443 = bsl_r(v316, splat(1u32 as u32), splat(0u32 as u32));
									v444 = bsl_r(v316, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v297, v298, v299, v300, v301, v302) = (v313, v307, v315, v442, v444, v443);
									break 'b27;
								} else {
									(v297, v298, v299, v300, v301, v302) = (v313, v307, v315, splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
									break 'b27;
								}
							}
						} else {
							(v297, v298, v299, v300, v301, v302) = (v64, splat(v31 as u32), splat(0u32 as u32), splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
							break 'b27;
						}
					}
					v303 = bic_r(v65, v297);
					v304 = any(&v303);
					if v304 {
						(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488) = (v303, splat(0u32 as u32), v298, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v299, v297, v300, splat(v31 as u32), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v301, splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v302, splat(v31 as u32));
						'l38: loop {
							'b52: {
								v489 = any(&v449);
								if v489 {
									v499 = clt_r(v450, v139);
									v500 = and_r(v449, v499);
									v501 = any(&v500);
									if v501 {
										'b66: {
											v504 = ceq_r(v450, splat(0u32 as u32));
											v506 = and_r(v504, cne_r(v140, splat(4294967295u32 as u32)));
											v507 = v506;
											v508 = and_r(v500, v507);
											v509 = bic_r(v500, v507);
											v510 = bsl_r(v508, v140, v451);
											v511 = any(&v509);
											if v511 {
												'b69: {
													v514 = i800d7e2afbda7fb3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v509, a0, v91, v103, v452, v453, v454);
													v515 = bsl_r(v509, v514, v510);
													v517 = ceq_r(v515, v140);
													v518 = and_r(v509, v517);
													v519 = any(&v518);
													if v519 {
														v539 = i38d3d8e237d2869e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v518, a0, v515);
														v540 = bsl_w(v518, v539, v453);
														v541 = i2c42377bc62f085e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v518, a0, v515);
														v542 = bsl_w(v518, v541, v454);
														v543 = bsl_r(v518, splat(if false { u32::MAX } else { 0 }), v452);
														v544 = i800d7e2afbda7fb3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v518, a0, v91, v103, v543, v540, v542);
														v545 = bsl_r(v518, v544, v515);
														(v548, v549, v550, v551) = (v545, v540, v542, v543);
														break 'b69;
													} else {
														(v548, v549, v550, v551) = (v515, v453, v454, v452);
														break 'b69;
													}
												}
												v552 = i38d3d8e237d2869e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v509, a0, v548);
												v553 = bsl_w(v509, v552, v549);
												v554 = i2c42377bc62f085e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v509, a0, v548);
												v555 = bsl_w(v509, v554, v550);
												v556 = bsl_r(v509, splat(if false { u32::MAX } else { 0 }), v551);
												(v522, v523, v524, v525) = (v548, v556, v553, v555);
												break 'b66;
											} else {
												(v522, v523, v524, v525) = (v510, v452, v453, v454);
												break 'b66;
											}
										}
										'b73: {
											v526 = i38d3d8e237d2869e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v500, a0, v522);
											v527 = fla((cx.fp as u64).wrapping_add(13056), 8);
											v528 = i2c42377bc62f085e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v500, a0, v522);
											{ let i = words1(iota(0)); stj_u64(v500, v528, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v530 = add64(a0, splat64(180u64 as u64));
											v531 = lda_u32(v530, v500);
											v532 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v500, a0, v531, v522);
											v533 = (l64(a0)[first(&v500) & 7] as u64);
											v535 = eq64(a0, splat64(v533 as u64));
											v536 = bic_r(v500, v535);
											v537 = any(&v536);
											if v537 {
												i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v500, a0, v532);
												v559 = fla((cx.fp as u64).wrapping_add(37888), 80);
												cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v500, 80);
												break 'b73;
											} else {
												i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v500, v533, v532);
												v563 = fla((cx.fp as u64).wrapping_add(37888), 80);
												cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v500, 80);
												break 'b73;
											}
										}
										'b79: {
											v566 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v500, v75, v522, splat(4u32 as u32));
											v567 = bsl_w(v500, v566, v455);
											v568 = lda_u32(v530, v500);
											v569 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v500, a0, v568, v522);
											if v537 {
												i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v500, a0, v569);
												v572 = fla((cx.fp as u64).wrapping_add(37888), 80);
												cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v500, 80);
												break 'b79;
											} else {
												i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v500, v533, v569);
												v576 = fla((cx.fp as u64).wrapping_add(37888), 80);
												cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v500, 80);
												break 'b79;
											}
										}
										v579 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v500, v75, v522, splat(5u32 as u32));
										v580 = bsl_w(v500, v579, v456);
										v581 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
										v582 = i2e572fbcad90b1e7(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v500, a0, v91, v103, v526, v581);
										v583 = ceq_r(v140, splat(4294967295u32 as u32));
										v585 = orr_r(v583, v504);
										v586 = and_r(v500, v585);
										v587 = bic_r(v500, v585);
										v588 = bsl_r(v586, v450, v457);
										v589 = sub_r(v450, splat(1u32 as u32));
										v591 = cgt_r(v450, v138);
										v592 = and_r(v587, v591);
										v593 = bic_r(v587, v591);
										v595 = bsl_r(v593, splat(0u32 as u32), bsl_r(v592, splat(1u32 as u32), v458));
										v597 = bsl_r(v587, add_r(v589, v595), v588);
										v598 = eq64(v567, v119);
										v600 = orr_r(v583, v598);
										v601 = and_r(v500, v600);
										v602 = bic_r(v500, v600);
										v603 = bsl_r(v601, splat(0u32 as u32), v459);
										v604 = and_r(v602, v507);
										v605 = bic_r(v602, v507);
										v606 = bsl_r(v604, splat(2u32 as u32), v460);
										v608 = clt_r(v597, v138);
										v609 = and_r(v605, v608);
										v610 = bic_r(v605, v608);
										v612 = bsl_r(v610, splat(3u32 as u32), bsl_r(v609, splat(4u32 as u32), v461));
										v613 = bsl_r(v605, v612, v606);
										v614 = bsl_r(v602, v613, v603);
										(v616, v617, v618, v619, v620, v621, v622) = (v500, splat(0u32 as u32), v462, v463, v464, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l82: loop {
											'b94: {
												v623 = any(&v616);
												if v623 {
													v634 = clt_r(v617, v582);
													v635 = and_r(v616, v634);
													v636 = any(&v635);
													if v636 {
														'b107: {
															v639 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															v640 = i618997da85b07cf2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v635, a0, v91, v103, v526, v639, v617);
															v642 = ceq_r(v640, splat(4294967295u32 as u32));
															v643 = and_r(v635, v642);
															v644 = bsl_r(v643, splat(8u32 as u32), v619);
															v645 = orr_r(v620, v643);
															v646 = bic_r(v635, v645);
															v647 = any(&v646);
															if v647 {
																v650 = cat_w(v640, R([vdupq_n_u32(0); 1]));
																v651 = fla((cx.fp as u64).wrapping_add(15872), 8);
																v652 = i889eb8d45013828f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v646, a0, v91, v650, v651);
																v654 = ceq_r(v652, splat(0u32 as u32));
																v655 = and_r(v646, v654);
																v656 = bsl_r(v655, splat(8u32 as u32), v644);
																v657 = orr_r(v645, v655);
																v658 = bic_r(v646, v657);
																v659 = any(&v658);
																if v659 {
																	'b120: {
																		v669 = ceq_r(v652, splat(1u32 as u32));
																		v670 = v669;
																		v671 = and_r(v658, v670);
																		v672 = any(&v671);
																		if v672 {
																			v675 = ld64n((cx.fp as u64).wrapping_add(15872) as u64);
																			v676 = i02f5338b178da447(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v671, a1, a4, v465, v675);
																			v678 = bsl_r(v671, ceq_r(v676, splat(4294967295u32 as u32)), v669);
																			v681 = v678;
																			break 'b120;
																		} else {
																			v681 = v669;
																			break 'b120;
																		}
																	}
																	v682 = v681;
																	v683 = and_r(v658, v682);
																	v684 = bsl_r(v683, splat(if true { u32::MAX } else { 0 }), v621);
																	v686 = ceq_r(v652, splat(6u32 as u32));
																	v687 = and_r(v658, v686);
																	v688 = bsl_r(v687, splat(if true { u32::MAX } else { 0 }), v622);
																	(v662, v663, v664, v665) = (v657, v656, v684, v688);
																	break 'b107;
																} else {
																	(v662, v663, v664, v665) = (v657, v656, v621, v622);
																	break 'b107;
																}
															} else {
																(v662, v663, v664, v665) = (v645, v644, v621, v622);
																break 'b107;
															}
														}
														v666 = bic_r(v635, v662);
														v667 = any(&v666);
														if v667 {
															v691 = bsl_r(v666, add_r(v617, splat(1u32 as u32)), v617);
															(v616, v617, v618, v619, v620, v621, v622) = (v666, v691, v640, v663, v662, v664, v665);
															continue 'l82;
														} else {
															(v625, v626, v627, v628, v629) = (v662, v663, v664, v665, v640);
															break 'b94;
														}
													} else {
														(v625, v626, v627, v628, v629) = (v620, v619, v621, v622, v618);
														break 'b94;
													}
												} else {
													(v625, v626, v627, v628, v629) = (v620, v619, v621, v622, v618);
													break 'b94;
												}
											}
											'b110: {
												v630 = bic_r(v500, v625);
												v631 = any(&v630);
												if v631 {
													'b117: {
														v694 = v598;
														v695 = and_r(v630, v694);
														v696 = bic_r(v630, v694);
														v697 = bsl_r(v695, splat(4294967295u32 as u32), v466);
														v698 = any(&v696);
														if v698 {
															v731 = i25a200a96d9dc73d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v696, a1, v580, v582);
															v732 = bsl_r(v696, v731, v697);
															v735 = v732;
															break 'b117;
														} else {
															v735 = v697;
															break 'b117;
														}
													}
													'b124: {
														v736 = any(&v695);
														if v736 {
															(v747, v748, v749, v750, v751) = (v695, splat(0u32 as u32), splat(4294967295u32 as u32), v467, v468);
															'l123: loop {
																'b131: {
																	v752 = any(&v747);
																	if v752 {
																		v773 = clt_r(v748, splat(6u32 as u32));
																		v776 = and_r(v773, ceq_r(v749, splat(4294967295u32 as u32)));
																		v777 = and_r(v747, v776);
																		v778 = any(&v777);
																		if v778 {
																			'b141: {
																				v785 = add64(a1, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v748))), R([vdupq_n_u32(0); 1])));
																				v786 = lda_u32(v785, v777);
																				v788 = bsl_w(v777, cat_w(v786, R([vdupq_n_u32(0); 1])), v750);
																				v789 = ne64(v788, splat64((0i64 as i64) as u64));
																				v790 = v789;
																				v791 = and_r(v777, v790);
																				v792 = any(&v791);
																				if v792 {
																					v795 = lda_u32(v785, v791);
																					v797 = bsl_w(v791, cat_w(v795, R([vdupq_n_u32(0); 1])), v751);
																					v799 = bsl_r(v791, eq64(v797, v580), v789);
																					(v802, v803) = (v799, v797);
																					break 'b141;
																				} else {
																					(v802, v803) = (v789, v751);
																					break 'b141;
																				}
																			}
																			v804 = v802;
																			v805 = and_r(v777, v804);
																			v806 = bsl_r(v805, v748, v749);
																			v807 = bic_r(v777, v625);
																			v808 = any(&v807);
																			if v808 {
																				v811 = bsl_r(v807, add_r(v748, splat(1u32 as u32)), v748);
																				(v747, v748, v749, v750, v751) = (v807, v811, v806, v788, v803);
																				continue 'l123;
																			} else {
																				(v754, v755, v756) = (v806, v788, v803);
																				break 'b131;
																			}
																		} else {
																			(v754, v755, v756) = (v749, v750, v751);
																			break 'b131;
																		}
																	} else {
																		(v754, v755, v756) = (v749, v750, v751);
																		break 'b131;
																	}
																}
																v757 = bic_r(v695, v625);
																v759 = ceq_r(v754, splat(4294967295u32 as u32));
																v760 = and_r(v757, v759);
																v761 = bsl_r(v760, splat(7u32 as u32), v626);
																v762 = orr_r(v625, v760);
																v763 = bic_r(v757, v762);
																v765 = orr_r(v627, v628);
																v766 = and_r(v763, v765);
																v767 = bsl_r(v766, splat(5u32 as u32), v761);
																v768 = orr_r(v762, v766);
																v769 = bic_r(v763, v768);
																v770 = bsl_r(v769, splat(5u32 as u32), v629);
																v771 = bsl_r(v769, v754, v469);
																(v740, v741, v742, v743, v744, v745) = (v767, v768, v770, v771, v755, v756);
																break 'b124;
															}
														} else {
															(v740, v741, v742, v743, v744, v745) = (v626, v625, v629, v469, v467, v468);
															break 'b124;
														}
													}
													'b134: {
														if v698 {
															v815 = eq64(v567, v122);
															v816 = and_r(v696, v815);
															v817 = bic_r(v696, v815);
															v820 = and_r(ceq_r(v506, R([vdupq_n_u32(0); 1])), v627);
															v821 = and_r(v816, v820);
															v822 = bsl_r(v821, splat(4u32 as u32), v740);
															v823 = orr_r(v741, v821);
															v824 = bic_r(v816, v823);
															v825 = and_r(v824, v507);
															v826 = bic_r(v824, v507);
															v828 = bsl_r(v826, splat(4u32 as u32), bsl_r(v825, splat(1u32 as u32), v470));
															v829 = bsl_r(v824, v828, v742);
															v831 = ceq_r(v735, splat(4294967295u32 as u32));
															v832 = and_r(v824, v831);
															v833 = bic_r(v824, v831);
															v835 = bsl_r(v833, v735, bsl_r(v832, splat(255u32 as u32), v471));
															v836 = bsl_r(v824, v835, v743);
															v837 = bsl_r(v824, splat(1u32 as u32), splat(0u32 as u32));
															v838 = any(&v817);
															if v838 {
																'b144: {
																	v854 = and_r(v628, v141);
																	v857 = orr_r(v627, and_r(v854, ceq_r(v144, R([vdupq_n_u32(0); 1]))));
																	v858 = v857;
																	v859 = bic_r(v817, v858);
																	v860 = any(&v859);
																	if v860 {
																		'b151: {
																			v863 = v141;
																			v864 = and_r(v859, v863);
																			v865 = any(&v864);
																			if v865 {
																				'b155: {
																					v888 = eq64(v580, v115);
																					v889 = v888;
																					v890 = bic_r(v864, v889);
																					v891 = any(&v890);
																					if v891 {
																						v897 = i9ccb1471495f48a4(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v890, a0, v580);
																						v898 = bsl_r(v890, v897, v888);
																						v901 = v898;
																						break 'b155;
																					} else {
																						v901 = v888;
																						break 'b155;
																					}
																				}
																				v902 = bsl_r(v864, v901, v141);
																				v894 = v902;
																				break 'b151;
																			} else {
																				v894 = v141;
																				break 'b151;
																			}
																		}
																		v895 = bsl_r(v859, v894, v857);
																		v868 = v895;
																		break 'b144;
																	} else {
																		v868 = v857;
																		break 'b144;
																	}
																}
																v871 = orr_r(v506, and_r(v868, v472));
																v872 = and_r(v817, v871);
																v873 = bic_r(v817, v871);
																v874 = bsl_r(v872, splat(1u32 as u32), v473);
																v875 = v868;
																v876 = and_r(v873, v875);
																v877 = bic_r(v873, v875);
																v879 = bsl_r(v877, splat(3u32 as u32), bsl_r(v876, splat(2u32 as u32), v474));
																v880 = bsl_r(v873, v879, v874);
																v881 = bsl_r(v817, v880, v829);
																v882 = and_r(v817, v831);
																v883 = bic_r(v817, v831);
																v885 = bsl_r(v883, v735, bsl_r(v882, splat(255u32 as u32), v475));
																v886 = bsl_r(v817, v885, v836);
																(v841, v842, v843, v844, v845, v846, v847, v848, v849, v850) = (v823, v881, v886, v837, v822, v828, v835, v880, v879, v885);
																break 'b134;
															} else {
																(v841, v842, v843, v844, v845, v846, v847, v848, v849, v850) = (v823, v829, v836, v837, v822, v828, v835, v473, v474, v475);
																break 'b134;
															}
														} else {
															(v841, v842, v843, v844, v845, v846, v847, v848, v849, v850) = (v741, v742, v743, splat(0u32 as u32), v740, v470, v471, v473, v474, v475);
															break 'b134;
														}
													}
													v851 = bic_r(v630, v841);
													v852 = any(&v851);
													if v852 {
														'b154: {
															v904 = ceq_r(v842, splat(1u32 as u32));
															v907 = orr_r(v904, ceq_r(v842, splat(2u32 as u32)));
															v908 = and_r(v851, v907);
															v909 = any(&v908);
															if v909 {
																'b156: {
																	v913 = ceq_r(v735, splat(4294967295u32 as u32));
																	v914 = and_r(v908, v913);
																	v915 = bic_r(v908, v913);
																	v916 = bsl_r(v914, splat(4294967295u32 as u32), v476);
																	v917 = any(&v915);
																	if v917 {
																		v985 = ceq_r(v735, splat(2u32 as u32));
																		v986 = and_r(v915, v985);
																		v987 = bic_r(v915, v985);
																		v988 = bsl_r(v986, splat(3u32 as u32), v477);
																		v990 = ceq_r(v735, splat(3u32 as u32));
																		v991 = and_r(v987, v990);
																		v992 = bic_r(v987, v990);
																		v993 = bsl_r(v991, splat(2u32 as u32), v478);
																		v995 = ceq_r(v735, splat(6u32 as u32));
																		v996 = and_r(v992, v995);
																		v997 = bic_r(v992, v995);
																		v999 = bsl_r(v997, splat(1u32 as u32), bsl_r(v996, splat(4294967295u32 as u32), v479));
																		v1000 = bsl_r(v992, v999, v993);
																		v1001 = bsl_r(v987, v1000, v988);
																		v1002 = bsl_r(v915, v1001, v916);
																		(v1005, v1006, v1007, v1008) = (v1002, v1001, v1000, v999);
																		break 'b156;
																	} else {
																		(v1005, v1006, v1007, v1008) = (v916, v477, v478, v479);
																		break 'b156;
																	}
																}
																'b164: {
																	v1010 = cne_r(v1005, splat(4294967295u32 as u32));
																	v1011 = and_r(v908, v1010);
																	v1012 = any(&v1011);
																	if v1012 {
																		'b168: {
																			v1014 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																			v1015 = i618997da85b07cf2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1011, a0, v91, v103, v526, v1014, v1005);
																			v1016 = cne_r(v1015, splat(4294967295u32 as u32));
																			v1017 = v1016;
																			v1018 = and_r(v1011, v1017);
																			v1019 = any(&v1018);
																			if v1019 {
																				v1036 = cat_w(v1015, R([vdupq_n_u32(0); 1]));
																				v1037 = fla((cx.fp as u64).wrapping_add(17664), 8);
																				v1038 = i889eb8d45013828f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1018, a0, v91, v1036, v1037);
																				v1040 = bsl_r(v1018, ceq_r(v1038, splat(1u32 as u32)), v1016);
																				v1043 = v1040;
																				break 'b168;
																			} else {
																				v1043 = v1016;
																				break 'b168;
																			}
																		}
																		v1044 = v1043;
																		v1045 = and_r(v1011, v1044);
																		v1046 = any(&v1045);
																		if v1046 {
																			v1048 = fla((cx.fp as u64).wrapping_add(17664), 8);
																			v1049 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																			v1050 = i02f5338b178da447(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1045, a1, a4, v465, v1049);
																			v1052 = cne_r(v1050, splat(4294967295u32 as u32));
																			v1053 = and_r(v1045, v1052);
																			v1054 = any(&v1053);
																			if v1054 {
																				'b189: {
																					v1062 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1050, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1053);
																					v1064 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1062.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1065 = bsl_r(v1053, v1064, v480);
																					v1066 = clt_r(v1065, splat(6u32 as u32));
																					v1067 = v1066;
																					v1068 = and_r(v1053, v1067);
																					v1069 = any(&v1068);
																					if v1069 {
																						v1074 = bsl_r(v1068, and_r(R(core::array::from_fn(|r| vshlq_u32(v1062.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v481);
																						v1075 = bsl_r(v1068, v1064, v482);
																						v1077 = ceq_r(v1075, splat(2u32 as u32));
																						v1078 = and_r(v1068, v1077);
																						v1079 = bic_r(v1068, v1077);
																						v1080 = bsl_r(v1078, splat(3u32 as u32), v483);
																						v1082 = ceq_r(v1075, splat(3u32 as u32));
																						v1083 = and_r(v1079, v1082);
																						v1084 = bic_r(v1079, v1082);
																						v1085 = bsl_r(v1083, splat(2u32 as u32), v484);
																						v1087 = ceq_r(v1075, splat(6u32 as u32));
																						v1088 = and_r(v1084, v1087);
																						v1089 = bic_r(v1084, v1087);
																						v1091 = bsl_r(v1089, splat(1u32 as u32), bsl_r(v1088, splat(4294967295u32 as u32), v485));
																						v1092 = bsl_r(v1084, v1091, v1085);
																						v1093 = bsl_r(v1079, v1092, v1080);
																						v1094 = bsl_r(v1068, v1093, v486);
																						v1096 = bsl_r(v1068, ceq_r(v1074, v1094), v1066);
																						(v1099, v1100, v1101, v1102, v1103, v1104, v1105) = (v1096, v1074, v1075, v1093, v1092, v1091, v1094);
																						break 'b189;
																					} else {
																						(v1099, v1100, v1101, v1102, v1103, v1104, v1105) = (v1066, v481, v482, v483, v484, v485, v486);
																						break 'b189;
																					}
																				}
																				v1106 = v1099;
																				v1107 = and_r(v1053, v1106);
																				v1108 = bsl_r(v1107, v1062, splat(4294967295u32 as u32));
																				(v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029) = (v1108, v1065, v1100, v1101, v1102, v1103, v1104, v1105);
																				break 'b164;
																			} else {
																				(v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029) = (splat(4294967295u32 as u32), v480, v481, v482, v483, v484, v485, v486);
																				break 'b164;
																			}
																		} else {
																			(v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029) = (splat(4294967295u32 as u32), v480, v481, v482, v483, v484, v485, v486);
																			break 'b164;
																		}
																	} else {
																		(v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029) = (splat(4294967295u32 as u32), v480, v481, v482, v483, v484, v485, v486);
																		break 'b164;
																	}
																}
																'b175: {
																	v1031 = cne_r(v1022, splat(4294967295u32 as u32));
																	v1032 = and_r(v908, v1031);
																	v1033 = bic_r(v908, v1031);
																	v1034 = any(&v1032);
																	if v1034 {
																		v1111 = bsl_r(v1032, and_r(v1022, splat(255u32 as u32)), splat(255u32 as u32));
																		v1114 = v1111;
																		break 'b175;
																	} else {
																		v1114 = splat(255u32 as u32);
																		break 'b175;
																	}
																}
																v1119 = orr_r(ceq_r(and_r(v116, ceq_r(v735, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v506);
																v1120 = and_r(v1033, v1119);
																v1121 = bsl_r(v1120, v487, splat(4294967295u32 as u32));
																v1122 = bsl_r(v1120, v487, v1114);
																v1124 = bsl_r(v1120, add_r(v487, splat(1u32 as u32)), v487);
																(v920, v921, v922, v923, v924, v925, v926, v927, v928, v929, v930, v931, v932, v933) = (v1121, v1122, v1005, v1006, v1007, v1008, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1124);
																break 'b154;
															} else {
																(v920, v921, v922, v923, v924, v925, v926, v927, v928, v929, v930, v931, v932, v933) = (splat(4294967295u32 as u32), splat(255u32 as u32), v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487);
																break 'b154;
															}
														}
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v465)), R([vdupq_n_u32(0); 1]))), v851, v842);
														v943 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
														sta_u32(v943, v851, (lo::<1, 2>(v580)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v851, v582);
														v956 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v958 = orr_r(v843, R(core::array::from_fn(|r| vshlq_u32(v614.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														sta_u32(v956, v851, orr_r(v958, R(core::array::from_fn(|r| vshlq_u32(v844.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
														v966 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
														sta_u32(v966, v851, (lo::<1, 2>(v526)));
														v973 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v974 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														sta_u32(v973, v851, (lo::<1, 2>(v974)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v851, v920);
														(v1126, v1127, v1128, v1129) = (v851, splat(0u32 as u32), v488, splat(0u32 as u32));
														'l157: loop {
															'b167: {
																v1130 = any(&v1126);
																if v1130 {
																	v1150 = clt_r(v1127, v582);
																	v1151 = and_r(v1126, v1150);
																	v1152 = any(&v1151);
																	if v1152 {
																		'b178: {
																			v1155 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																			v1156 = i618997da85b07cf2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1151, a0, v91, v103, v526, v1155, v1127);
																			v1157 = cat_w(v1156, R([vdupq_n_u32(0); 1]));
																			v1158 = fla((cx.fp as u64).wrapping_add(17664), 8);
																			v1159 = i889eb8d45013828f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1151, a0, v91, v1157, v1158);
																			v1160 = add_r(v465, splat(8u32 as u32));
																			v1162 = add_r(v1160, mul_r(splat(4u32 as u32), v1127));
																			v1166 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1162)), R([vdupq_n_u32(0); 1])));
																			sta_u32(v1166, v1151, splat(0u32 as u32));
																			v1169 = ceq_r(v1159, splat(1u32 as u32));
																			v1170 = and_r(v1151, v1169);
																			v1171 = any(&v1170);
																			if v1171 {
																				v1174 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																				v1175 = i02f5338b178da447(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1170, a1, a4, v1162, v1174);
																				v1176 = cne_r(v1175, splat(4294967295u32 as u32));
																				v1179 = and_r(v1176, cge_r(v1175, v465));
																				v1180 = and_r(v1170, v1179);
																				v1181 = bic_r(v1170, v1179);
																				v1182 = bsl_r(v1180, splat(3u32 as u32), v1159);
																				v1187 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1175, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																				v1188 = lda_u32(v1187, v1180);
																				v1189 = bsl_r(v1180, v1188, splat(0u32 as u32));
																				v1190 = any(&v1181);
																				if v1190 {
																					v1234 = v1176;
																					v1235 = and_r(v1181, v1234);
																					v1236 = bic_r(v1181, v1234);
																					v1237 = bsl_r(v1235, splat(2u32 as u32), v1182);
																					v1238 = lda_u32(v1187, v1235);
																					v1239 = bsl_r(v1235, v1238, v1189);
																					v1240 = any(&v1236);
																					if v1240 {
																						'b190: {
																							v1244 = and_r(v116, cne_r(v735, splat(4294967295u32 as u32)));
																							v1247 = and_r(v1244, ceq_r(v1127, splat(0u32 as u32)));
																							v1248 = and_r(v1236, v1247);
																							v1249 = bic_r(v1236, v1247);
																							v1250 = any(&v1248);
																							if v1250 {
																								v1253 = bsl_r(v1248, splat(65535u32 as u32), v1239);
																								v1256 = v1253;
																								break 'b190;
																							} else {
																								v1256 = v1239;
																								break 'b190;
																							}
																						}
																						v1257 = any(&v1249);
																						if v1257 {
																							v1260 = ceq_r(v735, splat(4294967295u32 as u32));
																							v1261 = and_r(v1249, v1260);
																							v1262 = bic_r(v1249, v1260);
																							v1264 = bsl_r(v1262, v735, bsl_r(v1261, splat(254u32 as u32), v1128));
																							v1266 = orr_r(v921, R(core::array::from_fn(|r| vshlq_u32(v1264.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1269 = bsl_r(v1249, orr_r(v1266, R(core::array::from_fn(|r| vshlq_u32(v1127.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1256);
																							(v1193, v1194, v1195) = (v1237, v1269, v1264);
																							break 'b178;
																						} else {
																							(v1193, v1194, v1195) = (v1237, v1256, v1128);
																							break 'b178;
																						}
																					} else {
																						(v1193, v1194, v1195) = (v1237, v1239, v1128);
																						break 'b178;
																					}
																				} else {
																					(v1193, v1194, v1195) = (v1182, v1189, v1128);
																					break 'b178;
																				}
																			} else {
																				(v1193, v1194, v1195) = (v1159, splat(0u32 as u32), v1128);
																				break 'b178;
																			}
																		}
																		v1196 = ceq_r(v1193, splat(2u32 as u32));
																		v1198 = orr_r(v1196, ceq_r(v1193, splat(4u32 as u32)));
																		v1201 = orr_r(v1198, ceq_r(v1193, splat(5u32 as u32)));
																		v1202 = and_r(v1151, v1201);
																		v1205 = bsl_r(v1202, orr_r(v1129, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1127.0[r], vdupq_n_u32(31))))))), v1129);
																		sta_u32(v1166, v1151, v1193);
																		sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1162, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1151, v1194);
																		v1217 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1162, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																		v1218 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																		sta_u32(v1217, v1151, (lo::<1, 2>(v1218)));
																		v1225 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1162, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																		v1226 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																		sta_u32(v1225, v1151, (lo::<1, 2>(shr64(v1226, (32u64 as u32) % 64))));
																		v1231 = bic_r(v1151, v841);
																		v1232 = any(&v1231);
																		if v1232 {
																			v1273 = bsl_r(v1231, add_r(v1127, splat(1u32 as u32)), v1127);
																			(v1126, v1127, v1128, v1129) = (v1231, v1273, v1195, v1205);
																			continue 'l157;
																		} else {
																			(v1132, v1133) = (v1205, v1195);
																			break 'b167;
																		}
																	} else {
																		(v1132, v1133) = (v1129, v1128);
																		break 'b167;
																	}
																} else {
																	(v1132, v1133) = (v1129, v1128);
																	break 'b167;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v851, v1132);
															v1143 = bsl_r(v851, add_r(v465, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v582))), v465);
															v1145 = ne64(v567, v119);
															v1146 = and_r(v851, v1145);
															v1147 = bsl_r(v1146, splat(if false { u32::MAX } else { 0 }), v472);
															(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v841, v842, v845, v1143, v735, v744, v745, v843, v846, v847, v1147, v848, v849, v850, v922, v923, v924, v925, v926, v927, v928, v929, v930, v931, v932, v933, v1133);
															break 'b110;
														}
													} else {
														(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v841, v842, v845, v465, v735, v744, v745, v843, v846, v847, v472, v848, v849, v850, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488);
														break 'b110;
													}
												} else {
													(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v625, v629, v626, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488);
													break 'b110;
												}
											}
											v728 = bic_r(v500, v701);
											v729 = any(&v728);
											if v729 {
												v1277 = bsl_r(v728, add_r(v450, splat(1u32 as u32)), v450);
												(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488) = (v728, v1277, v522, v523, v524, v525, v567, v580, v597, v595, v614, v613, v612, v702, v703, v701, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
												continue 'l38;
											} else {
												(v491, v492, v493, v494) = (v701, v704, v726, v703);
												break 'b52;
											}
										}
									} else {
										(v491, v492, v493, v494) = (v464, v465, v487, v463);
										break 'b52;
									}
								} else {
									(v491, v492, v493, v494) = (v464, v465, v487, v463);
									break 'b52;
								}
							}
							v495 = bic_r(v303, v491);
							v496 = any(&v495);
							if v496 {
								'b72: {
									v1280 = and_r(v495, v176);
									v1281 = any(&v1280);
									if v1281 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v492)), R([vdupq_n_u32(0); 1]))), v1280, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1280, v160);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1280, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1280, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1280, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1280, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1280, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1280, splat(0u32 as u32));
										sta_u32(v190, v1280, v493);
										v1332 = bsl_r(v1280, splat(0u32 as u32), v494);
										v1333 = orr_r(v491, v1280);
										(v1336, v1337) = (v1333, v1332);
										break 'b72;
									} else {
										(v1336, v1337) = (v491, v494);
										break 'b72;
									}
								}
								v1338 = bic_r(v495, v1336);
								v1339 = any(&v1338);
								if v1339 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v492)), R([vdupq_n_u32(0); 1]))), v1338, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, v160);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, v146);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
									(v1384, v1385, v1386, v1387, v1388) = (v1338, splat(0u32 as u32), v1337, v1336, splat(0u32 as u32));
									'l78: loop {
										'b85: {
											v1389 = any(&v1384);
											if v1389 {
												v1398 = clt_r(v1385, v146);
												v1399 = and_r(v1384, v1398);
												v1400 = any(&v1399);
												if v1400 {
													'b97: {
														v1403 = i618997da85b07cf2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1399, a0, v91, v103, splat64(v145 as u64), splat64(v145 as u64), v1385);
														v1405 = ceq_r(v1403, splat(4294967295u32 as u32));
														v1406 = and_r(v1399, v1405);
														v1407 = bsl_r(v1406, splat(8u32 as u32), v1386);
														v1408 = orr_r(v1387, v1406);
														v1409 = bic_r(v1399, v1408);
														v1410 = any(&v1409);
														if v1410 {
															'b102: {
																v1413 = cat_w(v1403, R([vdupq_n_u32(0); 1]));
																v1414 = fla((cx.fp as u64).wrapping_add(13056), 8);
																v1415 = i889eb8d45013828f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1409, a0, v91, v1413, v1414);
																v1416 = add_r(v492, splat(8u32 as u32));
																v1418 = add_r(v1416, mul_r(splat(4u32 as u32), v1385));
																v1420 = ceq_r(v1415, splat(1u32 as u32));
																v1421 = and_r(v1409, v1420);
																v1422 = bic_r(v1409, v1420);
																v1423 = any(&v1421);
																if v1423 {
																	v1432 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																	v1433 = i02f5338b178da447(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1421, a1, a4, v492, v1432);
																	v1435 = ceq_r(v1433, splat(4294967295u32 as u32));
																	v1436 = and_r(v1421, v1435);
																	v1437 = bsl_r(v1436, splat(6u32 as u32), v1407);
																	v1438 = orr_r(v1408, v1436);
																	v1439 = bic_r(v1421, v1438);
																	v1440 = bsl_r(v1439, splat(2u32 as u32), v1415);
																	v1446 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1433, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1439);
																	v1447 = bsl_r(v1439, v1446, splat(0u32 as u32));
																	(v1450, v1451, v1452, v1453) = (v1440, v1437, v1438, v1447);
																	break 'b102;
																} else {
																	(v1450, v1451, v1452, v1453) = (v1415, v1407, v1408, splat(0u32 as u32));
																	break 'b102;
																}
															}
															v1455 = ceq_r(v1450, splat(6u32 as u32));
															v1456 = and_r(v1422, v1455);
															v1457 = bic_r(v1422, v1455);
															v1458 = bsl_r(v1456, splat(6u32 as u32), v1451);
															v1459 = orr_r(v1452, v1456);
															v1461 = ceq_r(v1450, splat(0u32 as u32));
															v1462 = and_r(v1457, v1461);
															v1463 = bsl_r(v1462, splat(8u32 as u32), v1458);
															v1464 = orr_r(v1459, v1462);
															v1465 = bic_r(v1409, v1464);
															v1466 = any(&v1465);
															if v1466 {
																v1470 = bsl_r(v1465, orr_r(v1388, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1385.0[r], vdupq_n_u32(31))))))), v1388);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1418)), R([vdupq_n_u32(0); 1]))), v1465, v1450);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1418, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1465, v1453);
																v1486 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1418, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1487 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																sta_u32(v1486, v1465, (lo::<1, 2>(v1487)));
																v1494 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1418, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1495 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																sta_u32(v1494, v1465, (lo::<1, 2>(shr64(v1495, (32u64 as u32) % 64))));
																(v1426, v1427, v1428) = (v1464, v1463, v1470);
																break 'b97;
															} else {
																(v1426, v1427, v1428) = (v1464, v1463, v1388);
																break 'b97;
															}
														} else {
															(v1426, v1427, v1428) = (v1408, v1407, v1388);
															break 'b97;
														}
													}
													v1429 = bic_r(v1399, v1426);
													v1430 = any(&v1429);
													if v1430 {
														v1503 = bsl_r(v1429, add_r(v1385, splat(1u32 as u32)), v1385);
														(v1384, v1385, v1386, v1387, v1388) = (v1429, v1503, v1427, v1426, v1428);
														continue 'l78;
													} else {
														(v1391, v1392, v1393) = (v1426, v1428, v1427);
														break 'b85;
													}
												} else {
													(v1391, v1392, v1393) = (v1387, v1388, v1386);
													break 'b85;
												}
											} else {
												(v1391, v1392, v1393) = (v1387, v1388, v1386);
												break 'b85;
											}
										}
										v1394 = bic_r(v1338, v1391);
										v1395 = any(&v1394);
										if v1395 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v492, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1394, v1392);
											sta_u32(v190, v1394, v493);
											v1513 = bsl_r(v1394, splat(0u32 as u32), v1393);
											v70 = v1513;
											break 'b5;
										} else {
											v70 = v1393;
											break 'b5;
										}
									}
								} else {
									v70 = v1337;
									break 'b5;
								}
							} else {
								v70 = v494;
								break 'b5;
							}
						}
					} else {
						v70 = v299;
						break 'b5;
					}
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v68 = ia1ce7c4e9363eb81(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v23, v50, v54, a2, a3, a4);
			v70 = v68;
			break 'b5;
		}
	}
	return v70;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ec4ff4da605ce8f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i397957124765a364(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i16c0ec41f5016fc7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = if5905a162296b0ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ecda22809aa4f62(cx: Cx) {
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
	i1305473c681a8a23(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f6e2dc86770e855(cx: Cx) {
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
	i93d8423373a10647(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_derived`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f9d5d22821407cc(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: bool;
	let mut v8: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	'b3: {
		v2 = k;
		v7 = false;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = 0i64;
		v14 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v20 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v18 = idca6399fa380ca4b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, v14);
			(v22, v23, v24, v25, v26) = (v2, splat(0u32 as u32), splat64(v12 as u64), splat(if v7 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = clt_r(v23, v18);
						v36 = and_r(v22, v35);
						v37 = any(&v36);
						if v37 {
							'b12: {
								v40 = i1507d44a448b60f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v36, a0, v14, v23);
								v41 = v40;
								v42 = and_r(v36, v41);
								v43 = any(&v42);
								if v43 {
									v46 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v14, v23);
									v47 = fla((cx.fp as u64).wrapping_add(14592), 80);
									i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v46);
									v49 = fla((cx.fp as u64).wrapping_add(26624), 80);
									cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v42, 80);
									v51 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, v47, v23, splat(2u32 as u32));
									v52 = bsl_w(v42, v51, v24);
									v54 = bsl_r(v42, eq64(v52, a1), v40);
									(v57, v58) = (v54, v52);
									break 'b12;
								} else {
									(v57, v58) = (v40, v24);
									break 'b12;
								}
							}
							v59 = v57;
							v60 = and_r(v36, v59);
							v61 = bsl_r(v60, splat(if true { u32::MAX } else { 0 }), v25);
							v62 = orr_r(v26, v60);
							v63 = bic_r(v36, v62);
							v64 = any(&v63);
							if v64 {
								v67 = bsl_r(v63, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v63, v67, v58, v61, v62);
								continue 'l4;
							} else {
								(v29, v30) = (v62, v61);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v2, v29);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v30);
				v20 = v32;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f9fc8ac75cf5e29(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `wv_lost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fa5fe4e00a6f23e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i9672855fe034fb72(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = ceq_r(v24, splat(4294967295u32 as u32));
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat(if v22 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v28;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc5354a578e16a8(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return v12;
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40207d0de92f2fac(cx: Cx) {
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
	i6d0c69d1a4a7882d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i403d3cd7f39fa62b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i9448b5f555eb9ad1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40409016b43e81e4(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i409b5f9c9863f9d1(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	'b3: {
		v3 = k;
		v6 = 0u32;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 8]; let xs = words1(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v7, v6);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

