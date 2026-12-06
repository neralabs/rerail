//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifccf01ff2713febc(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i83208a28da7e8a43(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcd341c52f3b6a05(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i95281bb6499a4c16(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifced597e2797f4eb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v32: R<1>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: bool;
	let mut v131: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v136: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v164: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v173: u32;
	let mut v177: u32;
	let mut v214: R<1>;
	let mut v235: u32;
	let mut v206: u32;
	let mut v210: u32;
	let mut v211: bool;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v237: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v223: bool;
	let mut v224: R<1>;
	let mut v227: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v259: u32;
	let mut v263: u32;
	let mut v264: u32;
	let mut v269: u32;
	let mut v273: u32;
	let mut v274: bool;
	let mut v290: u32;
	let mut v277: u32;
	let mut v292: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: bool;
	let mut v282: u32;
	let mut v309: u32;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v377: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u32;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v319: bool;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v400: u32;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v430: u32;
	let mut v433: u32;
	let mut v437: u32;
	let mut v441: u32;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v330: u64;
	let mut v331: u32;
	let mut v410: u32;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v474: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v336: u32;
	let mut v337: bool;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v476: bool;
	let mut v639: R<1>;
	let mut v640: u32;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v342: u32;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v615: u32;
	let mut v658: u32;
	let mut v661: u32;
	let mut v665: u32;
	let mut v669: u32;
	let mut v1051: u64;
	let mut v1052: R<1>;
	let mut v1079: u64;
	let mut v1084: u64;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v479: R<1>;
	let mut v480: u32;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v707: R<1>;
	let mut v708: R<2>;
	let mut v709: R<1>;
	let mut v710: R<2>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v725: bool;
	let mut v352: bool;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v495: u32;
	let mut v496: u32;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v727: bool;
	let mut v1103: u64;
	let mut v1104: u32;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v1043: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v520: bool;
	let mut v730: R<1>;
	let mut v731: u32;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v744: u32;
	let mut v749: u32;
	let mut v753: u32;
	let mut v754: u32;
	let mut v755: u32;
	let mut v369: u32;
	let mut v607: u32;
	let mut v526: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v541: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v782: bool;
	let mut v571: u64;
	let mut v573: u32;
	let mut v574: u64;
	let mut v578: u32;
	let mut v579: u64;
	let mut v583: u32;
	let mut v584: bool;
	let mut v587: R<1>;
	let mut v546: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v785: u64;
	let mut v787: u32;
	let mut v790: R<1>;
	let mut v791: u32;
	let mut v792: R<1>;
	let mut v604: R<1>;
	let mut v594: u64;
	let mut v598: u32;
	let mut v601: bool;
	let mut v602: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v551: R<1>;
	let mut v1035: u32;
	let mut v793: bool;
	let mut v605: R<1>;
	let mut v556: R<1>;
	let mut v821: bool;
	let mut v795: R<1>;
	let mut v561: R<1>;
	let mut v825: R<1>;
	let mut v828: R<1>;
	let mut v796: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v807: R<1>;
	let mut v810: u64;
	let mut v811: u32;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: u32;
	let mut v816: R<1>;
	let mut v817: u32;
	let mut v819: R<1>;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v884: bool;
	let mut v841: u32;
	let mut v848: R<1>;
	let mut v1001: R<1>;
	let mut v886: u64;
	let mut v888: u64;
	let mut v892: u32;
	let mut v893: u64;
	let mut v895: u32;
	let mut v896: bool;
	let mut v899: R<1>;
	let mut v845: R<1>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v989: R<1>;
	let mut v990: u32;
	let mut v916: R<1>;
	let mut v906: u64;
	let mut v910: u32;
	let mut v913: bool;
	let mut v914: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v852: u32;
	let mut v991: R<1>;
	let mut v994: R<1>;
	let mut v999: R<1>;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v928: R<1>;
	let mut v1009: u32;
	let mut v929: bool;
	let mut v1017: R<1>;
	let mut v1019: R<2>;
	let mut v1020: R<1>;
	let mut v1030: bool;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v954: R<1>;
	let mut v956: R<1>;
	let mut v964: R<1>;
	let mut v966: R<1>;
	let mut v974: R<1>;
	let mut v976: R<1>;
	let mut v982: R<1>;
	let mut v984: R<1>;
	v32 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (fp as u64).wrapping_add(7936);
	v97 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(49152), v32);
	v99 = (fp as u64).wrapping_add(66048);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v102 = i1589d6829c219f01(cx, fp.wrapping_add(49152), v32, a27);
	if ((v102 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v106 = i31c96e1c255d59d3(cx, fp.wrapping_add(49152), v32, v102);
			v110 = a1.wrapping_add((((v102.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v113 = a2.wrapping_add(((v102.wrapping_mul(v94) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = a4.wrapping_add(v119);
			v121 = a5.wrapping_add(v119);
			v122 = v121.wrapping_add(360u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = (v123 != 0u32);
			if v124 {
				v131 = v124;
				break 'b5;
			} else {
				v128 = (((v121.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 != 0u32);
				v131 = v129;
				break 'b5;
			}
		}
		if v131 {
			return ;
		} else {
			v136 = add_r(splat(a27.wrapping_sub(v106).wrapping_mul(8u32) as u32), a28);
			v141 = (((v120.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v143 = cge_r(v136, splat(v141 as u32));
			v144 = and_r(v32, v143);
			v145 = bic_r(v32, v144);
			v146 = any(&v145);
			if v146 {
				'b14: {
					v148 = (fp as u64).wrapping_add(26880);
					i144cdde0eb2c3645(cx, fp.wrapping_add(49152), v145, v96, v113);
					v150 = (fp as u64).wrapping_add(64000);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v110.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = i3da52405010071fc(cx, fp.wrapping_add(49152), v145, v96, v155);
					v157 = if02c3fdb2beef035(cx, fp.wrapping_add(49152), v145, v96, v113);
					v159 = (((v156.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v160 = v156.wrapping_add(536u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					if v146 {
						if ((0u32 < v157)) {
							v164 = 0u32;
							'l15: loop {
								'b25: {
									v166 = 2560u32.wrapping_add(24u32.wrapping_mul(v164));
									v169 = (((v156.wrapping_add(((v166 as u64))) as u64)) as *const u32).read_unaligned();
									v173 = (((v156.wrapping_add(((v166.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v177 = (((v156.wrapping_add(((v166.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v177 == 0u32)) {
										if ((v173 > 0u32)) {
											v206 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v169)) as u64))) as u64)) as *const u32).read_unaligned();
											v210 = (((v156.wrapping_add(((v206.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v211 = (v210 != 0u32);
											if v211 {
												v223 = i3ce3ad7665636a95(cx, fp.wrapping_add(49152), v145, v156, v206);
												v224 = bsl_r(v145, splat(if v223 { u32::MAX } else { 0 }), splat(if v211 { u32::MAX } else { 0 }));
												v214 = v224;
												break 'b25;
											} else {
												v214 = splat(if v211 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v214 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v214 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v217 = v156.wrapping_add(((v166.wrapping_add(8u32) as u64)));
								v218 = v214;
								v219 = bic_r(v145, v218);
								(((v217 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v219, splat(0u32 as u32), splat(1u32 as u32)))[last(&v145)] as u32));
								if v146 {
									v227 = v164.wrapping_add(1u32);
									if v146 {
										if ((v227 < v157)) {
											v164 = v227;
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
					v180 = (fp as u64).wrapping_add(38912);
					v181 = v156.wrapping_add(524u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = v182.wrapping_add(7u32);
					v186 = ((v183 & ((!7u32)))).wrapping_add(0u32);
					v187 = (fp as u64).wrapping_add(39680);
					i0d90277958a2c45f(cx, fp.wrapping_add(49152), v145, v156, v157, v159, v186);
					v189 = (fp as u64).wrapping_add(52224);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 24);
					core::ptr::copy((v187 as u64) as *const u8, (v180 as u64) as *mut u8, 24);
					i2c2502d897310268(cx, fp.wrapping_add(49152), v145, v180);
					if v146 {
						if ((0u32 < v157)) {
							v235 = 0u32;
							'l26: loop {
								'b42: {
									v237 = 2560u32.wrapping_add(24u32.wrapping_mul(v235));
									v240 = v156.wrapping_add(((v237.wrapping_add(8u32) as u64)));
									v241 = (((v240 as u64)) as *const u32).read_unaligned();
									if ((((v241 & 1u32)) != 0u32)) {
										v253 = v156.wrapping_add(((v237 as u64)));
										v254 = (((v253 as u64)) as *const u32).read_unaligned();
										v259 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v254)) as u64))) as u64)) as *const u32).read_unaligned();
										v263 = (((v156.wrapping_add(((v259.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v264 = (((v253 as u64)) as *const u32).read_unaligned();
										v269 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v264)) as u64))) as u64)) as *const u32).read_unaligned();
										v273 = (((v156.wrapping_add(((v269.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v274 = i8aa6ed34b68dd962(cx, fp.wrapping_add(49152), v145, v180, v263, v273, true);
										if v274 {
											v277 = (((v240 as u64)) as *const u32).read_unaligned();
											(((v240 as u64)) as *mut u32).write_unaligned(((v277 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v146 {
									v282 = v235.wrapping_add(1u32);
									if v146 {
										if ((v282 < v157)) {
											v235 = v282;
											continue 'l26;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v146 {
						if ((0u32 < v157)) {
							v290 = 0u32;
							'l43: loop {
								'b57: {
									v292 = 2560u32.wrapping_add(24u32.wrapping_mul(v290));
									v295 = v156.wrapping_add(((v292.wrapping_add(12u32) as u64)));
									v296 = (((v295 as u64)) as *const u32).read_unaligned();
									v297 = (v296 == 0u32);
									if v297 {
										v309 = (((v156.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v311 = bsl_r(v145, splat(if ((v309 > 0u32)) { u32::MAX } else { 0 }), splat(if v297 { u32::MAX } else { 0 }));
										v314 = v311;
										break 'b57;
									} else {
										v314 = splat(if v297 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v315 = v314;
									v316 = and_r(v145, v315);
									v317 = any(&v316);
									if v317 {
										v319 = i424e1c653d1bfb8b(cx, fp.wrapping_add(49152), v316, v180, v290);
										v320 = bsl_r(v316, splat(if v319 { u32::MAX } else { 0 }), v314);
										v323 = v320;
										break 'b70;
									} else {
										v323 = v314;
										break 'b70;
									}
								}
								'b85: {
									v324 = v323;
									v325 = and_r(v145, v324);
									v326 = any(&v325);
									if v326 {
										v330 = v156.wrapping_add(((v292.wrapping_add(8u32) as u64)));
										v331 = (((v330 as u64)) as *const u32).read_unaligned();
										(((v330 as u64)) as *mut u32).write_unaligned(((v331 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v336 = (((v295 as u64)) as *const u32).read_unaligned();
									v337 = (v336 == 0u32);
									if v337 {
										v342 = (((v156.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v344 = bsl_r(v145, splat(if ((v342 > 0u32)) { u32::MAX } else { 0 }), splat(if v337 { u32::MAX } else { 0 }));
										v347 = v344;
										break 'b105;
									} else {
										v347 = splat(if v337 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v348 = v347;
									v349 = and_r(v145, v348);
									v350 = any(&v349);
									if v350 {
										v352 = i1402c72c96a5e30c(cx, fp.wrapping_add(49152), v349, v180, v290);
										v353 = bsl_r(v349, splat(if v352 { u32::MAX } else { 0 }), v347);
										v356 = v353;
										break 'b123;
									} else {
										v356 = v347;
										break 'b123;
									}
								}
								'b141: {
									v357 = v356;
									v358 = and_r(v145, v357);
									v359 = any(&v358);
									if v359 {
										v363 = v156.wrapping_add(((v292.wrapping_add(8u32) as u64)));
										v364 = (((v363 as u64)) as *const u32).read_unaligned();
										(((v363 as u64)) as *mut u32).write_unaligned(((v364 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v146 {
									v369 = v290.wrapping_add(1u32);
									if v146 {
										if ((v369 < v157)) {
											v290 = v369;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v146 {
						if ((0u32 < v157)) {
							v377 = 0u32;
							'l58: loop {
								'b71: {
									v379 = 2560u32.wrapping_add(24u32.wrapping_mul(v377));
									v382 = v156.wrapping_add(((v379.wrapping_add(8u32) as u64)));
									v383 = (((v382 as u64)) as *const u32).read_unaligned();
									if ((((v383 & 8u32)) != 0u32)) {
										(((v156.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v400 = (((v382 as u64)) as *const u32).read_unaligned();
										if ((((v400 & 16u32)) != 0u32)) {
											(((v156.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v146 {
									v410 = v377.wrapping_add(1u32);
									if v146 {
										if ((v410 < v157)) {
											v377 = v410;
											continue 'l58;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b69: {
					i2c2502d897310268(cx, fp.wrapping_add(49152), v145, v180);
					if v146 {
						if ((0u32 < v157)) {
							(v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v430 = 2560u32.wrapping_add(24u32.wrapping_mul(v419));
									v433 = (((base_on(&v418, (v156.wrapping_add(((v430 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v437 = (((base_on(&v418, (v156.wrapping_add(((v430.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v441 = (((base_on(&v418, (v156.wrapping_add(((v430.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v441 != 0u32)) {
										(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
										break 'b88;
									} else {
										v474 = any(&v418);
										if v474 {
											v476 = i61057dfb34fda0ec(cx, fp.wrapping_add(49152), v418, v180, v419);
											if v474 {
												if ((0u32 < v437)) {
													(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v418, 0u32, v420, v421, v422, v423, v424, v425, v426, v427, v428);
													'l118: loop {
														'b142: {
															'b136: {
																v495 = (((base_on(&v479, (v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v433.wrapping_add(v480))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v496 = ib831c29f126a112d(cx, fp.wrapping_add(49152), v479, v156, v495);
																if v476 {
																	if ((v496 == 3u32)) {
																		(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v481, v482, v483, v484, v485, v486, v487, v488, v489);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v520 = any(&v479);
															if v520 {
																'b160: {
																	if ((v496 == 0u32)) {
																		v526 = bsl_r(v479, add_r(v481, splat(1u32 as u32)), v481);
																		(v530, v531, v532, v533, v534, v535, v536, v537) = (v526, v482, v483, v484, v485, v486, v487, v488);
																		break 'b160;
																	} else {
																		if ((v496 == 1u32)) {
																			v541 = bsl_r(v479, add_r(v482, splat(1u32 as u32)), v482);
																			(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v541, v483, v484, v485, v486, v487, v488);
																			break 'b160;
																		} else {
																			if ((v496 == 2u32)) {
																				v546 = bsl_r(v479, add_r(v483, splat(1u32 as u32)), v483);
																				(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v546, v484, v485, v486, v487, v488);
																				break 'b160;
																			} else {
																				if ((v496 == 3u32)) {
																					v551 = bsl_r(v479, add_r(v484, splat(1u32 as u32)), v484);
																					(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v551, v485, v486, v487, v488);
																					break 'b160;
																				} else {
																					if ((v496 == 4u32)) {
																						v556 = bsl_r(v479, add_r(v485, splat(1u32 as u32)), v485);
																						(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v556, v486, v487, v488);
																						break 'b160;
																					} else {
																						if ((v496 == 5u32)) {
																							v561 = bsl_r(v479, add_r(v486, splat(1u32 as u32)), v486);
																							(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v561, v487, v488);
																							break 'b160;
																						} else {
																							if ((v496 == 6u32)) {
																								v566 = bsl_r(v479, add_r(v487, splat(1u32 as u32)), v487);
																								(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v486, v566, v488);
																								break 'b160;
																							} else {
																								v569 = bsl_r(v479, add_r(v488, splat(1u32 as u32)), v488);
																								(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v486, v487, v569);
																								break 'b160;
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v538 = (v496 == 2u32);
																	if v538 {
																		'b185: {
																			v571 = (fp as u64).wrapping_add(49152);
																			core::ptr::copy((v180 as u64) as *const u8, (v571 as u64) as *mut u8, 24);
																			v573 = v495.wrapping_add(48u32);
																			v574 = (((v571 as u64)) as *const u64).read_unaligned();
																			v578 = (((v574.wrapping_add(((v573.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v579 = (((v571 as u64)) as *const u64).read_unaligned();
																			v583 = (((v579.wrapping_add(((v495.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v584 = (v578 == v583);
																			if v584 {
																				v604 = splat(if v584 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v594 = (((v571 as u64)) as *const u64).read_unaligned();
																				v598 = (((v594.wrapping_add(((v573.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v601 = i8aa6ed34b68dd962(cx, fp.wrapping_add(51712), v479, v571, v578, v583, ((((v598 & 255u32)) == 255u32)));
																				v602 = bsl_r(v479, splat(if v601 { u32::MAX } else { 0 }), splat(if v584 { u32::MAX } else { 0 }));
																				v604 = v602;
																				break 'b185;
																			}
																		}
																		v605 = bsl_r(v479, v604, splat(if v538 { u32::MAX } else { 0 }));
																		v587 = v605;
																		break 'b179;
																	} else {
																		v587 = splat(if v538 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v588 = v587;
																v589 = and_r(v479, v588);
																v591 = bsl_r(v589, add_r(v489, splat(1u32 as u32)), v489);
																(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v530, v531, v532, v533, v534, v535, v536, v537, v591);
																break 'b142;
															} else {
																(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v481, v482, v483, v484, v485, v486, v487, v488, v489);
																break 'b142;
															}
														}
														v512 = bic_r(v479, v144);
														v513 = any(&v512);
														if v513 {
															v607 = v480.wrapping_add(1u32);
															if v513 {
																if ((v607 < v437)) {
																	(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v512, v607, v503, v504, v505, v506, v507, v508, v509, v510, v511);
																	continue 'l118;
																} else {
																	(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
																	break 'b88;
																}
															} else {
																(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
																break 'b88;
															}
														} else {
															(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
															break 'b88;
														}
													}
												} else {
													(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
													break 'b88;
												}
											} else {
												(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
												break 'b88;
											}
										} else {
											(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
											break 'b88;
										}
									}
								}
								v470 = bic_r(v418, v144);
								v471 = any(&v470);
								if v471 {
									v615 = v419.wrapping_add(1u32);
									if v471 {
										if ((v615 < v157)) {
											(v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428) = (v470, v615, v461, v462, v463, v464, v465, v466, v467, v468, v469);
											continue 'l74;
										} else {
											(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
											break 'b69;
										}
									} else {
										(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
										break 'b69;
									}
								} else {
									(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
									break 'b69;
								}
							}
						} else {
							(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v453 = bic_r(v145, v144);
				v454 = any(&v453);
				if v454 {
					'b93: {
						v624 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v444));
						v626 = add_r(v624, mul_r(splat(4u32 as u32), v445));
						v628 = add_r(v626, mul_r(splat(4u32 as u32), v446));
						v630 = add_r(v628, mul_r(splat(4u32 as u32), v447));
						v632 = add_r(v630, mul_r(splat(4u32 as u32), v448));
						v634 = add_r(v632, mul_r(splat(4u32 as u32), v449));
						v636 = add_r(v634, mul_r(splat(4u32 as u32), v450));
						if v454 {
							if ((0u32 < v157)) {
								(v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v453, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v658 = 2560u32.wrapping_add(24u32.wrapping_mul(v640));
										v661 = (((base_on(&v639, (v156.wrapping_add(((v658 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v665 = (((base_on(&v639, (v156.wrapping_add(((v658.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v669 = (((base_on(&v639, (v156.wrapping_add(((v658.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v669 != 0u32)) {
											v707 = bsl_r(v639, add_r(v641, splat(1u32 as u32)), v641);
											v708 = i08f5074d942514be(cx, fp.wrapping_add(49152), v639, v96, v153, v640, 0u32);
											v709 = lo::<1, 2>(v708);
											v710 = i08f5074d942514be(cx, fp.wrapping_add(49152), v639, v96, v153, v640, 1u32);
											v711 = lo::<1, 2>(v710);
											v712 = ceq_r(v642, splat(0u32 as u32));
											v714 = orr_r(v712, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v709.0[r]), vreinterpretq_s32_u32(v643.0[r])))));
											v715 = ceq_r(v709, v643);
											v719 = orr_r(v714, and_r(v715, clt_r(v711, v644)));
											v720 = and_r(v639, v719);
											v721 = bsl_r(v720, v709, v643);
											v722 = bsl_r(v720, v711, v644);
											v723 = bsl_r(v720, splat(v669 as u32), v642);
											(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v707, v723, v721, v722, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
											break 'b119;
										} else {
											v725 = any(&v639);
											if v725 {
												v727 = i61057dfb34fda0ec(cx, fp.wrapping_add(49152), v639, v180, v640);
												if v725 {
													if ((0u32 < v665)) {
														(v730, v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v639, 0u32, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
														'l147: loop {
															'b174: {
																'b165: {
																	v744 = v661.wrapping_add(v731);
																	v749 = (((base_on(&v730, (v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v744)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v753 = (((base_on(&v730, (v156.wrapping_add(((v749.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v754 = v749.wrapping_add(48u32);
																	v755 = ib831c29f126a112d(cx, fp.wrapping_add(49152), v730, v156, v749);
																	if v727 {
																		if ((v755 == 3u32)) {
																			(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v782 = any(&v730);
																if v782 {
																	v785 = (v749.wrapping_add(8u32) as u64);
																	v787 = (((v156.wrapping_add(v785) as u64)) as *const u32).read_unaligned();
																	(v790, v791, v792) = (v730, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b198: {
																			v793 = any(&v790);
																			if v793 {
																				'b201: {
																					v821 = (v791 < 8u32);
																					if v821 {
																						v825 = bsl_r(v790, ceq_r(v792, splat(4294967295u32 as u32)), splat(if v821 { u32::MAX } else { 0 }));
																						v828 = v825;
																						break 'b201;
																					} else {
																						v828 = splat(if v821 { u32::MAX } else { 0 });
																						break 'b201;
																					}
																				}
																				v829 = v828;
																				v830 = and_r(v790, v829);
																				v831 = any(&v830);
																				if v831 {
																					'b217: {
																						if ((v787 != 0u32)) {
																							v841 = (((v156.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v791))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v841 == v787)) {
																								v845 = bsl_r(v830, splat(v791 as u32), v792);
																								v848 = v845;
																								break 'b217;
																							} else {
																								v848 = v792;
																								break 'b217;
																							}
																						} else {
																							v848 = v792;
																							break 'b217;
																						}
																					}
																					v849 = bic_r(v830, v144);
																					v850 = any(&v849);
																					if v850 {
																						v852 = v791.wrapping_add(1u32);
																						(v790, v791, v792) = (v849, v852, v848);
																						continue 'l184;
																					} else {
																						v795 = v848;
																						break 'b198;
																					}
																				} else {
																					v795 = v792;
																					break 'b198;
																				}
																			} else {
																				v795 = v792;
																				break 'b198;
																			}
																		}
																		'b206: {
																			v796 = bic_r(v730, v144);
																			if any(&v796) { (((v156.wrapping_add(((v749.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v795)[last(&v796)] as u32)); }
																			v801 = ceq_r(v795, splat(4294967295u32 as u32));
																			v802 = (v755 == 0u32);
																			v804 = and_r(v801, splat(if v802 { u32::MAX } else { 0 }));
																			v805 = and_r(v796, v804);
																			v807 = bsl_r(v805, add_r(v732, splat(1u32 as u32)), v732);
																			v810 = v156.wrapping_add(((v749.wrapping_add(28u32) as u64)));
																			v811 = (((base_on(&v796, (v810 as u64)) as u64)) as *const u32).read_unaligned();
																			v813 = cgt_r(splat(v811 as u32), v733);
																			v814 = and_r(v796, v813);
																			v815 = (((base_on(&v814, (v810 as u64)) as u64)) as *const u32).read_unaligned();
																			v816 = bsl_r(v814, splat(v815 as u32), v733);
																			v817 = ib66b28ff471ff25e(cx, fp.wrapping_add(49152), v796, v156, v749);
																			v819 = bsl_r(v796, add_r(v734, splat(v817 as u32)), v734);
																			if v802 {
																				v856 = bsl_r(v796, add_r(v735, splat(1u32 as u32)), v735);
																				v858 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v735));
																				{ let i = words1(v858); stj_u32(v796, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v856, v736, v737, v738, v739, v740, v741, v742, v743);
																				break 'b206;
																			} else {
																				if ((v755 == 1u32)) {
																					v877 = bsl_r(v796, add_r(v736, splat(1u32 as u32)), v736);
																					v879 = add_r(v624, mul_r(splat(4u32 as u32), v736));
																					{ let i = words1(v879); stj_u32(v796, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v877, v737, v738, v739, v740, v741, v742, v743);
																					break 'b206;
																				} else {
																					'b223: {
																						v884 = (v755 == 2u32);
																						if v884 {
																							'b229: {
																								v886 = (fp as u64).wrapping_add(49152);
																								if any(&v796) { core::ptr::copy((v180 as u64) as *const u8, (v886 as u64) as *mut u8, 24); }
																								v888 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																								v892 = (((base_on(&v796, (v888.wrapping_add(((v754.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v893 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																								v895 = (((base_on(&v796, (v893.wrapping_add(v785) as u64)) as u64)) as *const u32).read_unaligned();
																								v896 = (v892 == v895);
																								if v896 {
																									v916 = splat(if v896 { u32::MAX } else { 0 });
																									break 'b229;
																								} else {
																									v906 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																									v910 = (((base_on(&v796, (v906.wrapping_add(((v754.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																									v913 = i8aa6ed34b68dd962(cx, fp.wrapping_add(51712), v796, v886, v892, v895, ((((v910 & 255u32)) == 255u32)));
																									v914 = bsl_r(v796, splat(if v913 { u32::MAX } else { 0 }), splat(if v896 { u32::MAX } else { 0 }));
																									v916 = v914;
																									break 'b229;
																								}
																							}
																							v917 = bsl_r(v796, v916, splat(if v884 { u32::MAX } else { 0 }));
																							v899 = v917;
																							break 'b223;
																						} else {
																							v899 = splat(if v884 { u32::MAX } else { 0 });
																							break 'b223;
																						}
																					}
																					'b237: {
																						v900 = v899;
																						v901 = and_r(v796, v900);
																						v902 = bic_r(v796, v900);
																						v903 = any(&v901);
																						if v903 {
																							v920 = bsl_r(v901, add_r(v737, splat(1u32 as u32)), v737);
																							v922 = add_r(v626, mul_r(splat(4u32 as u32), v737));
																							{ let i = words1(v922); stj_u32(v901, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v928 = v920;
																							break 'b237;
																						} else {
																							v928 = v737;
																							break 'b237;
																						}
																					}
																					v929 = any(&v902);
																					if v929 {
																						if v884 {
																							v934 = bsl_r(v902, add_r(v738, splat(1u32 as u32)), v738);
																							v936 = add_r(v626, mul_r(splat(4u32 as u32), v738));
																							{ let i = words1(v936); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v934, v739, v740, v741, v742, v743);
																							break 'b206;
																						} else {
																							if ((v755 == 3u32)) {
																								v944 = bsl_r(v902, add_r(v739, splat(1u32 as u32)), v739);
																								v946 = add_r(v628, mul_r(splat(4u32 as u32), v739));
																								{ let i = words1(v946); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v944, v740, v741, v742, v743);
																								break 'b206;
																							} else {
																								if ((v755 == 4u32)) {
																									v954 = bsl_r(v902, add_r(v740, splat(1u32 as u32)), v740);
																									v956 = add_r(v630, mul_r(splat(4u32 as u32), v740));
																									{ let i = words1(v956); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v954, v741, v742, v743);
																									break 'b206;
																								} else {
																									if ((v755 == 5u32)) {
																										v964 = bsl_r(v902, add_r(v741, splat(1u32 as u32)), v741);
																										v966 = add_r(v632, mul_r(splat(4u32 as u32), v741));
																										{ let i = words1(v966); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v964, v742, v743);
																										break 'b206;
																									} else {
																										if ((v755 == 6u32)) {
																											v974 = bsl_r(v902, add_r(v742, splat(1u32 as u32)), v742);
																											v976 = add_r(v634, mul_r(splat(4u32 as u32), v742));
																											{ let i = words1(v976); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v974, v743);
																											break 'b206;
																										} else {
																											v982 = bsl_r(v902, add_r(v743, splat(1u32 as u32)), v743);
																											v984 = add_r(v636, mul_r(splat(4u32 as u32), v743));
																											{ let i = words1(v984); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v742, v982);
																											break 'b206;
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v742, v743);
																						break 'b206;
																					}
																				}
																			}
																		}
																		'b220: {
																			v874 = any(&v796);
																			if v874 {
																				if ((0u32 < v753)) {
																					(v989, v990) = (splat(v754 as u32), 0u32);
																					'l226: loop {
																						v991 = add_r(v989, splat(8u32 as u32));
																						v994 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v796, v991), 1);
																						v999 = bsl_r(v796, add_r(v989, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v994)))), v989);
																						if v874 {
																							v1009 = v990.wrapping_add(1u32);
																							if v874 {
																								if ((v1009 < v753)) {
																									(v989, v990) = (v999, v1009);
																									continue 'l226;
																								} else {
																									v1001 = v999;
																									break 'b220;
																								}
																							} else {
																								v1001 = v999;
																								break 'b220;
																							}
																						} else {
																							v1001 = v999;
																							break 'b220;
																						}
																					}
																				} else {
																					v1001 = splat(v754 as u32);
																					break 'b220;
																				}
																			} else {
																				v1001 = splat(v754 as u32);
																				break 'b220;
																			}
																		}
																		'b240: {
																			'b236: {
																				if ((v755 < 4u32)) {
																					if v727 {
																						break 'b240;
																					} else {
																						break 'b236;
																					}
																				} else {
																					break 'b236;
																				}
																			}
																			if ((v755 >= 4u32)) {
																				v1030 = i96b0b0e95cede7b2(cx, fp.wrapping_add(49152), v796, v156, v749);
																				if v1030 {
																					break 'b240;
																				} else {
																					(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																					break 'b174;
																				}
																			} else {
																				(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																				break 'b174;
																			}
																		}
																		v1017 = add_r(v1001, splat(12u32 as u32));
																		v1019 = add64(splat64(v156 as u64), cat_w(v1017, R([vdupq_n_u32(0); 1])));
																		v1020 = ld_u32(base_on(&v796, 0u64.wrapping_add((v156 as u64))), ix_on(v796, v1017), 1);
																		{ let i = words1(v1017); stj_u32(v796, orr_r(v1020, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																		break 'b174;
																	}
																} else {
																	(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																	break 'b174;
																}
															}
															v774 = bic_r(v730, v144);
															v775 = any(&v774);
															if v775 {
																v1035 = v731.wrapping_add(1u32);
																if v775 {
																	if ((v1035 < v665)) {
																		(v730, v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v774, v1035, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																		continue 'l147;
																	} else {
																		(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																		break 'b119;
																	}
																} else {
																	(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																	break 'b119;
																}
															} else {
																(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																break 'b119;
															}
														}
													} else {
														(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
														break 'b119;
													}
												} else {
													(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
													break 'b119;
												}
											} else {
												(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
												break 'b119;
											}
										}
									}
									v703 = bic_r(v639, v144);
									v704 = any(&v703);
									if v704 {
										v1043 = v640.wrapping_add(1u32);
										if v704 {
											if ((v1043 < v157)) {
												(v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v703, v1043, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702);
												continue 'l102;
											} else {
												(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
												break 'b93;
											}
										} else {
											(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
											break 'b93;
										}
									} else {
										(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
										break 'b93;
									}
								}
							} else {
								(v672, v673, v674, v675, v676, v677, v678) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v672, v673, v674, v675, v676, v677, v678) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v679 = bic_r(v453, v144);
					v680 = any(&v679);
					if v680 {
						'b122: {
							v1051 = v156.wrapping_add(508u64);
							v1052 = i2959ce477751cc8b(cx, fp.wrapping_add(49152), v679, v156, v157, true, v180);
							(((v1051 as u64)) as *mut u32).write_unaligned((words1(v1052)[last(&v679)] as u32));
							(((v156.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v672)[last(&v679)] as u32));
							(((v156.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v673)[last(&v679)] as u32));
							(((v156.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v444)[last(&v679)] as u32));
							(((v160 as u64)) as *mut u32).write_unaligned(v161);
							(((v156.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words1(v445)[last(&v679)] as u32));
							(((v156.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words1(v624)[last(&v679)] as u32));
							(((v156.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words1(v446)[last(&v679)] as u32));
							(((v156.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words1(v626)[last(&v679)] as u32));
							(((v156.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words1(v447)[last(&v679)] as u32));
							(((v156.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words1(v628)[last(&v679)] as u32));
							(((v156.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v674)[last(&v679)] as u32));
							(((v156.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words1(v451)[last(&v679)] as u32));
							(((v156.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words1(v675)[last(&v679)] as u32));
							v1079 = v156.wrapping_add(576u64);
							(((v1079 as u64)) as *mut u32).write_unaligned((words1(add_r(v448, v449))[last(&v679)] as u32));
							(((v156.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words1(v630)[last(&v679)] as u32));
							v1084 = v156.wrapping_add(592u64);
							(((v1084 as u64)) as *mut u32).write_unaligned((words1(add_r(v450, v452))[last(&v679)] as u32));
							(((v156.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words1(v634)[last(&v679)] as u32));
							v1090 = cne_r(v676, splat(0u32 as u32));
							v1091 = and_r(v679, v1090);
							v1092 = any(&v1091);
							if v1092 {
								(((v156.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v676)[last(&v1091)] as u32));
								(((v156.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words1(v677)[last(&v1091)] as i32));
								(((v156.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v678)[last(&v1091)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1103 = v121.wrapping_add(412u64);
						v1104 = (((v181 as u64)) as *const u32).read_unaligned();
						(((v1103 as u64)) as *mut u32).write_unaligned(v1104.wrapping_sub(320u32));
						v1108 = cne_r(v672, splat(0u32 as u32));
						v1109 = and_r(v679, v1108);
						v1110 = any(&v1109);
						if v1110 {
							(((v122 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v676))[last(&v1109)] as u32));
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
}

/// `ch_record_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd024a6a675bde68(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: R<1>;
	let mut v40: u32;
	'b4: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		if ((0u32 < a2)) {
			(v13, v14, v15, v16) = (v0, 0u32, splat(v9 as u32), v6);
			'l3: loop {
				v18 = a1.wrapping_add(168u32.wrapping_mul(v14));
				v22 = (((base_on(&v13, (a0.wrapping_add(((v18.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v26 = eq64(splat64(((((v22 as i32)) as i64)) as u64), a3);
				v27 = and_r(v13, v26);
				v28 = bsl_r(v27, splat(v18 as u32), v15);
				v29 = orr_r(v16, v27);
				v30 = bic_r(v13, v29);
				v31 = any(&v30);
				if v31 {
					v40 = v14.wrapping_add(1u32);
					if v31 {
						if ((v40 < a2)) {
							(v13, v14, v15, v16) = (v30, v40, v28, v29);
							continue 'l3;
						} else {
							(v33, v34) = (v29, v28);
							break 'b4;
						}
					} else {
						(v33, v34) = (v29, v28);
						break 'b4;
					}
				} else {
					(v33, v34) = (v29, v28);
					break 'b4;
				}
			}
		} else {
			(v33, v34) = (v6, splat(v9 as u32));
			break 'b4;
		}
	}
	v35 = bic_r(v0, v33);
	return bsl_r(v35, splat(4294967295u32 as u32), v34);
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd24a614ede79e5d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v7: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<2>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(37376), v7);
	v59 = (fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(37376), v7, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(37376), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v7, v103);
			v105 = bic_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 176);
					v109 = fla((fp as u64).wrapping_add(25600), 176);
					i90b7576a0bb9576f(cx, fp.wrapping_add(37376), v105, v56, v70, v73);
					v111 = fla((fp as u64).wrapping_add(50176), 176);
					cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(50176), &v105, 176);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(25600), &v105, 176);
					v114 = (fp as u64).wrapping_add(31232);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v117 = i3da52405010071fc(cx, fp.wrapping_add(37376), v105, v56, v116);
					v118 = (fp as u64).wrapping_add(37632);
					core::ptr::write_bytes((v118 as u64) as *mut u8, 0, 16);
					(((v118 as u64)) as *mut u64).write_unaligned(v117);
					v121 = (fp as u64).wrapping_add(37640);
					v123 = (((v117.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v121 as u64)) as *mut u32).write_unaligned(v123);
					v125 = (fp as u64).wrapping_add(38400);
					core::ptr::copy((v118 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
					v127 = (fp as u64).wrapping_add(31744);
					core::ptr::copy((v125 as u64) as *const u8, (v127 as u64) as *mut u8, 16);
					core::ptr::copy((v127 as u64) as *const u8, (v114 as u64) as *mut u8, 16);
					v130 = fla((fp as u64).wrapping_add(32256), 56);
					v131 = fla((fp as u64).wrapping_add(34048), 56);
					ic254c6724a983092(cx, fp.wrapping_add(37376), v105, v108, v96);
					v133 = fla((fp as u64).wrapping_add(40960), 56);
					cpyb((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(40960), &v105, 56);
					v135 = add64(v130, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(32256).wrapping_add(0u64), iota(0), 56), at((fp as u64).wrapping_add(34048).wrapping_add(0u64), iota(0), 56), &v105, 24);
					v138 = add64(v130, splat64(24u64 as u64));
					cpy(at((fp as u64).wrapping_add(32256).wrapping_add(24u64), iota(0), 56), at((fp as u64).wrapping_add(34048).wrapping_add(24u64), iota(0), 56), &v105, 24);
					v142 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(48u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v144 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(49u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v146 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(50u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v147 = v142;
					v148 = and_r(v105, v147);
					v149 = any(&v148);
					if v149 {
						v152 = i504f24f99af524be(cx, fp.wrapping_add(37376), v148, v130);
						v153 = i57b0f039eec074bb(cx, fp.wrapping_add(37376), v148, splat64(v114 as u64), v130, v152);
						v154 = bsl_r(v148, v153, splat(0u32 as u32));
						v156 = ceq_r(v154, splat(4294967295u32 as u32));
						v157 = and_r(v148, v156);
						v158 = v144;
						v159 = bic_r(v157, v158);
						v161 = bsl_r(v157, bsl_r(v159, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v154);
						v164 = v161;
						break 'b12;
					} else {
						v164 = splat(0u32 as u32);
						break 'b12;
					}
				}
				'b15: {
					v165 = v146;
					v166 = and_r(v105, v165);
					v167 = any(&v166);
					if v167 {
						v169 = i504f24f99af524be(cx, fp.wrapping_add(37376), v166, v138);
						v170 = i57b0f039eec074bb(cx, fp.wrapping_add(37376), v166, splat64(v114 as u64), v138, v169);
						v171 = bsl_r(v166, v170, splat(0u32 as u32));
						v173 = ceq_r(v171, splat(4294967295u32 as u32));
						v174 = and_r(v166, v173);
						v175 = bsl_r(v174, splat(4294967295u32 as u32), v171);
						v178 = v175;
						break 'b15;
					} else {
						v178 = splat(0u32 as u32);
						break 'b15;
					}
				}
				v180 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v181 = i3da52405010071fc(cx, fp.wrapping_add(37376), v105, v56, v180);
				v183 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v96));
				v184 = cat_w(v183, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v183); stj_u32(v105, v164, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				{ let i = words1(v183); stj_u32(v105, v178, |j| ((0u64.wrapping_add(4u64).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd717be49adcad80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u8 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifde706ac6b9ed99c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(38912), v5);
	v54 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = fla((fp as u64).wrapping_add(26880), 216);
				i6a5ae260fc68c8cd(cx, fp.wrapping_add(38912), v100, v51, v65, v68, false);
				v106 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v100, 216);
				v110 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = i3da52405010071fc(cx, fp.wrapping_add(38912), v100, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				i111923976bd307b7(cx, fp.wrapping_add(38912), v100, v113, v110);
				v116 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v100, 64);
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v123 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = i3da52405010071fc(cx, fp.wrapping_add(38912), v100, v51, v124);
				v126 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v100) as u64 * 64)) as *const u32).read_unaligned();
				iaa34f110c2937702(cx, fp.wrapping_add(38912), v100, v103, v119, 12u32, v119, v126, v123, v110, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdfa0ee30cb0ec0b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ib991eba0cd0e3123(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdfedabb3051976c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ic4d1f821c5fd73ea(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea2a16ec9fa8ac5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v63: R<1>;
	let mut v54: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v2)] as u32));
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words1(mul_r(v44, a4))[last(&v2)] as u32));
	if ((a5 != 4294967295u32)) {
		(((a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(a5))) as u64))) as u64)) as *mut u32).write_unaligned((words1(a6)[last(&v2)] as u32));
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifede8b302978b9e5(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ibfecd3dd45f19f95(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff00219c25d269ef(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i865b6119e1ce673e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff2a3ff5b6090563(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i3da52405010071fc(cx, fp.wrapping_add(8704), v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i3da52405010071fc(cx, fp.wrapping_add(8704), v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff3ca33066b6ac3f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v14 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32_o(add64(a2, splat64(24u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = i0e0916cb3a066627(cx, fp.wrapping_add(17408), v1, a1, v14, v22, a3);
		sta_u64_o(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 1]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff7d78f6be3c525e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i3d87b239a385884f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff7e16512e52f30a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v23: u64;
	let mut v28: u32;
	let mut v29: i64;
	let mut v35: i64;
	let mut v32: u64;
	let mut v33: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0u32)) {
			v23 = a0.wrapping_add(32u64);
			v28 = (((v15.wrapping_add(((v17.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = idf6d3737e28f6352(cx, fp.wrapping_add(9216), v0, v23, v28, a2);
			v35 = v29;
			break 'b3;
		} else {
			v32 = ifaf3a5e162e7612c(cx, fp.wrapping_add(10752), v0, v18, v20.wrapping_add(40u32), a1, a2);
			v33 = (v32 as i64);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `chains_aggs`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff9a430afcb6c1ee(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i45dd20906b998ccc(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb6e401fef77dfe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: u32;
	let mut v44: i64;
	let mut v48: i64;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: i64;
	let mut v71: u32;
	let mut v73: i64;
	let mut v83: i64;
	let mut v92: u32;
	let mut v93: i64;
	'b3: {
		v0 = k;
		v20 = (((a1 as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v20 == 0u32)) {
			v44 = iff7e16512e52f30a(cx, fp.wrapping_add(13312), v0, a0, v22.wrapping_add(a2), v24);
			v48 = v44;
			break 'b3;
		} else {
			if ((v20 == 1u32)) {
				v57 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
				v58 = v57.checked_rem(v34).unwrap_or(0);
				v59 = ibd49fffc166f3d3b(cx, fp.wrapping_add(13312), v0, v36, v26);
				v60 = iff7e16512e52f30a(cx, fp.wrapping_add(13312), v0, a0, v58, v59);
				v48 = v60;
				break 'b3;
			} else {
				if ((v20 == 2u32)) {
					v71 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
					v73 = (v71.checked_rem(v34).unwrap_or(0) as i64);
					v48 = v73;
					break 'b3;
				} else {
					if ((v20 == 3u32)) {
						v83 = (((v28.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v26.wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v48 = v83;
						break 'b3;
					} else {
						v92 = (((v28.wrapping_add(((v40.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(v34.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v93 = (v92 as i64);
						v48 = v93;
						break 'b3;
					}
				}
			}
		}
	}
	return v48;
}

