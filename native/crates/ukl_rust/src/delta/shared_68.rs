//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_scan_items`'s chunk of every lane.
pub(super) unsafe fn ida1594bd50e7ac27(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i87ed352a253f1713(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `made_text`, called.
pub(super) unsafe extern "C" fn ida6f79aeeeb37940(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v43: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	'b3: {
		v3 = k;
		v14 = 384u32.wrapping_add(16u32.wrapping_mul(a2));
		v18 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v14.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v43 = false;
			break 'b3;
		} else {
			v26 = 328u32.wrapping_add(v18);
			v27 = v26.wrapping_add(v22);
			v28 = (fp as u64).wrapping_add(3840);
			core::ptr::write_bytes((v28 as u64) as *mut u8, 0, 24);
			(((v28 as u64)) as *mut u64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(3848);
			(((v31 as u64)) as *mut u32).write_unaligned(v26);
			v33 = (fp as u64).wrapping_add(3852);
			(((v33 as u64)) as *mut u32).write_unaligned(v27);
			v35 = (fp as u64).wrapping_add(3856);
			(((v35 as u64)) as *mut u8).write_unaligned((false as u8));
			v37 = (fp as u64).wrapping_add(4608);
			core::ptr::copy((v28 as u64) as *const u8, (v37 as u64) as *mut u8, 24);
			v39 = (fp as u64).wrapping_add(1792);
			core::ptr::copy((v37 as u64) as *const u8, (v39 as u64) as *mut u8, 24);
			core::ptr::copy((v39 as u64) as *const u8, (a3 as u64) as *mut u8, 24);
			v43 = true;
			break 'b3;
		}
	}
	return v43;
}

/// `wv_xwalk`, called.
pub(super) unsafe extern "C" fn ida8d93f67b2c47d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: bool, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v403: R<4>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v412: R<2>;
	let mut v413: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v421: bool;
	let mut v480: R<4>;
	let mut v482: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v500: R<4>;
	let mut v501: R<2>;
	let mut v507: R<2>;
	let mut v508: R<4>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v436: R<4>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v521: R<4>;
	let mut v522: u64;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v529: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v444: R<2>;
	let mut v551: R<4>;
	let mut v555: R<4>;
	let mut v530: R<4>;
	let mut v532: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v227: R<4>;
	let mut v231: R<4>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v456: R<4>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: u64;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v243: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v588: R<4>;
	let mut v592: R<4>;
	let mut v654: R<4>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v477: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v665: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v603: bool;
	let mut v668: R<4>;
	let mut v669: u64;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v666: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v267: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v677: R<4>;
	let mut v681: R<4>;
	let mut v693: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: bool;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v284: R<4>;
	let mut v285: u64;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v282: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v297: R<4>;
	let mut v301: R<4>;
	let mut v294: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v714: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v351: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v723: R<4>;
	let mut v724: u64;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v731: R<2>;
	let mut v801: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v651: R<2>;
	let mut v738: R<4>;
	let mut v742: R<4>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: bool;
	let mut v808: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v750: R<2>;
	let mut v753: R<2>;
	let mut v816: R<4>;
	let mut v817: u64;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: bool;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v825: R<4>;
	let mut v829: R<4>;
	let mut v837: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v758: R<2>;
	let mut v760: R<2>;
	let mut v763: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v852: bool;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: bool;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v1000: R<2>;
	let mut v1001: u32;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v864: R<4>;
	let mut v865: R<4>;
	let mut v866: u64;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v1005: bool;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v874: R<4>;
	let mut v878: R<4>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v784: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v887: R<2>;
	let mut v888: u32;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v892: bool;
	let mut v1026: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: bool;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v1035: R<4>;
	let mut v1036: u64;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: bool;
	let mut v1043: R<2>;
	let mut v913: R<2>;
	let mut v1050: R<4>;
	let mut v1054: R<4>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: bool;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: bool;
	let mut v1067: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v931: R<2>;
	let mut v1072: R<4>;
	let mut v1073: u64;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: bool;
	let mut v1080: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: bool;
	let mut v936: R<4>;
	let mut v937: u64;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v944: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v1084: R<4>;
	let mut v1088: R<4>;
	let mut v1081: R<2>;
	let mut v1094: R<2>;
	let mut v1096: R<2>;
	let mut v1099: R<2>;
	let mut v949: R<4>;
	let mut v953: R<4>;
	let mut v946: R<2>;
	let mut v959: R<2>;
	let mut v961: R<2>;
	let mut v964: R<2>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v1104: R<2>;
	let mut v1106: R<2>;
	let mut v1109: R<2>;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v974: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: bool;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v988: R<2>;
	let mut v989: bool;
	let mut v1130: u32;
	let mut v995: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32_o(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v51 = id283bf94ed8b0df3(cx, fp.wrapping_add(37376), v3[0], v3[1], v44[0], v44[1], v44[2], v44[3], v50[0], v50[1]);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v66 = lda_u32_o(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32_o(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32_o(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32_o(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v95 = i78b99ea166ba1bf6(cx, fp.wrapping_add(37376), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], v79[0], v79[1], v93[0], v93[1]);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = ie67e4187c760d161(cx, fp.wrapping_add(37376), v71[0], v71[1], v96[0], v96[1], v96[2], v96[3], v97[0], v97[1], v97[2], v97[3], v51[0], v51[1]);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = { let c0: R<2> = splat(0u32 as u32); i5b817adc7eb15b53(cx, fp.wrapping_add(37376), v113[0], v113[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v98[0], v98[1], a2, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v14 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32_o(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32_o(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v120);
							v145 = ceq_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v136, v145);
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b33: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = v145;
										v162 = bic_r(v156, v161);
										v163 = any(&v162);
										if v163 {
											'b47: {
												v180 = fla((fp as u64).wrapping_add(43264), 80);
												v181 = (l64(a0)[first(&v162) & 7] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													ib0ec11232fe36986(cx, fp.wrapping_add(46592), v162[0], v162[1], a0[0], a0[1], a0[2], a0[3], v144[0], v144[1]);
													v189 = fla((fp as u64).wrapping_add(55296), 80);
													cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												} else {
													icf939e100a32448a(cx, fp.wrapping_add(46592), v162[0], v162[1], v181, v144[0], v144[1]);
													v193 = fla((fp as u64).wrapping_add(55296), 80);
													cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												}
											}
											v197 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v198 = bsl_r(v162, v197, splat(0u32 as u32));
											v166 = v198;
											break 'b33;
										} else {
											v166 = splat(0u32 as u32);
											break 'b33;
										}
									} else {
										v166 = splat(v14 as u32);
										break 'b33;
									}
								}
								'b48: {
									v167 = bsl_r(v157, splat(0u32 as u32), v166);
									v168 = lda_u64(v43, v151);
									v169 = ie67e4187c760d161(cx, fp.wrapping_add(37376), v151[0], v151[1], v168[0], v168[1], v168[2], v168[3], v97[0], v97[1], v97[2], v97[3], v51[0], v51[1]);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32_o(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32_o(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32_o(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v177);
										v214 = bsl_r(v177, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
										v217 = v214;
										break 'b48;
									} else {
										v217 = v175;
										break 'b48;
									}
								}
								'b60: {
									v218 = fla((fp as u64).wrapping_add(12544), 368);
									v219 = fla((fp as u64).wrapping_add(24320), 368);
									v220 = (l64(a0)[first(&v151) & 7] as u64);
									v222 = eq64(a0, splat64(v220 as u64));
									v223 = bic_r(v151, v222);
									v224 = any(&v223);
									if v224 {
										i091b3f983e6fdd69(cx, fp.wrapping_add(37376), v151[0], v151[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v95[0], v95[1]);
										v227 = fla((fp as u64).wrapping_add(72192), 368);
										cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									} else {
										ib34833f9475a9f3b(cx, fp.wrapping_add(37376), v151[0], v151[1], v220, a1[0], a1[1], v51[0], v51[1], v95[0], v95[1]);
										v231 = fla((fp as u64).wrapping_add(72192), 368);
										cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									}
								}
								cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v151, 368);
								i6ddc4acf246c580d(cx, fp.wrapping_add(37376), v151[0], v151[1], a0[0], a0[1], a0[2], a0[3], v218[0], v218[1], v218[2], v218[3], v51[0], v51[1], v169[0], v169[1]);
								v236 = i2d6f0d54302efa84(cx, fp.wrapping_add(37376), v151[0], v151[1], v218[0], v218[1], v218[2], v218[3]);
								(v238, v239, v240, v241, v242) = (v151, v236, v150, splat(0u32 as u32), v149);
								'l66: loop {
									'b83: {
										v243 = any(&v238);
										if v243 {
											v252 = cne_r(v239, splat(4294967295u32 as u32));
											v253 = and_r(v238, v252);
											v254 = any(&v253);
											if v254 {
												'b99: {
													v257 = and_r(v253, v155);
													v258 = any(&v257);
													if v258 {
														'b110: {
															v261 = cge_r(v239, v167);
															v262 = v261;
															v263 = bic_r(v257, v262);
															v264 = any(&v263);
															if v264 {
																'b121: {
																	v274 = ib06a2937320f98ce(cx, fp.wrapping_add(47104), v263[0], v263[1], a0[0], a0[1], a0[2], a0[3], v144[0], v144[1], v239[0], v239[1]);
																	v275 = cne_r(v274, splat(4294967295u32 as u32));
																	v276 = v275;
																	v277 = and_r(v263, v276);
																	v278 = any(&v277);
																	if v278 {
																		'b130: {
																			v284 = fla((fp as u64).wrapping_add(43776), 80);
																			v285 = (l64(a0)[first(&v277) & 7] as u64);
																			v287 = eq64(a0, splat64(v285 as u64));
																			v288 = bic_r(v277, v287);
																			v289 = any(&v288);
																			if v289 {
																				ib0ec11232fe36986(cx, fp.wrapping_add(47104), v277[0], v277[1], a0[0], a0[1], a0[2], a0[3], v274[0], v274[1]);
																				v297 = fla((fp as u64).wrapping_add(55808), 80);
																				cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v277, 80);
																				break 'b130;
																			} else {
																				icf939e100a32448a(cx, fp.wrapping_add(47104), v277[0], v277[1], v285, v274[0], v274[1]);
																				v301 = fla((fp as u64).wrapping_add(55808), 80);
																				cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v277, 80);
																				break 'b130;
																			}
																		}
																		v304 = ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v277[0], v277[1], a0[0], a0[1], a0[2], a0[3], v144[0], v144[1], v274[0], v274[1], v284[0], v284[1], v284[2], v284[3], v239[0], v239[1]);
																		v305 = bsl_r(v277, v304, v275);
																		v292 = v305;
																		break 'b121;
																	} else {
																		v292 = v275;
																		break 'b121;
																	}
																}
																v294 = bsl_r(v263, ceq_r(v292, R([vdupq_n_u32(0); 2])), v261);
																v281 = v294;
																break 'b110;
															} else {
																v281 = v261;
																break 'b110;
															}
														}
														v282 = bsl_r(v257, v281, v136);
														v267 = v282;
														break 'b99;
													} else {
														v267 = v136;
														break 'b99;
													}
												}
												'b124: {
													v268 = v267;
													v269 = and_r(v253, v268);
													v270 = bic_r(v253, v269);
													v271 = bic_r(v270, v240);
													v272 = any(&v271);
													if v272 {
														v307 = ide20a11a8dcca45e(cx, fp.wrapping_add(37376), v271[0], v271[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v95[0], v95[1], v239[0], v239[1]);
														v309 = ceq_r(v307, R([vdupq_n_u32(0); 2]));
														v310 = and_r(v271, v309);
														v311 = orr_r(v269, v310);
														v312 = bic_r(v271, v311);
														v313 = bic_r(v312, v240);
														v314 = any(&v313);
														if v314 {
															'b140: {
																v323 = cne_r(v169, splat(4294967295u32 as u32));
																v324 = v323;
																v325 = and_r(v313, v324);
																v326 = any(&v325);
																if v326 {
																	v329 = lda_u64(v43, v325);
																	v330 = if11195174253eba1(cx, fp.wrapping_add(37376), v325[0], v325[1], a0[0], a0[1], a0[2], a0[3], v329[0], v329[1], v329[2], v329[3], v97[0], v97[1], v97[2], v97[3], v51[0], v51[1], v169[0], v169[1], v95[0], v95[1], v239[0], v239[1], v217[0], v217[1]);
																	v332 = bsl_r(v325, ceq_r(v330, R([vdupq_n_u32(0); 2])), v323);
																	v335 = v332;
																	break 'b140;
																} else {
																	v335 = v323;
																	break 'b140;
																}
															}
															v336 = v335;
															v337 = and_r(v313, v336);
															v338 = orr_r(v311, v337);
															v339 = bic_r(v313, v338);
															v340 = bic_r(v339, v240);
															v341 = any(&v340);
															if v341 {
																v343 = { let c0: R<2> = splat((1i64 as i32) as u32); i08d013dcdaf3bfaa(cx, fp.wrapping_add(37376), v340[0], v340[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v239[0], v239[1], c0[0], c0[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v241[0], v241[1]) };
																v344 = bsl_r(v340, v343, v241);
																if a2 {
																	v347 = bsl_r(v340, v343, v242);
																	v348 = orr_r(v240, v340);
																	(v317, v318, v319) = (v348, v344, v347);
																	break 'b124;
																} else {
																	(v317, v318, v319) = (v240, v344, v242);
																	break 'b124;
																}
															} else {
																(v317, v318, v319) = (v240, v241, v242);
																break 'b124;
															}
														} else {
															(v317, v318, v319) = (v240, v241, v242);
															break 'b124;
														}
													} else {
														(v317, v318, v319) = (v240, v241, v242);
														break 'b124;
													}
												}
												v320 = bic_r(v253, v317);
												v321 = any(&v320);
												if v321 {
													v351 = i2d6f0d54302efa84(cx, fp.wrapping_add(37376), v320[0], v320[1], v218[0], v218[1], v218[2], v218[3]);
													(v238, v239, v240, v241, v242) = (v320, v351, v317, v318, v319);
													continue 'l66;
												} else {
													(v245, v246, v247) = (v317, v318, v319);
													break 'b83;
												}
											} else {
												(v245, v246, v247) = (v240, v241, v242);
												break 'b83;
											}
										} else {
											(v245, v246, v247) = (v240, v241, v242);
											break 'b83;
										}
									}
									v248 = bic_r(v151, v245);
									v249 = any(&v248);
									if v249 {
										'b113: {
											v355 = cne_r(v169, splat(4294967295u32 as u32));
											v356 = and_r(v248, v355);
											v357 = bic_r(v248, v355);
											v358 = any(&v356);
											if v358 {
												v361 = i5b817adc7eb15b53(cx, fp.wrapping_add(37376), v356[0], v356[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v169[0], v169[1], a2, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v246[0], v246[1]);
												v364 = v361;
												break 'b113;
											} else {
												v364 = splat(v14 as u32);
												break 'b113;
											}
										}
										v366 = bsl_r(v248, bsl_r(v357, v246, v364), v247);
										v367 = orr_r(v245, v248);
										(v105, v106, v107) = (v367, v366, v246);
										break 'b10;
									} else {
										(v105, v106, v107) = (v245, v247, v246);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v369 = lda_u64(v43, v108);
						v370 = add64(a0, splat64(208u64 as u64));
						v371 = id14236360099ae1f(cx, fp.wrapping_add(37376), v108[0], v108[1], v369[0], v369[1], v369[2], v369[3], v370[0], v370[1], v370[2], v370[3], v51[0], v51[1]);
						v373 = cne_r(v371, splat(4294967295u32 as u32));
						v374 = and_r(v108, v373);
						v375 = any(&v374);
						if v375 {
							v378 = fla((fp as u64).wrapping_add(37376), 56);
							cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v370), &v374, 56);
							v380 = fla((fp as u64).wrapping_add(37384), 56);
							v381 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v386 = lda_u32_o(add64(v381, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v371)), R([vdupq_n_u32(0); 2]))), v374);
							v387 = iee0cb381d1ce18d7(cx, fp.wrapping_add(37376), v374[0], v374[1], v370[0], v370[1], v370[2], v370[3], v371[0], v371[1]);
							v389 = cge_r(v386, v387);
							v390 = and_r(v374, v389);
							v391 = bsl_r(v390, splat(0u32 as u32), v106);
							v392 = orr_r(v105, v390);
							v393 = bic_r(v374, v392);
							v394 = any(&v393);
							if v394 {
								v403 = fla((fp as u64).wrapping_add(43008), 56);
								cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v370), &v393, 56);
								v405 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
								v406 = fla((fp as u64).wrapping_add(43040), 56);
								v407 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
								v412 = lda_u32_o(add64(v405, mul64(cat_w(add_r(v407, v371), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v393);
								v413 = i6a70a98ab3f6635d(cx, fp.wrapping_add(45568), v393[0], v393[1], a0[0], a0[1], a0[2], a0[3], v412[0], v412[1]);
								(v416, v417, v418, v419, v420) = (v393, v386, v392, v107, v391);
								'l28: loop {
									'b44: {
										v421 = any(&v416);
										if v421 {
											v431 = clt_r(v417, v387);
											v432 = and_r(v416, v431);
											v433 = any(&v432);
											if v433 {
												'b56: {
													v436 = i275061068054e790(cx, fp.wrapping_add(37376), v432[0], v432[1], a0[0], a0[1], a0[2], a0[3]);
													v438 = ne64(v436, splat64(0u64 as u64));
													v439 = and_r(v432, v438);
													v440 = any(&v439);
													if v440 {
														{ let a = l64(add64(v436, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v439); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v447 = ib352e076128a17aa(cx, fp.wrapping_add(37376), v432[0], v432[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v413[0], v413[1], v413[2], v413[3], v417[0], v417[1]);
													v449 = ceq_r(v447, R([vdupq_n_u32(0); 2]));
													v450 = and_r(v432, v449);
													v451 = bic_r(v432, v450);
													v452 = bic_r(v451, v418);
													v453 = any(&v452);
													if v453 {
														v456 = lda_u64(add64(v413, splat64(600u64 as u64)), v452);
														v462 = lda_u32(add64(v413, add64(v456, cat_w(mul_r(splat(4u32 as u32), v417), R([vdupq_n_u32(0); 2])))), v452);
														v463 = i08d013dcdaf3bfaa(cx, fp.wrapping_add(37376), v452[0], v452[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v417[0], v417[1], v462[0], v462[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v419[0], v419[1]);
														v464 = bsl_r(v452, v463, v419);
														if a2 {
															v473 = bsl_r(v452, v463, v420);
															v474 = orr_r(v418, v452);
															(v467, v468, v469) = (v474, v464, v473);
															break 'b69;
														} else {
															(v467, v468, v469) = (v418, v464, v420);
															break 'b69;
														}
													} else {
														(v467, v468, v469) = (v418, v419, v420);
														break 'b69;
													}
												}
												v470 = bic_r(v432, v467);
												v471 = any(&v470);
												if v471 {
													v477 = add_r(v417, splat(1u32 as u32));
													(v416, v417, v418, v419, v420) = (v470, v477, v467, v468, v469);
													continue 'l28;
												} else {
													(v423, v424, v425) = (v467, v468, v469);
													break 'b44;
												}
											} else {
												(v423, v424, v425) = (v418, v419, v420);
												break 'b44;
											}
										} else {
											(v423, v424, v425) = (v418, v419, v420);
											break 'b44;
										}
									}
									v426 = bic_r(v393, v423);
									v427 = bsl_r(v426, v424, v425);
									v428 = orr_r(v423, v426);
									(v397, v398, v399) = (v428, v427, v424);
									break 'b25;
								}
							} else {
								(v397, v398, v399) = (v392, v391, v107);
								break 'b25;
							}
						} else {
							(v397, v398, v399) = (v105, v106, v107);
							break 'b25;
						}
					}
					v400 = bic_r(v108, v397);
					v401 = any(&v400);
					if v401 {
						v480 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v370), &v400, 56);
						v482 = fla((fp as u64).wrapping_add(37416), 56);
						v483 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v484 = cle_r(v483, splat(1u32 as u32));
						v485 = v484;
						v486 = bic_r(v400, v485);
						v487 = fla((fp as u64).wrapping_add(37420), 56);
						v488 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
						v492 = ceq_r(orr_r(v484, ceq_r(v488, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v493 = and_r(v400, v492);
						v494 = bsl_r(v493, splat(0u32 as u32), v398);
						v495 = orr_r(v397, v493);
						v496 = bic_r(v400, v495);
						v497 = any(&v496);
						if v497 {
							'b53: {
								v500 = lda_u64(v43, v496);
								v501 = mul_r(splat(8u32 as u32), v51);
								v507 = lda_u32_o(add64(v500, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v501, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v496);
								v508 = lda_u64(v43, v496);
								v514 = lda_u32_o(add64(v508, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v501, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v496);
								v515 = ceq_r(v507, splat(4294967295u32 as u32));
								v516 = v515;
								v517 = bic_r(v496, v516);
								v518 = any(&v517);
								if v518 {
									'b57: {
										v521 = fla((fp as u64).wrapping_add(43264), 80);
										v522 = (l64(a0)[first(&v517) & 7] as u64);
										v524 = eq64(a0, splat64(v522 as u64));
										v525 = bic_r(v517, v524);
										v526 = any(&v525);
										if v526 {
											ib0ec11232fe36986(cx, fp.wrapping_add(46592), v517[0], v517[1], a0[0], a0[1], a0[2], a0[3], v507[0], v507[1]);
											v551 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v517, 80);
											break 'b57;
										} else {
											icf939e100a32448a(cx, fp.wrapping_add(46592), v517[0], v517[1], v522, v507[0], v507[1]);
											v555 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v517, 80);
											break 'b57;
										}
									}
									v559 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v560 = bsl_r(v517, v559, splat(0u32 as u32));
									v529 = v560;
									break 'b53;
								} else {
									v529 = splat(0u32 as u32);
									break 'b53;
								}
							}
							'b65: {
								v530 = lda_u64(v45, v496);
								v532 = lda_u32_o(add64(v530, v64), v496);
								v536 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v532.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v537 = bic_r(v496, v536);
								v539 = bsl_r(v537, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v540 = i0ffdbd0e6fb1bc1c(cx, fp.wrapping_add(37376), v496[0], v496[1], a0[0], a0[1], a0[2], a0[3]);
								v541 = v539;
								v542 = i6fd9231778632a90(cx, fp.wrapping_add(37376), v496[0], v496[1], v370[0], v370[1], v370[2], v370[3], v541[0], v541[1], v540[0], v540[1]);
								v543 = sub_r(R([vdupq_n_u32(0); 2]), v541);
								v544 = i6fd9231778632a90(cx, fp.wrapping_add(37376), v496[0], v496[1], v370[0], v370[1], v370[2], v370[3], v543[0], v543[1], v540[0], v540[1]);
								v546 = ceq_r(v514, splat(4294967295u32 as u32));
								v547 = and_r(v496, v546);
								v548 = any(&v547);
								if v548 {
									v564 = orr_r(v515, ceq_r(v544, R([vdupq_n_u32(0); 2])));
									v565 = and_r(v547, v564);
									v566 = bsl_r(v565, splat(0u32 as u32), v494);
									v567 = orr_r(v495, v565);
									v568 = bic_r(v547, v567);
									v569 = any(&v568);
									if v569 {
										'b78: {
											v578 = fla((fp as u64).wrapping_add(12800), 368);
											v579 = fla((fp as u64).wrapping_add(24576), 368);
											v580 = (l64(a0)[first(&v568) & 7] as u64);
											v582 = eq64(a0, splat64(v580 as u64));
											v583 = bic_r(v568, v582);
											v584 = any(&v583);
											if v584 {
												i9de714c5cdc11f9d(cx, fp.wrapping_add(37376), v568[0], v568[1], a0[0], a0[1], a0[2], a0[3], v507[0], v507[1]);
												v588 = fla((fp as u64).wrapping_add(55296), 368);
												cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v568, 368);
												break 'b78;
											} else {
												i96dfc4286e812e5a(cx, fp.wrapping_add(37376), v568[0], v568[1], v580, v507[0], v507[1]);
												v592 = fla((fp as u64).wrapping_add(55296), 368);
												cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v568, 368);
												break 'b78;
											}
										}
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v568, 368);
										v596 = i2d6f0d54302efa84(cx, fp.wrapping_add(37376), v568[0], v568[1], v578[0], v578[1], v578[2], v578[3]);
										(v598, v599, v600, v601, v602) = (v568, v596, v567, v399, v566);
										'l84: loop {
											'b104: {
												v603 = any(&v598);
												if v603 {
													v613 = cne_r(v599, splat(4294967295u32 as u32));
													v614 = and_r(v598, v613);
													v615 = any(&v614);
													if v615 {
														'b125: {
															v618 = ide20a11a8dcca45e(cx, fp.wrapping_add(37376), v614[0], v614[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v507[0], v507[1], v599[0], v599[1]);
															v619 = ceq_r(v618, R([vdupq_n_u32(0); 2]));
															v620 = v619;
															v621 = bic_r(v614, v620);
															v622 = any(&v621);
															if v622 {
																v625 = idbabf8bbc6e79e71(cx, fp.wrapping_add(37376), v621[0], v621[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v599[0], v599[1], (-1i64 as i32));
																v627 = bsl_r(v621, ceq_r(v625, R([vdupq_n_u32(0); 2])), v619);
																v630 = v627;
																break 'b125;
															} else {
																v630 = v619;
																break 'b125;
															}
														}
														'b143: {
															v631 = v630;
															v632 = and_r(v614, v631);
															v633 = bic_r(v614, v632);
															v634 = bic_r(v633, v600);
															v635 = any(&v634);
															if v635 {
																v637 = i08d013dcdaf3bfaa(cx, fp.wrapping_add(37376), v634[0], v634[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v599[0], v599[1], v543[0], v543[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v601[0], v601[1]);
																v638 = bsl_r(v634, v637, v601);
																if a2 {
																	v647 = bsl_r(v634, v637, v602);
																	v648 = orr_r(v600, v634);
																	(v641, v642, v643) = (v648, v638, v647);
																	break 'b143;
																} else {
																	(v641, v642, v643) = (v600, v638, v602);
																	break 'b143;
																}
															} else {
																(v641, v642, v643) = (v600, v601, v602);
																break 'b143;
															}
														}
														v644 = bic_r(v614, v641);
														v645 = any(&v644);
														if v645 {
															v651 = i2d6f0d54302efa84(cx, fp.wrapping_add(37376), v644[0], v644[1], v578[0], v578[1], v578[2], v578[3]);
															(v598, v599, v600, v601, v602) = (v644, v651, v641, v642, v643);
															continue 'l84;
														} else {
															(v605, v606, v607) = (v641, v642, v643);
															break 'b104;
														}
													} else {
														(v605, v606, v607) = (v600, v601, v602);
														break 'b104;
													}
												} else {
													(v605, v606, v607) = (v600, v601, v602);
													break 'b104;
												}
											}
											v608 = bic_r(v568, v605);
											v609 = bsl_r(v608, v606, v607);
											v610 = orr_r(v605, v608);
											(v572, v573, v574) = (v610, v606, v609);
											break 'b65;
										}
									} else {
										(v572, v573, v574) = (v567, v399, v566);
										break 'b65;
									}
								} else {
									(v572, v573, v574) = (v495, v399, v494);
									break 'b65;
								}
							}
							v575 = bic_r(v496, v572);
							v576 = any(&v575);
							if v576 {
								'b87: {
									v654 = i275061068054e790(cx, fp.wrapping_add(37376), v575[0], v575[1], a0[0], a0[1], a0[2], a0[3]);
									v655 = v542;
									v656 = and_r(v575, v655);
									v657 = bic_r(v575, v655);
									v658 = any(&v656);
									if v658 {
										v661 = bic_r(v656, v546);
										v662 = any(&v661);
										if v662 {
											'b105: {
												v668 = fla((fp as u64).wrapping_add(43264), 80);
												v669 = (l64(a0)[first(&v661) & 7] as u64);
												v671 = eq64(a0, splat64(v669 as u64));
												v672 = bic_r(v661, v671);
												v673 = any(&v672);
												if v673 {
													ib0ec11232fe36986(cx, fp.wrapping_add(46592), v661[0], v661[1], a0[0], a0[1], a0[2], a0[3], v514[0], v514[1]);
													v677 = fla((fp as u64).wrapping_add(55296), 80);
													cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v661, 80);
													break 'b105;
												} else {
													icf939e100a32448a(cx, fp.wrapping_add(46592), v661[0], v661[1], v669, v514[0], v514[1]);
													v681 = fla((fp as u64).wrapping_add(55296), 80);
													cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v661, 80);
													break 'b105;
												}
											}
											v685 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v686 = bsl_r(v661, v685, splat(0u32 as u32));
											v665 = v686;
											break 'b87;
										} else {
											v665 = splat(0u32 as u32);
											break 'b87;
										}
									} else {
										v665 = splat(v14 as u32);
										break 'b87;
									}
								}
								v666 = bsl_r(v657, v529, v665);
								(v688, v689, v690, v691, v692) = (v575, v529, v572, v573, v574);
								'l96: loop {
									'b118: {
										v693 = any(&v688);
										if v693 {
											v702 = clt_r(v689, v666);
											v703 = and_r(v688, v702);
											v704 = any(&v703);
											if v704 {
												'b137: {
													v708 = ne64(v654, splat64(0u64 as u64));
													v709 = and_r(v703, v708);
													v710 = any(&v709);
													if v710 {
														{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v709); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b137;
													} else {
														break 'b137;
													}
												}
												'b153: {
													v717 = ib06a2937320f98ce(cx, fp.wrapping_add(47104), v703[0], v703[1], a0[0], a0[1], a0[2], a0[3], v514[0], v514[1], v689[0], v689[1]);
													v718 = cne_r(v717, splat(4294967295u32 as u32));
													v719 = v718;
													v720 = and_r(v703, v719);
													v721 = any(&v720);
													if v721 {
														'b158: {
															v723 = fla((fp as u64).wrapping_add(43776), 80);
															v724 = (l64(a0)[first(&v720) & 7] as u64);
															v726 = eq64(a0, splat64(v724 as u64));
															v727 = bic_r(v720, v726);
															v728 = any(&v727);
															if v728 {
																ib0ec11232fe36986(cx, fp.wrapping_add(47104), v720[0], v720[1], a0[0], a0[1], a0[2], a0[3], v717[0], v717[1]);
																v738 = fla((fp as u64).wrapping_add(55808), 80);
																cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v720, 80);
																break 'b158;
															} else {
																icf939e100a32448a(cx, fp.wrapping_add(47104), v720[0], v720[1], v724, v717[0], v717[1]);
																v742 = fla((fp as u64).wrapping_add(55808), 80);
																cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v720, 80);
																break 'b158;
															}
														}
														v745 = ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v720[0], v720[1], a0[0], a0[1], a0[2], a0[3], v514[0], v514[1], v717[0], v717[1], v723[0], v723[1], v723[2], v723[3], v689[0], v689[1]);
														v746 = bsl_r(v720, v745, v718);
														v731 = v746;
														break 'b153;
													} else {
														v731 = v718;
														break 'b153;
													}
												}
												'b164: {
													v732 = ceq_r(v731, R([vdupq_n_u32(0); 2]));
													v733 = v732;
													v734 = bic_r(v703, v733);
													v735 = any(&v734);
													if v735 {
														v748 = ide20a11a8dcca45e(cx, fp.wrapping_add(37376), v734[0], v734[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v514[0], v514[1], v689[0], v689[1]);
														v750 = bsl_r(v734, ceq_r(v748, R([vdupq_n_u32(0); 2])), v732);
														v753 = v750;
														break 'b164;
													} else {
														v753 = v732;
														break 'b164;
													}
												}
												'b174: {
													v754 = v753;
													v755 = bic_r(v703, v754);
													v756 = any(&v755);
													if v756 {
														v758 = idbabf8bbc6e79e71(cx, fp.wrapping_add(37376), v755[0], v755[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v689[0], v689[1], (1i64 as i32));
														v760 = bsl_r(v755, ceq_r(v758, R([vdupq_n_u32(0); 2])), v753);
														v763 = v760;
														break 'b174;
													} else {
														v763 = v753;
														break 'b174;
													}
												}
												'b187: {
													v764 = v763;
													v765 = and_r(v703, v764);
													v766 = bic_r(v703, v765);
													v767 = bic_r(v766, v690);
													v768 = any(&v767);
													if v768 {
														v770 = i08d013dcdaf3bfaa(cx, fp.wrapping_add(37376), v767[0], v767[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v689[0], v689[1], v541[0], v541[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v691[0], v691[1]);
														v771 = bsl_r(v767, v770, v691);
														if a2 {
															v780 = bsl_r(v767, v770, v692);
															v781 = orr_r(v690, v767);
															(v774, v775, v776) = (v781, v771, v780);
															break 'b187;
														} else {
															(v774, v775, v776) = (v690, v771, v692);
															break 'b187;
														}
													} else {
														(v774, v775, v776) = (v690, v691, v692);
														break 'b187;
													}
												}
												v777 = bic_r(v703, v774);
												v778 = any(&v777);
												if v778 {
													v784 = add_r(v689, splat(1u32 as u32));
													(v688, v689, v690, v691, v692) = (v777, v784, v774, v775, v776);
													continue 'l96;
												} else {
													(v695, v696, v697) = (v774, v775, v776);
													break 'b118;
												}
											} else {
												(v695, v696, v697) = (v690, v691, v692);
												break 'b118;
											}
										} else {
											(v695, v696, v697) = (v690, v691, v692);
											break 'b118;
										}
									}
									v698 = bic_r(v575, v695);
									v699 = any(&v698);
									if v699 {
										v789 = orr_r(v515, ceq_r(v544, R([vdupq_n_u32(0); 2])));
										v790 = and_r(v698, v789);
										v791 = bsl_r(v790, v696, v697);
										v792 = orr_r(v695, v790);
										v793 = bic_r(v698, v792);
										v794 = any(&v793);
										if v794 {
											(v799, v800) = (v793, v514);
											'l146: loop {
												'b163: {
													v801 = any(&v799);
													if v801 {
														v808 = cne_r(v800, splat(4294967295u32 as u32));
														v811 = and_r(v808, cne_r(v800, v507));
														v812 = and_r(v799, v811);
														v813 = any(&v812);
														if v813 {
															'b171: {
																v816 = fla((fp as u64).wrapping_add(13312), 80);
																v817 = (l64(a0)[first(&v812) & 7] as u64);
																v819 = eq64(a0, splat64(v817 as u64));
																v820 = bic_r(v812, v819);
																v821 = any(&v820);
																if v821 {
																	ib0ec11232fe36986(cx, fp.wrapping_add(37376), v812[0], v812[1], a0[0], a0[1], a0[2], a0[3], v800[0], v800[1]);
																	v825 = fla((fp as u64).wrapping_add(46080), 80);
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v812, 80);
																	break 'b171;
																} else {
																	icf939e100a32448a(cx, fp.wrapping_add(37376), v812[0], v812[1], v817, v800[0], v800[1]);
																	v829 = fla((fp as u64).wrapping_add(46080), 80);
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v812, 80);
																	break 'b171;
																}
															}
															v833 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v834 = bsl_r(v812, v833, v800);
															v835 = bic_r(v812, v792);
															(v799, v800) = (v835, v834);
															continue 'l146;
														} else {
															break 'b163;
														}
													} else {
														break 'b163;
													}
												}
												'b173: {
													v804 = ceq_r(v800, v507);
													v805 = and_r(v793, v804);
													v806 = any(&v805);
													if v806 {
														v837 = bsl_r(v805, v514, v800);
														(v846, v847, v848, v849, v850, v851) = (v805, v837, splat(v14 as u32), v792, v696, v791);
														'l172: loop {
															'b183: {
																v852 = any(&v846);
																if v852 {
																	v859 = cne_r(v847, v507);
																	v860 = and_r(v846, v859);
																	v861 = any(&v860);
																	if v861 {
																		'b194: {
																			v864 = fla((fp as u64).wrapping_add(13312), 80);
																			v865 = fla((fp as u64).wrapping_add(15872), 80);
																			v866 = (l64(a0)[first(&v860) & 7] as u64);
																			v868 = eq64(a0, splat64(v866 as u64));
																			v869 = bic_r(v860, v868);
																			v870 = any(&v869);
																			if v870 {
																				ib0ec11232fe36986(cx, fp.wrapping_add(37376), v860[0], v860[1], a0[0], a0[1], a0[2], a0[3], v847[0], v847[1]);
																				v874 = fla((fp as u64).wrapping_add(46080), 80);
																				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v860, 80);
																				break 'b194;
																			} else {
																				icf939e100a32448a(cx, fp.wrapping_add(37376), v860[0], v860[1], v866, v847[0], v847[1]);
																				v878 = fla((fp as u64).wrapping_add(46080), 80);
																				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v860, 80);
																				break 'b194;
																			}
																		}
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v860, 80);
																		v883 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v884 = bsl_r(v860, v883, v848);
																		v885 = ibdef143e38c1715e(cx, fp.wrapping_add(37376), v860[0], v860[1], v864[0], v864[1], v864[2], v864[3]);
																		(v887, v888, v889, v890, v891) = (v860, 0u32, v849, v850, v851);
																		'l198: loop {
																			'b206: {
																				v892 = any(&v887);
																				if v892 {
																					v901 = clt_r(splat(v888 as u32), v885);
																					v902 = and_r(v887, v901);
																					v903 = any(&v902);
																					if v903 {
																						'b214: {
																							v907 = ne64(v654, splat64(0u64 as u64));
																							v908 = and_r(v902, v907);
																							v909 = any(&v908);
																							if v909 {
																								{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v908); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																								break 'b214;
																							} else {
																								break 'b214;
																							}
																						}
																						'b225: {
																							v916 = { let c0: R<2> = splat(v888 as u32); i7ab0012f2c21e408(cx, fp.wrapping_add(37376), v902[0], v902[1], a0[0], a0[1], a0[2], a0[3], v864[0], v864[1], v864[2], v864[3], c0[0], c0[1]) };
																							v917 = ceq_r(v916, splat(4294967295u32 as u32));
																							v919 = orr_r(v917, cge_r(v916, v529));
																							v920 = v919;
																							v921 = bic_r(v902, v920);
																							v922 = any(&v921);
																							if v922 {
																								'b233: {
																									v924 = ib06a2937320f98ce(cx, fp.wrapping_add(47104), v921[0], v921[1], a0[0], a0[1], a0[2], a0[3], v884[0], v884[1], v916[0], v916[1]);
																									v925 = cne_r(v924, splat(4294967295u32 as u32));
																									v926 = v925;
																									v927 = and_r(v921, v926);
																									v928 = any(&v927);
																									if v928 {
																										'b238: {
																											v936 = fla((fp as u64).wrapping_add(43776), 80);
																											v937 = (l64(a0)[first(&v927) & 7] as u64);
																											v939 = eq64(a0, splat64(v937 as u64));
																											v940 = bic_r(v927, v939);
																											v941 = any(&v940);
																											if v941 {
																												ib0ec11232fe36986(cx, fp.wrapping_add(47104), v927[0], v927[1], a0[0], a0[1], a0[2], a0[3], v924[0], v924[1]);
																												v949 = fla((fp as u64).wrapping_add(55808), 80);
																												cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v927, 80);
																												break 'b238;
																											} else {
																												icf939e100a32448a(cx, fp.wrapping_add(47104), v927[0], v927[1], v937, v924[0], v924[1]);
																												v953 = fla((fp as u64).wrapping_add(55808), 80);
																												cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v927, 80);
																												break 'b238;
																											}
																										}
																										v956 = ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v927[0], v927[1], a0[0], a0[1], a0[2], a0[3], v884[0], v884[1], v924[0], v924[1], v936[0], v936[1], v936[2], v936[3], v916[0], v916[1]);
																										v957 = bsl_r(v927, v956, v925);
																										v944 = v957;
																										break 'b233;
																									} else {
																										v944 = v925;
																										break 'b233;
																									}
																								}
																								v946 = bsl_r(v921, ceq_r(v944, R([vdupq_n_u32(0); 2])), v919);
																								v931 = v946;
																								break 'b225;
																							} else {
																								v931 = v919;
																								break 'b225;
																							}
																						}
																						'b239: {
																							v932 = v931;
																							v933 = bic_r(v902, v932);
																							v934 = any(&v933);
																							if v934 {
																								v959 = ide20a11a8dcca45e(cx, fp.wrapping_add(37376), v933[0], v933[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v507[0], v507[1], v916[0], v916[1]);
																								v961 = bsl_r(v933, ceq_r(v959, R([vdupq_n_u32(0); 2])), v931);
																								v964 = v961;
																								break 'b239;
																							} else {
																								v964 = v931;
																								break 'b239;
																							}
																						}
																						'b245: {
																							v965 = v964;
																							v966 = bic_r(v902, v965);
																							v967 = any(&v966);
																							if v967 {
																								v969 = idbabf8bbc6e79e71(cx, fp.wrapping_add(37376), v966[0], v966[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v916[0], v916[1], (-1i64 as i32));
																								v971 = bsl_r(v966, ceq_r(v969, R([vdupq_n_u32(0); 2])), v964);
																								v974 = v971;
																								break 'b245;
																							} else {
																								v974 = v964;
																								break 'b245;
																							}
																						}
																						'b255: {
																							v975 = v974;
																							v976 = and_r(v902, v975);
																							v977 = bic_r(v902, v976);
																							v978 = bic_r(v977, v889);
																							v979 = any(&v978);
																							if v979 {
																								v981 = i08d013dcdaf3bfaa(cx, fp.wrapping_add(37376), v978[0], v978[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v916[0], v916[1], v543[0], v543[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v890[0], v890[1]);
																								v982 = bsl_r(v978, v981, v890);
																								if a2 {
																									v991 = bsl_r(v978, v981, v891);
																									v992 = orr_r(v889, v978);
																									(v985, v986, v987) = (v992, v982, v991);
																									break 'b255;
																								} else {
																									(v985, v986, v987) = (v889, v982, v891);
																									break 'b255;
																								}
																							} else {
																								(v985, v986, v987) = (v889, v890, v891);
																								break 'b255;
																							}
																						}
																						v988 = bic_r(v902, v985);
																						v989 = any(&v988);
																						if v989 {
																							v995 = v888.wrapping_add(1u32);
																							(v887, v888, v889, v890, v891) = (v988, v995, v985, v986, v987);
																							continue 'l198;
																						} else {
																							(v894, v895, v896) = (v985, v986, v987);
																							break 'b206;
																						}
																					} else {
																						(v894, v895, v896) = (v889, v890, v891);
																						break 'b206;
																					}
																				} else {
																					(v894, v895, v896) = (v889, v890, v891);
																					break 'b206;
																				}
																			}
																			v897 = bic_r(v860, v894);
																			v898 = bsl_r(v897, v884, v847);
																			(v846, v847, v848, v849, v850, v851) = (v897, v898, v884, v894, v895, v896);
																			continue 'l172;
																		}
																	} else {
																		break 'b183;
																	}
																} else {
																	break 'b183;
																}
															}
															v854 = bic_r(v805, v849);
															v855 = bsl_r(v854, v850, v851);
															v856 = orr_r(v849, v854);
															(v840, v841, v842) = (v856, v850, v855);
															break 'b173;
														}
													} else {
														(v840, v841, v842) = (v792, v696, v791);
														break 'b173;
													}
												}
												v843 = bic_r(v793, v840);
												v844 = any(&v843);
												if v844 {
													(v1000, v1001, v1002, v1003, v1004) = (v843, 0u32, v840, v841, v842);
													'l184: loop {
														'b197: {
															v1005 = any(&v1000);
															if v1005 {
																v1014 = clt_r(splat(v1001 as u32), v529);
																v1015 = and_r(v1000, v1014);
																v1016 = any(&v1015);
																if v1016 {
																	'b203: {
																		v1020 = ne64(v654, splat64(0u64 as u64));
																		v1021 = and_r(v1015, v1020);
																		v1022 = any(&v1021);
																		if v1022 {
																			{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v1021); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b203;
																		} else {
																			break 'b203;
																		}
																	}
																	'b213: {
																		v1029 = { let c0: R<2> = splat(v1001 as u32); ib06a2937320f98ce(cx, fp.wrapping_add(47104), v1015[0], v1015[1], a0[0], a0[1], a0[2], a0[3], v507[0], v507[1], c0[0], c0[1]) };
																		v1030 = cne_r(v1029, splat(4294967295u32 as u32));
																		v1031 = v1030;
																		v1032 = and_r(v1015, v1031);
																		v1033 = any(&v1032);
																		if v1033 {
																			'b215: {
																				v1035 = fla((fp as u64).wrapping_add(43776), 80);
																				v1036 = (l64(a0)[first(&v1032) & 7] as u64);
																				v1038 = eq64(a0, splat64(v1036 as u64));
																				v1039 = bic_r(v1032, v1038);
																				v1040 = any(&v1039);
																				if v1040 {
																					ib0ec11232fe36986(cx, fp.wrapping_add(47104), v1032[0], v1032[1], a0[0], a0[1], a0[2], a0[3], v1029[0], v1029[1]);
																					v1050 = fla((fp as u64).wrapping_add(55808), 80);
																					cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v1032, 80);
																					break 'b215;
																				} else {
																					icf939e100a32448a(cx, fp.wrapping_add(47104), v1032[0], v1032[1], v1036, v1029[0], v1029[1]);
																					v1054 = fla((fp as u64).wrapping_add(55808), 80);
																					cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v1032, 80);
																					break 'b215;
																				}
																			}
																			v1057 = { let c0: R<2> = splat(v1001 as u32); ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v1032[0], v1032[1], a0[0], a0[1], a0[2], a0[3], v507[0], v507[1], v1029[0], v1029[1], v1035[0], v1035[1], v1035[2], v1035[3], c0[0], c0[1]) };
																			v1058 = bsl_r(v1032, v1057, v1030);
																			v1043 = v1058;
																			break 'b213;
																		} else {
																			v1043 = v1030;
																			break 'b213;
																		}
																	}
																	'b222: {
																		v1044 = ceq_r(v1043, R([vdupq_n_u32(0); 2]));
																		v1045 = v1044;
																		v1046 = bic_r(v1015, v1045);
																		v1047 = any(&v1046);
																		if v1047 {
																			'b228: {
																				v1060 = { let c0: R<2> = splat(v1001 as u32); ib06a2937320f98ce(cx, fp.wrapping_add(47104), v1046[0], v1046[1], a0[0], a0[1], a0[2], a0[3], v514[0], v514[1], c0[0], c0[1]) };
																				v1061 = cne_r(v1060, splat(4294967295u32 as u32));
																				v1062 = v1061;
																				v1063 = and_r(v1046, v1062);
																				v1064 = any(&v1063);
																				if v1064 {
																					'b236: {
																						v1072 = fla((fp as u64).wrapping_add(43776), 80);
																						v1073 = (l64(a0)[first(&v1063) & 7] as u64);
																						v1075 = eq64(a0, splat64(v1073 as u64));
																						v1076 = bic_r(v1063, v1075);
																						v1077 = any(&v1076);
																						if v1077 {
																							ib0ec11232fe36986(cx, fp.wrapping_add(47104), v1063[0], v1063[1], a0[0], a0[1], a0[2], a0[3], v1060[0], v1060[1]);
																							v1084 = fla((fp as u64).wrapping_add(55808), 80);
																							cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v1063, 80);
																							break 'b236;
																						} else {
																							icf939e100a32448a(cx, fp.wrapping_add(47104), v1063[0], v1063[1], v1073, v1060[0], v1060[1]);
																							v1088 = fla((fp as u64).wrapping_add(55808), 80);
																							cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v1063, 80);
																							break 'b236;
																						}
																					}
																					v1091 = { let c0: R<2> = splat(v1001 as u32); ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v1063[0], v1063[1], a0[0], a0[1], a0[2], a0[3], v514[0], v514[1], v1060[0], v1060[1], v1072[0], v1072[1], v1072[2], v1072[3], c0[0], c0[1]) };
																					v1092 = bsl_r(v1063, v1091, v1061);
																					v1080 = v1092;
																					break 'b228;
																				} else {
																					v1080 = v1061;
																					break 'b228;
																				}
																			}
																			v1081 = bsl_r(v1046, v1080, v1044);
																			v1067 = v1081;
																			break 'b222;
																		} else {
																			v1067 = v1044;
																			break 'b222;
																		}
																	}
																	'b237: {
																		v1068 = v1067;
																		v1069 = bic_r(v1015, v1068);
																		v1070 = any(&v1069);
																		if v1070 {
																			v1094 = { let c0: R<2> = splat(v1001 as u32); ide20a11a8dcca45e(cx, fp.wrapping_add(37376), v1069[0], v1069[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], v507[0], v507[1], c0[0], c0[1]) };
																			v1096 = bsl_r(v1069, ceq_r(v1094, R([vdupq_n_u32(0); 2])), v1067);
																			v1099 = v1096;
																			break 'b237;
																		} else {
																			v1099 = v1067;
																			break 'b237;
																		}
																	}
																	'b244: {
																		v1100 = v1099;
																		v1101 = bic_r(v1015, v1100);
																		v1102 = any(&v1101);
																		if v1102 {
																			v1104 = { let c0: R<2> = splat(v1001 as u32); idbabf8bbc6e79e71(cx, fp.wrapping_add(37376), v1101[0], v1101[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v51[0], v51[1], c0[0], c0[1], (-1i64 as i32)) };
																			v1106 = bsl_r(v1101, ceq_r(v1104, R([vdupq_n_u32(0); 2])), v1099);
																			v1109 = v1106;
																			break 'b244;
																		} else {
																			v1109 = v1099;
																			break 'b244;
																		}
																	}
																	'b252: {
																		v1110 = v1109;
																		v1111 = and_r(v1015, v1110);
																		v1112 = bic_r(v1015, v1111);
																		v1113 = bic_r(v1112, v1002);
																		v1114 = any(&v1113);
																		if v1114 {
																			v1116 = { let c0: R<2> = splat(v1001 as u32); i08d013dcdaf3bfaa(cx, fp.wrapping_add(37376), v1113[0], v1113[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1], v543[0], v543[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v1003[0], v1003[1]) };
																			v1117 = bsl_r(v1113, v1116, v1003);
																			if a2 {
																				v1126 = bsl_r(v1113, v1116, v1004);
																				v1127 = orr_r(v1002, v1113);
																				(v1120, v1121, v1122) = (v1127, v1117, v1126);
																				break 'b252;
																			} else {
																				(v1120, v1121, v1122) = (v1002, v1117, v1004);
																				break 'b252;
																			}
																		} else {
																			(v1120, v1121, v1122) = (v1002, v1003, v1004);
																			break 'b252;
																		}
																	}
																	v1123 = bic_r(v1015, v1120);
																	v1124 = any(&v1123);
																	if v1124 {
																		v1130 = v1001.wrapping_add(1u32);
																		(v1000, v1001, v1002, v1003, v1004) = (v1123, v1130, v1120, v1121, v1122);
																		continue 'l184;
																	} else {
																		(v1007, v1008, v1009) = (v1120, v1121, v1122);
																		break 'b197;
																	}
																} else {
																	(v1007, v1008, v1009) = (v1002, v1003, v1004);
																	break 'b197;
																}
															} else {
																(v1007, v1008, v1009) = (v1002, v1003, v1004);
																break 'b197;
															}
														}
														v1010 = bic_r(v843, v1007);
														v1011 = bsl_r(v1010, v1008, v1009);
														v60 = v1011;
														break 'b5;
													}
												} else {
													v60 = v842;
													break 'b5;
												}
											}
										} else {
											v60 = v791;
											break 'b5;
										}
									} else {
										v60 = v697;
										break 'b5;
									}
								}
							} else {
								v60 = v574;
								break 'b5;
							}
						} else {
							v60 = v494;
							break 'b5;
						}
					} else {
						v60 = v398;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = i286c9b9b6f73b5b2(cx, fp.wrapping_add(0), v3[0], v3[1], v32, a1[0], a1[1], a2, v36, a4[0], a4[1]);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `wave_head_count_items`'s chunk of every lane.
pub(super) unsafe fn idb0aa09a922bba85(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i8aefa3d93760b1f3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f16_number`, called.
pub(super) unsafe extern "C" fn idb0ec5361e439d7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i9a43700f62befa2c(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = ia8e0026196548ce1(cx, fp.wrapping_add(4608), v2[0], v2[1], a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = icdc109c49a53ca03(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `po_admitted`, called.
pub(super) unsafe extern "C" fn idb1bb22fc7c0d494(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v5: R<2>;
	let mut v20: i32;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v134: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v215: R<2>;
	let mut v176: R<4>;
	let mut v180: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	'b3: {
		v5 = k;
		v20 = 0i32;
		v21 = add64(a0, splat64(208u64 as u64));
		v22 = lda_u32(v21, v5);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = id4c5e6d22a194420(cx, fp.wrapping_add(35840), v25[0], v25[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
			v30 = bsl_r(v25, ceq_r(v28, R([vdupq_n_u32(0); 2])), v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	'b8: {
		v34 = v33;
		v35 = and_r(v5, v34);
		v36 = bic_r(v5, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = lda_u32(add64(a0, splat64(180u64 as u64)), v36);
				v41 = add64(a1, splat64(24u64 as u64));
				v42 = lda_u64(v41, v36);
				v44 = lda_u64(add64(a1, splat64(32u64 as u64)), v36);
				v45 = ia3a811bc456a5e62(cx, fp.wrapping_add(45568), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v42[0], v42[1], v42[2], v42[3], v44[0], v44[1], v44[2], v44[3], a2[0], a2[1]);
				v46 = ib06a2937320f98ce(cx, fp.wrapping_add(55296), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v40[0], v40[1], v45[0], v45[1]);
				v47 = fla((fp as u64).wrapping_add(51968), 80);
				v48 = (l64(a0)[first(&v36) & 7] as u64);
				v50 = eq64(a0, splat64(v48 as u64));
				v51 = bic_r(v36, v50);
				v52 = any(&v51);
				if v52 {
					ib0ec11232fe36986(cx, fp.wrapping_add(55296), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1]);
					v58 = fla((fp as u64).wrapping_add(64000), 80);
					cpyb((fp as u64).wrapping_add(51968), (fp as u64).wrapping_add(64000), &v36, 80);
					break 'b9;
				} else {
					icf939e100a32448a(cx, fp.wrapping_add(55296), v36[0], v36[1], v48, v46[0], v46[1]);
					v62 = fla((fp as u64).wrapping_add(64000), 80);
					cpyb((fp as u64).wrapping_add(51968), (fp as u64).wrapping_add(64000), &v36, 80);
					break 'b9;
				}
			}
			'b12: {
				v65 = { let c0: R<2> = splat(5u32 as u32); i8c3c517900a67799(cx, fp.wrapping_add(55296), v36[0], v36[1], v47[0], v47[1], v47[2], v47[3], v45[0], v45[1], c0[0], c0[1]) };
				v66 = lda_u64(a1, v36);
				v68 = lda_u32_o(add64(v66, splat64(408u64 as u64)), v36);
				v69 = cat_w(v68, R([vdupq_n_u32(0); 2]));
				v70 = lda_u64(a1, v36);
				v72 = lda_u32_o(add64(v70, splat64(412u64 as u64)), v36);
				v73 = cat_w(v72, R([vdupq_n_u32(0); 2]));
				v74 = fla((fp as u64).wrapping_add(10240), 368);
				v75 = lda_u32(v21, v36);
				v76 = lda_u64(v41, v36);
				v78 = lda_u64(add64(a1, splat64(40u64 as u64)), v36);
				v79 = fla((fp as u64).wrapping_add(42752), 368);
				v80 = fla((fp as u64).wrapping_add(54528), 368);
				if v52 {
					i9de714c5cdc11f9d(cx, fp.wrapping_add(78336), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1]);
					v83 = fla((fp as u64).wrapping_add(96256), 368);
					cpyb((fp as u64).wrapping_add(54528), (fp as u64).wrapping_add(96256), &v36, 368);
					break 'b12;
				} else {
					i96dfc4286e812e5a(cx, fp.wrapping_add(78336), v36[0], v36[1], v48, v75[0], v75[1]);
					v87 = fla((fp as u64).wrapping_add(96256), 368);
					cpyb((fp as u64).wrapping_add(54528), (fp as u64).wrapping_add(96256), &v36, 368);
					break 'b12;
				}
			}
			cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(54528), &v36, 368);
			v91 = fla((fp as u64).wrapping_add(43056), 368);
			stj_u32(v36, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(43056)).wrapping_add(j as u64 * 368)) as *mut u8);
			v93 = fla((fp as u64).wrapping_add(43032), 368);
			stj_u64(v36, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(43032)).wrapping_add(j as u64 * 368)) as *mut u8);
			v95 = fla((fp as u64).wrapping_add(43016), 368);
			stj_u64(v36, v76, |j| (((fp as u64).wrapping_add(43016)).wrapping_add(j as u64 * 368)) as *mut u8);
			v97 = fla((fp as u64).wrapping_add(43024), 368);
			stj_u64(v36, v78, |j| (((fp as u64).wrapping_add(43024)).wrapping_add(j as u64 * 368)) as *mut u8);
			v99 = fla((fp as u64).wrapping_add(66560), 368);
			cpyb((fp as u64).wrapping_add(66560), (fp as u64).wrapping_add(42752), &v36, 368);
			v101 = fla((fp as u64).wrapping_add(22016), 368);
			cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(66560), &v36, 368);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22016), &v36, 368);
			v104 = i2d6f0d54302efa84(cx, fp.wrapping_add(35840), v36[0], v36[1], v74[0], v74[1], v74[2], v74[3]);
			(v106, v107, v108, v109) = (v36, v104, v35, splat(if true { u32::MAX } else { 0 }));
			'l13: loop {
				'b18: {
					v110 = any(&v106);
					if v110 {
						v118 = cne_r(v107, splat(4294967295u32 as u32));
						v119 = and_r(v106, v118);
						v120 = any(&v119);
						if v120 {
							'b21: {
								v123 = lda_u32(v21, v119);
								v124 = ib06a2937320f98ce(cx, fp.wrapping_add(45568), v119[0], v119[1], a0[0], a0[1], a0[2], a0[3], v123[0], v123[1], v107[0], v107[1]);
								v125 = fla((fp as u64).wrapping_add(42240), 80);
								v126 = (l64(a0)[first(&v119) & 7] as u64);
								v128 = eq64(a0, splat64(v126 as u64));
								v129 = bic_r(v119, v128);
								v130 = any(&v129);
								if v130 {
									ib0ec11232fe36986(cx, fp.wrapping_add(45568), v119[0], v119[1], a0[0], a0[1], a0[2], a0[3], v124[0], v124[1]);
									v134 = fla((fp as u64).wrapping_add(54272), 80);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v119, 80);
									break 'b21;
								} else {
									icf939e100a32448a(cx, fp.wrapping_add(45568), v119[0], v119[1], v126, v124[0], v124[1]);
									v138 = fla((fp as u64).wrapping_add(54272), 80);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v119, 80);
									break 'b21;
								}
							}
							'b26: {
								v141 = { let c0: R<2> = splat(2u32 as u32); i8c3c517900a67799(cx, fp.wrapping_add(45568), v119[0], v119[1], v125[0], v125[1], v125[2], v125[3], v107[0], v107[1], c0[0], c0[1]) };
								v143 = ne64(v141, v65);
								v144 = and_r(v119, v143);
								v145 = bic_r(v119, v144);
								v146 = bic_r(v145, v108);
								v147 = any(&v146);
								if v147 {
									'b27: {
										v149 = lda_u32(v21, v146);
										v150 = ib06a2937320f98ce(cx, fp.wrapping_add(45568), v146[0], v146[1], a0[0], a0[1], a0[2], a0[3], v149[0], v149[1], v107[0], v107[1]);
										v151 = (l64(a0)[first(&v146) & 7] as u64);
										v153 = eq64(a0, splat64(v151 as u64));
										v154 = bic_r(v146, v153);
										v155 = any(&v154);
										if v155 {
											ib0ec11232fe36986(cx, fp.wrapping_add(45568), v146[0], v146[1], a0[0], a0[1], a0[2], a0[3], v150[0], v150[1]);
											v164 = fla((fp as u64).wrapping_add(54272), 80);
											cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v146, 80);
											break 'b27;
										} else {
											icf939e100a32448a(cx, fp.wrapping_add(45568), v146[0], v146[1], v151, v150[0], v150[1]);
											v168 = fla((fp as u64).wrapping_add(54272), 80);
											cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v146, 80);
											break 'b27;
										}
									}
									'b32: {
										v171 = { let c0: R<2> = splat(3u32 as u32); i8c3c517900a67799(cx, fp.wrapping_add(45568), v146[0], v146[1], v125[0], v125[1], v125[2], v125[3], v107[0], v107[1], c0[0], c0[1]) };
										v172 = lda_u32(v21, v146);
										v173 = ib06a2937320f98ce(cx, fp.wrapping_add(45568), v146[0], v146[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1], v107[0], v107[1]);
										if v155 {
											ib0ec11232fe36986(cx, fp.wrapping_add(45568), v146[0], v146[1], a0[0], a0[1], a0[2], a0[3], v173[0], v173[1]);
											v176 = fla((fp as u64).wrapping_add(54272), 80);
											cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v146, 80);
											break 'b32;
										} else {
											icf939e100a32448a(cx, fp.wrapping_add(45568), v146[0], v146[1], v151, v173[0], v173[1]);
											v180 = fla((fp as u64).wrapping_add(54272), 80);
											cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v146, 80);
											break 'b32;
										}
									}
									'b35: {
										v183 = { let c0: R<2> = splat(4u32 as u32); i8c3c517900a67799(cx, fp.wrapping_add(45568), v146[0], v146[1], v125[0], v125[1], v125[2], v125[3], v107[0], v107[1], c0[0], c0[1]) };
										v184 = eq64(v171, v69);
										v185 = eq64(v171, v73);
										v186 = v185;
										v187 = and_r(v146, v186);
										v188 = bic_r(v146, v186);
										v189 = any(&v187);
										if v189 {
											v191 = i78c5e57284f83b15(cx, fp.wrapping_add(35840), v187[0], v187[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v183[0], v183[1], v183[2], v183[3], a3[0], a3[1], a3[2], a3[3]);
											v192 = and_r(v191, splat(1));
											v195 = v192;
											break 'b35;
										} else {
											v195 = splat(v20 as u32);
											break 'b35;
										}
									}
									'b38: {
										v196 = any(&v188);
										if v196 {
											v198 = iab9afdecc30d1d08(cx, fp.wrapping_add(35840), v188[0], v188[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], true, v184[0], v184[1], v183[0], v183[1], v183[2], v183[3]);
											v200 = bsl_r(v188, and_r(v198, splat(1)), v195);
											v203 = v200;
											break 'b38;
										} else {
											v203 = v195;
											break 'b38;
										}
									}
									v204 = cne_r(v203, R([vdupq_n_u32(0); 2]));
									v205 = iab9afdecc30d1d08(cx, fp.wrapping_add(35840), v146[0], v146[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], false, v184[0], v184[1], v183[0], v183[1], v183[2], v183[3]);
									v207 = orr_r(v205, and_r(v185, v204));
									v210 = and_r(ceq_r(v204, R([vdupq_n_u32(0); 2])), v207);
									v211 = and_r(v146, v210);
									v212 = bsl_r(v211, splat(if false { u32::MAX } else { 0 }), v109);
									v213 = orr_r(v108, v211);
									(v158, v159) = (v213, v212);
									break 'b26;
								} else {
									(v158, v159) = (v108, v109);
									break 'b26;
								}
							}
							v160 = bic_r(v119, v158);
							v161 = any(&v160);
							if v161 {
								v215 = i2d6f0d54302efa84(cx, fp.wrapping_add(35840), v160[0], v160[1], v74[0], v74[1], v74[2], v74[3]);
								(v106, v107, v108, v109) = (v160, v215, v158, v159);
								continue 'l13;
							} else {
								(v112, v113) = (v158, v159);
								break 'b18;
							}
						} else {
							(v112, v113) = (v108, v109);
							break 'b18;
						}
					} else {
						(v112, v113) = (v108, v109);
						break 'b18;
					}
				}
				v114 = bic_r(v36, v112);
				v115 = bsl_r(v114, splat(if true { u32::MAX } else { 0 }), v113);
				v55 = v115;
				break 'b8;
			}
		} else {
			v55 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v55;
}

