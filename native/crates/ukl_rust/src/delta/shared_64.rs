//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_size`'s chunk of every lane.
pub(super) unsafe fn ic07c7abd89fd0a53(cx: Cx) {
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
	i5a7b4716c2ac4d50(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_reads_none`, called.
pub(super) unsafe extern "C" fn ic0a97857d6b3c425(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v2: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `chains_finish_inner`, called.
pub(super) unsafe extern "C" fn ic0b3dee8fc08f4fe(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v165: u32;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v186: u32;
	let mut v187: bool;
	let mut v238: bool;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v288: R<2>;
	let mut v289: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: bool;
	let mut v290: bool;
	let mut v203: u32;
	let mut v207: u32;
	let mut v208: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v258: u32;
	let mut v263: u32;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v338: R<2>;
	let mut v339: u32;
	let mut v226: bool;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: u32;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v310: u32;
	let mut v312: bool;
	let mut v340: bool;
	let mut v231: R<2>;
	let mut v233: u32;
	let mut v277: u32;
	let mut v315: bool;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v349: u32;
	let mut v353: u32;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v380: bool;
	let mut v285: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v395: u32;
	let mut v398: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v335: u32;
	let mut v370: u32;
	let mut v415: bool;
	let mut v426: R<2>;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v555: u32;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v433: bool;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v568: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v543: u32;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v446: u32;
	let mut v450: u32;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v464: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v470: u32;
	let mut v585: u32;
	let mut v588: u32;
	let mut v592: u32;
	let mut v596: u32;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v604: R<2>;
	let mut v605: i64;
	let mut v606: i32;
	let mut v607: i64;
	let mut v608: u32;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v913: u64;
	let mut v914: u32;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v632: bool;
	let mut v646: R<2>;
	let mut v647: u32;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v955: u64;
	let mut v957: u32;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: bool;
	let mut v540: u32;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v656: bool;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v910: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v521: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v527: R<2>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v664: u32;
	let mut v669: u32;
	let mut v673: u32;
	let mut v674: u32;
	let mut v678: u32;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v692: u32;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v698: u32;
	let mut v533: bool;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v538: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: bool;
	let mut v720: u64;
	let mut v721: u32;
	let mut v724: R<2>;
	let mut v725: u32;
	let mut v726: R<2>;
	let mut v907: u32;
	let mut v727: bool;
	let mut v755: bool;
	let mut v729: R<2>;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v730: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v741: R<2>;
	let mut v744: u64;
	let mut v745: u32;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: u32;
	let mut v750: R<2>;
	let mut v751: u32;
	let mut v753: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v791: R<2>;
	let mut v793: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v767: bool;
	let mut v870: R<2>;
	let mut v871: u32;
	let mut v872: R<2>;
	let mut v807: R<2>;
	let mut v809: R<2>;
	let mut v814: bool;
	let mut v775: u32;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v873: bool;
	let mut v819: u32;
	let mut v820: u32;
	let mut v821: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v827: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v875: R<2>;
	let mut v833: bool;
	let mut v834: R<2>;
	let mut v837: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v787: u32;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v838: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v849: R<2>;
	let mut v896: u32;
	let mut v899: R<2>;
	let mut v901: R<4>;
	let mut v902: R<2>;
	let mut v850: bool;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v863: R<2>;
	let mut v865: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(44544), v27[0], v27[1]);
	v91 = (fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = i21caf6f2fed31640(cx, fp.wrapping_add(44544), v27[0], v27[1], a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = i7ae4700ab417ae6a(cx, fp.wrapping_add(44544), v27[0], v27[1], v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v114 = v113.wrapping_add(360u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v27, v135);
			v137 = bic_r(v27, v136);
			v138 = any(&v137);
			if v138 {
				v141 = cne_r(v128, splat(0u32 as u32));
				v142 = and_r(v137, v141);
				v143 = orr_r(v136, v142);
				v144 = bic_r(v137, v143);
				v145 = any(&v144);
				if v145 {
					v148 = (fp as u64).wrapping_add(26880);
					i236a1669afbe74aa(cx, fp.wrapping_add(44544), v144[0], v144[1], v88, v105);
					v150 = (fp as u64).wrapping_add(59392);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = ifb64803d849ff25c(cx, fp.wrapping_add(44544), v144[0], v144[1], v88, v155);
					v157 = if79c07d39ee8d36f(cx, fp.wrapping_add(44544), v144[0], v144[1], v88, v105);
					v159 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v160 = v156.wrapping_add(504u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					(v164, v165) = (v144, 0u32);
					'l12: loop {
						'b17: {
							v166 = any(&v164);
							if v166 {
								v169 = splat(if ((v165 < v157)) { u32::MAX } else { 0 });
								v170 = and_r(v164, v169);
								v171 = any(&v170);
								if v171 {
									'b22: {
										v175 = 2784u32.wrapping_add(16u32.wrapping_mul(v165));
										v178 = (((v156.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
										v182 = (((v156.wrapping_add(((v175.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v186 = (((v156.wrapping_add(((v175.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v187 = (v186 == 0u32);
										if v187 {
											v191 = bsl_r(v170, splat(if ((v182 > 0u32)) { u32::MAX } else { 0 }), splat(if v187 { u32::MAX } else { 0 }));
											v194 = v191;
											break 'b22;
										} else {
											v194 = splat(if v187 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									'b34: {
										v195 = v194;
										v196 = and_r(v170, v195);
										v197 = any(&v196);
										if v197 {
											'b39: {
												v203 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v178)) as u64))) as u64)) as *const u32).read_unaligned();
												v207 = (((v156.wrapping_add(((v203.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (v207 != 0u32);
												v209 = splat(if v208 { u32::MAX } else { 0 });
												v210 = and_r(v196, v209);
												v211 = any(&v210);
												if v211 {
													v226 = ie743a79a1ae80d14(cx, fp.wrapping_add(44544), v210[0], v210[1], v156, v203);
													v227 = bsl_r(v210, splat(if v226 { u32::MAX } else { 0 }), splat(if v208 { u32::MAX } else { 0 }));
													v230 = v227;
													break 'b39;
												} else {
													v230 = splat(if v208 { u32::MAX } else { 0 });
													break 'b39;
												}
											}
											v231 = bsl_r(v196, v230, splat(if false { u32::MAX } else { 0 }));
											v214 = v231;
											break 'b34;
										} else {
											v214 = splat(if false { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v217 = v156.wrapping_add(((v175.wrapping_add(8u32) as u64)));
									v218 = v214;
									v219 = bic_r(v170, v218);
									v221 = (words2(bsl_r(v219, splat(0u32 as u32), splat(1u32 as u32)))[first(&v170) & 7] as u32);
									(((v217 as u64)) as *mut u32).write_unaligned(v221);
									v223 = bic_r(v170, v143);
									v224 = any(&v223);
									if v224 {
										v233 = v165.wrapping_add(1u32);
										(v164, v165) = (v223, v233);
										continue 'l12;
									} else {
										(v236, v237) = (v144, 0u32);
										break 'b17;
									}
								} else {
									(v236, v237) = (v144, 0u32);
									break 'b17;
								}
							} else {
								(v236, v237) = (v144, 0u32);
								break 'b17;
							}
						}
						'l17: loop {
							'b25: {
								v238 = any(&v236);
								if v238 {
									v241 = splat(if ((v237 < v157)) { u32::MAX } else { 0 });
									v242 = and_r(v236, v241);
									v243 = any(&v242);
									if v243 {
										'b35: {
											v247 = 2784u32.wrapping_add(16u32.wrapping_mul(v237));
											v250 = v156.wrapping_add(((v247.wrapping_add(8u32) as u64)));
											v251 = (((v250 as u64)) as *const u32).read_unaligned();
											v253 = (((v251 & 1u32)) != 0u32);
											if v253 {
												v258 = (((v156.wrapping_add(((v247 as u64))) as u64)) as *const u32).read_unaligned();
												v263 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v258)) as u64))) as u64)) as *const u32).read_unaligned();
												v267 = (((v156.wrapping_add(((v263.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v268 = ife01a88414be7ad0(cx, fp.wrapping_add(46592), v242[0], v242[1], v156, v157, v159, v267, v267);
												v269 = bsl_r(v242, splat(if v268 { u32::MAX } else { 0 }), splat(if v253 { u32::MAX } else { 0 }));
												v272 = v269;
												break 'b35;
											} else {
												v272 = splat(if v253 { u32::MAX } else { 0 });
												break 'b35;
											}
										}
										'b48: {
											v273 = v272;
											v274 = and_r(v242, v273);
											v275 = any(&v274);
											if v275 {
												v277 = (((v250 as u64)) as *const u32).read_unaligned();
												(((v250 as u64)) as *mut u32).write_unaligned(((v277 | 2u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v282 = bic_r(v242, v143);
										v283 = any(&v282);
										if v283 {
											v285 = v237.wrapping_add(1u32);
											(v236, v237) = (v282, v285);
											continue 'l17;
										} else {
											(v288, v289) = (v144, 0u32);
											break 'b25;
										}
									} else {
										(v288, v289) = (v144, 0u32);
										break 'b25;
									}
								} else {
									(v288, v289) = (v144, 0u32);
									break 'b25;
								}
							}
							'l25: loop {
								'b38: {
									v290 = any(&v288);
									if v290 {
										v293 = splat(if ((v289 < v157)) { u32::MAX } else { 0 });
										v294 = and_r(v288, v293);
										v295 = any(&v294);
										if v295 {
											'b49: {
												v299 = 2784u32.wrapping_add(16u32.wrapping_mul(v289));
												v303 = (((v156.wrapping_add(((v299.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v304 = (v303 == 0u32);
												v305 = splat(if v304 { u32::MAX } else { 0 });
												v306 = and_r(v294, v305);
												v310 = (((base_on(&v306, (v156.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v312 = (v304 & ((v310 > 0u32)));
												if v312 {
													v315 = i7d0599704336480f(cx, fp.wrapping_add(44544), v294[0], v294[1], v156, v157, v159, v289);
													v316 = bsl_r(v294, splat(if v315 { u32::MAX } else { 0 }), splat(if v312 { u32::MAX } else { 0 }));
													v319 = v316;
													break 'b49;
												} else {
													v319 = splat(if v312 { u32::MAX } else { 0 });
													break 'b49;
												}
											}
											'b61: {
												v320 = v319;
												v321 = and_r(v294, v320);
												v322 = any(&v321);
												if v322 {
													v326 = v156.wrapping_add(((v299.wrapping_add(8u32) as u64)));
													v327 = (((v326 as u64)) as *const u32).read_unaligned();
													(((v326 as u64)) as *mut u32).write_unaligned(((v327 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v332 = bic_r(v294, v143);
											v333 = any(&v332);
											if v333 {
												v335 = v289.wrapping_add(1u32);
												(v288, v289) = (v332, v335);
												continue 'l25;
											} else {
												(v338, v339) = (v144, 0u32);
												break 'b38;
											}
										} else {
											(v338, v339) = (v144, 0u32);
											break 'b38;
										}
									} else {
										(v338, v339) = (v144, 0u32);
										break 'b38;
									}
								}
								'l38: loop {
									'b52: {
										v340 = any(&v338);
										if v340 {
											v343 = splat(if ((v339 < v157)) { u32::MAX } else { 0 });
											v344 = and_r(v338, v343);
											v345 = any(&v344);
											if v345 {
												'b62: {
													v349 = 2784u32.wrapping_add(16u32.wrapping_mul(v339));
													v353 = (((v156.wrapping_add(((v349.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v356 = splat(if ((((v353 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v357 = and_r(v344, v356);
													v358 = any(&v357);
													if v358 {
														(((v156.wrapping_add(((v349.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v367 = bic_r(v344, v143);
												v368 = any(&v367);
												if v368 {
													v370 = v339.wrapping_add(1u32);
													(v338, v339) = (v367, v370);
													continue 'l38;
												} else {
													(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v380 = any(&v373);
											if v380 {
												v389 = splat(if ((v374 < v157)) { u32::MAX } else { 0 });
												v390 = and_r(v373, v389);
												v391 = any(&v390);
												if v391 {
													'b75: {
														v395 = 2784u32.wrapping_add(16u32.wrapping_mul(v374));
														v398 = (((v156.wrapping_add(((v395 as u64))) as u64)) as *const u32).read_unaligned();
														v402 = (((v156.wrapping_add(((v395.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v406 = (((v156.wrapping_add(((v395.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v408 = splat(if ((v406 != 0u32)) { u32::MAX } else { 0 });
														v409 = and_r(v390, v408);
														v410 = bic_r(v390, v409);
														v411 = bic_r(v410, v143);
														v412 = any(&v411);
														if v412 {
															v415 = i37e018922beacfdc(cx, fp.wrapping_add(44544), v411[0], v411[1], v156, v157, v159, v374);
															(v426, v427, v428, v429, v430, v431, v432) = (v411, 0u32, v375, v376, v377, v378, v379);
															'l74: loop {
																v433 = any(&v426);
																if v433 {
																	v436 = splat(if ((v427 < v402)) { u32::MAX } else { 0 });
																	v437 = and_r(v426, v436);
																	v438 = any(&v437);
																	if v438 {
																		'b100: {
																			'b96: {
																				v446 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v398.wrapping_add(v427))) as u64))) as u64)) as *const u32).read_unaligned();
																				v450 = (((v156.wrapping_add(((v446.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v452 = splat(if ((v450 == 0u32)) { u32::MAX } else { 0 });
																				v453 = and_r(v437, v452);
																				v454 = bic_r(v437, v453);
																				v456 = splat(if ((v450 == 2u32)) { u32::MAX } else { 0 });
																				v457 = and_r(v454, v456);
																				v458 = bsl_r(v457, splat(3u32 as u32), splat(0u32 as u32));
																				v459 = orr_r(v453, v457);
																				v460 = bic_r(v454, v459);
																				v464 = (((base_on(&v460, (v156.wrapping_add(((v446.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v466 = splat(if ((v464 == 4294967295u32)) { u32::MAX } else { 0 });
																				v467 = bic_r(v460, v466);
																				v470 = (words2(bsl_r(v460, bsl_r(v467, splat(2u32 as u32), splat(1u32 as u32)), v458))[first(&v437) & 7] as u32);
																				if v415 {
																					if ((v470 == 3u32)) {
																						(v479, v480, v481, v482, v483) = (v428, v429, v430, v431, v432);
																						break 'b100;
																					} else {
																						break 'b96;
																					}
																				} else {
																					break 'b96;
																				}
																			}
																			if v438 {
																				'b114: {
																					if ((v470 == 0u32)) {
																						v491 = bsl_r(v437, add_r(v428, splat(1u32 as u32)), v428);
																						(v495, v496, v497, v498) = (v491, v429, v430, v431);
																						break 'b114;
																					} else {
																						if ((v470 == 1u32)) {
																							v502 = bsl_r(v437, add_r(v429, splat(1u32 as u32)), v429);
																							(v495, v496, v497, v498) = (v428, v502, v430, v431);
																							break 'b114;
																						} else {
																							if ((v470 == 2u32)) {
																								v507 = bsl_r(v437, add_r(v430, splat(1u32 as u32)), v430);
																								(v495, v496, v497, v498) = (v428, v429, v507, v431);
																								break 'b114;
																							} else {
																								v510 = bsl_r(v437, add_r(v431, splat(1u32 as u32)), v431);
																								(v495, v496, v497, v498) = (v428, v429, v430, v510);
																								break 'b114;
																							}
																						}
																					}
																				}
																				'b129: {
																					v499 = (v470 == 2u32);
																					if v499 {
																						'b132: {
																							v516 = (((v156.wrapping_add(((v446.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v520 = (((v156.wrapping_add(((v446.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v521 = (v516 == v520);
																							v522 = splat(if v521 { u32::MAX } else { 0 });
																							v523 = bic_r(v437, v522);
																							v524 = any(&v523);
																							if v524 {
																								v533 = ife01a88414be7ad0(cx, fp.wrapping_add(46592), v523[0], v523[1], v156, v157, v159, v516, v520);
																								v534 = bsl_r(v523, splat(if v533 { u32::MAX } else { 0 }), splat(if v521 { u32::MAX } else { 0 }));
																								v537 = v534;
																								break 'b132;
																							} else {
																								v537 = splat(if v521 { u32::MAX } else { 0 });
																								break 'b132;
																							}
																						}
																						v538 = bsl_r(v437, v537, splat(if v499 { u32::MAX } else { 0 }));
																						v527 = v538;
																						break 'b129;
																					} else {
																						v527 = splat(if v499 { u32::MAX } else { 0 });
																						break 'b129;
																					}
																				}
																				v528 = v527;
																				v529 = and_r(v437, v528);
																				v531 = bsl_r(v529, add_r(v432, splat(1u32 as u32)), v432);
																				(v479, v480, v481, v482, v483) = (v495, v496, v497, v498, v531);
																				break 'b100;
																			} else {
																				(v479, v480, v481, v482, v483) = (v428, v429, v430, v431, v432);
																				break 'b100;
																			}
																		}
																		v484 = bic_r(v437, v143);
																		v485 = any(&v484);
																		if v485 {
																			v540 = v427.wrapping_add(1u32);
																			(v426, v427, v428, v429, v430, v431, v432) = (v484, v540, v479, v480, v481, v482, v483);
																			continue 'l74;
																		} else {
																			(v418, v419, v420, v421, v422) = (v479, v480, v481, v482, v483);
																			break 'b75;
																		}
																	} else {
																		(v418, v419, v420, v421, v422) = (v428, v429, v430, v431, v432);
																		break 'b75;
																	}
																} else {
																	(v418, v419, v420, v421, v422) = (v428, v429, v430, v431, v432);
																	break 'b75;
																}
															}
														} else {
															(v418, v419, v420, v421, v422) = (v375, v376, v377, v378, v379);
															break 'b75;
														}
													}
													v423 = bic_r(v390, v143);
													v424 = any(&v423);
													if v424 {
														v543 = v374.wrapping_add(1u32);
														(v373, v374, v375, v376, v377, v378, v379) = (v423, v543, v418, v419, v420, v421, v422);
														continue 'l52;
													} else {
														(v382, v383, v384, v385, v386) = (v418, v419, v420, v422, v421);
														break 'b65;
													}
												} else {
													(v382, v383, v384, v385, v386) = (v375, v376, v377, v379, v378);
													break 'b65;
												}
											} else {
												(v382, v383, v384, v385, v386) = (v375, v376, v377, v379, v378);
												break 'b65;
											}
										}
										if v145 {
											v547 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v382));
											v549 = add_r(v547, mul_r(splat(4u32 as u32), v383));
											v551 = add_r(v549, mul_r(splat(4u32 as u32), v384));
											(v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v385, splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v568 = any(&v554);
													if v568 {
														v579 = splat(if ((v555 < v157)) { u32::MAX } else { 0 });
														v580 = and_r(v554, v579);
														v581 = any(&v580);
														if v581 {
															'b97: {
																v585 = 2784u32.wrapping_add(16u32.wrapping_mul(v555));
																v588 = (((v156.wrapping_add(((v585 as u64))) as u64)) as *const u32).read_unaligned();
																v592 = (((v156.wrapping_add(((v585.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v596 = (((v156.wrapping_add(((v585.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v598 = splat(if ((v596 != 0u32)) { u32::MAX } else { 0 });
																v599 = and_r(v580, v598);
																v600 = any(&v599);
																if v600 {
																	v604 = bsl_r(v599, add_r(v556, splat(1u32 as u32)), v556);
																	v605 = ic7341621d02d45f5(cx, fp.wrapping_add(44544), v599[0], v599[1], v88, v153, v555, 0u32);
																	v606 = (v605 as i32);
																	v607 = ic7341621d02d45f5(cx, fp.wrapping_add(44544), v599[0], v599[1], v88, v153, v555, 1u32);
																	v608 = (v607 as u32);
																	v609 = ceq_r(v557, splat(0u32 as u32));
																	v611 = orr_r(v609, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(splat(v606 as u32).0[r]), vreinterpretq_s32_u32(v558.0[r])); r += 1; } R(_o) }));
																	v612 = ceq_r(splat(v606 as u32), v558);
																	v616 = orr_r(v611, and_r(v612, clt_r(splat(v608 as u32), v559)));
																	v617 = and_r(v599, v616);
																	v618 = bsl_r(v617, splat(v606 as u32), v558);
																	v619 = bsl_r(v617, splat(v608 as u32), v559);
																	v620 = bsl_r(v617, splat(v596 as u32), v557);
																	(v623, v624, v625, v626, v627) = (v599, v604, v620, v618, v619);
																	break 'b97;
																} else {
																	(v623, v624, v625, v626, v627) = (v58, v556, v557, v558, v559);
																	break 'b97;
																}
															}
															'b111: {
																v628 = bic_r(v580, v623);
																v629 = bic_r(v628, v143);
																v630 = any(&v629);
																if v630 {
																	v632 = i37e018922beacfdc(cx, fp.wrapping_add(44544), v629[0], v629[1], v156, v157, v159, v555);
																	(v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v629, 0u32, v560, v561, v562, v563, v564, v565, v566, v567);
																	'l110: loop {
																		v656 = any(&v646);
																		if v656 {
																			v659 = splat(if ((v647 < v592)) { u32::MAX } else { 0 });
																			v660 = and_r(v646, v659);
																			v661 = any(&v660);
																			if v661 {
																				'b136: {
																					'b135: {
																						v664 = v588.wrapping_add(v647);
																						v669 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v664)) as u64))) as u64)) as *const u32).read_unaligned();
																						v673 = (((v156.wrapping_add(((v669.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v674 = v669.wrapping_add(48u32);
																						v678 = (((v156.wrapping_add(((v669.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v680 = splat(if ((v678 == 0u32)) { u32::MAX } else { 0 });
																						v681 = and_r(v660, v680);
																						v682 = bic_r(v660, v681);
																						v684 = splat(if ((v678 == 2u32)) { u32::MAX } else { 0 });
																						v685 = and_r(v682, v684);
																						v686 = bsl_r(v685, splat(3u32 as u32), splat(0u32 as u32));
																						v687 = orr_r(v681, v685);
																						v688 = bic_r(v682, v687);
																						v692 = (((base_on(&v688, (v156.wrapping_add(((v669.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v694 = splat(if ((v692 == 4294967295u32)) { u32::MAX } else { 0 });
																						v695 = bic_r(v688, v694);
																						v698 = (words2(bsl_r(v688, bsl_r(v695, splat(2u32 as u32), splat(1u32 as u32)), v686))[first(&v660) & 7] as u32);
																						if v632 {
																							if ((v698 == 3u32)) {
																								(v707, v708, v709, v710, v711, v712, v713, v714) = (v648, v649, v650, v651, v652, v653, v654, v655);
																								break 'b136;
																							} else {
																								break 'b135;
																							}
																						} else {
																							break 'b135;
																						}
																					}
																					if v661 {
																						v720 = v156.wrapping_add(((v669.wrapping_add(8u32) as u64)));
																						v721 = (((v720 as u64)) as *const u32).read_unaligned();
																						(v724, v725, v726) = (v660, 0u32, splat(4294967295u32 as u32));
																						'l141: loop {
																							'b146: {
																								v727 = any(&v724);
																								if v727 {
																									'b147: {
																										v755 = (v725 < 8u32);
																										if v755 {
																											v759 = bsl_r(v724, ceq_r(v726, splat(4294967295u32 as u32)), splat(if v755 { u32::MAX } else { 0 }));
																											v762 = v759;
																											break 'b147;
																										} else {
																											v762 = splat(if v755 { u32::MAX } else { 0 });
																											break 'b147;
																										}
																									}
																									v763 = v762;
																									v764 = and_r(v724, v763);
																									v765 = any(&v764);
																									if v765 {
																										'b160: {
																											v767 = (v721 != 0u32);
																											if v767 {
																												v775 = (((v156.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v725))) as u64))) as u64)) as *const u32).read_unaligned();
																												v777 = bsl_r(v764, splat(if ((v775 == v721)) { u32::MAX } else { 0 }), splat(if v767 { u32::MAX } else { 0 }));
																												v780 = v777;
																												break 'b160;
																											} else {
																												v780 = splat(if v767 { u32::MAX } else { 0 });
																												break 'b160;
																											}
																										}
																										v781 = v780;
																										v782 = and_r(v764, v781);
																										v783 = bsl_r(v782, splat(v725 as u32), v726);
																										v784 = bic_r(v764, v143);
																										v785 = any(&v784);
																										if v785 {
																											v787 = v725.wrapping_add(1u32);
																											(v724, v725, v726) = (v784, v787, v783);
																											continue 'l141;
																										} else {
																											v729 = v783;
																											break 'b146;
																										}
																									} else {
																										v729 = v726;
																										break 'b146;
																									}
																								} else {
																									v729 = v726;
																									break 'b146;
																								}
																							}
																							'b152: {
																								v730 = bic_r(v660, v143);
																								if any(&v730) { (((v156.wrapping_add(((v669.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v729)[last(&v730)] as u32)); }
																								v735 = ceq_r(v729, splat(4294967295u32 as u32));
																								v736 = (v698 == 0u32);
																								v738 = and_r(v735, splat(if v736 { u32::MAX } else { 0 }));
																								v739 = and_r(v730, v738);
																								v741 = bsl_r(v739, add_r(v648, splat(1u32 as u32)), v648);
																								v744 = v156.wrapping_add(((v669.wrapping_add(28u32) as u64)));
																								v745 = (((base_on(&v730, (v744 as u64)) as u64)) as *const u32).read_unaligned();
																								v747 = cgt_r(splat(v745 as u32), v649);
																								v748 = and_r(v730, v747);
																								v749 = (((base_on(&v748, (v744 as u64)) as u64)) as *const u32).read_unaligned();
																								v750 = bsl_r(v748, splat(v749 as u32), v649);
																								v751 = i845122a0d6174191(cx, fp.wrapping_add(44544), v730[0], v730[1], v156, v669);
																								v753 = bsl_r(v730, add_r(v650, splat(v751 as u32)), v650);
																								if v736 {
																									v791 = bsl_r(v730, add_r(v651, splat(1u32 as u32)), v651);
																									v793 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v651));
																									{ let i = words2(v793); stj_u32(v730, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v800, v801, v802, v803, v804) = (v791, v652, v653, v654, v655);
																									break 'b152;
																								} else {
																									if ((v698 == 1u32)) {
																										v807 = bsl_r(v730, add_r(v652, splat(1u32 as u32)), v652);
																										v809 = add_r(v547, mul_r(splat(4u32 as u32), v652));
																										{ let i = words2(v809); stj_u32(v730, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v800, v801, v802, v803, v804) = (v651, v807, v653, v654, v655);
																										break 'b152;
																									} else {
																										'b165: {
																											v814 = (v698 == 2u32);
																											if v814 {
																												'b171: {
																													v819 = (((base_on(&v730, (v156.wrapping_add(((v674.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v820 = (((base_on(&v730, (v720 as u64)) as u64)) as *const u32).read_unaligned();
																													v821 = (v819 == v820);
																													v822 = splat(if v821 { u32::MAX } else { 0 });
																													v823 = bic_r(v730, v822);
																													v824 = any(&v823);
																													if v824 {
																														v833 = ife01a88414be7ad0(cx, fp.wrapping_add(46592), v823[0], v823[1], v156, v157, v159, v819, v820);
																														v834 = bsl_r(v823, splat(if v833 { u32::MAX } else { 0 }), splat(if v821 { u32::MAX } else { 0 }));
																														v837 = v834;
																														break 'b171;
																													} else {
																														v837 = splat(if v821 { u32::MAX } else { 0 });
																														break 'b171;
																													}
																												}
																												v838 = bsl_r(v730, v837, splat(if v814 { u32::MAX } else { 0 }));
																												v827 = v838;
																												break 'b165;
																											} else {
																												v827 = splat(if v814 { u32::MAX } else { 0 });
																												break 'b165;
																											}
																										}
																										'b178: {
																											v828 = v827;
																											v829 = and_r(v730, v828);
																											v830 = bic_r(v730, v828);
																											v831 = any(&v829);
																											if v831 {
																												v841 = bsl_r(v829, add_r(v653, splat(1u32 as u32)), v653);
																												v843 = add_r(v549, mul_r(splat(4u32 as u32), v653));
																												{ let i = words2(v843); stj_u32(v829, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v849 = v841;
																												break 'b178;
																											} else {
																												v849 = v653;
																												break 'b178;
																											}
																										}
																										v850 = any(&v830);
																										if v850 {
																											if v814 {
																												v855 = bsl_r(v830, add_r(v654, splat(1u32 as u32)), v654);
																												v857 = add_r(v549, mul_r(splat(4u32 as u32), v654));
																												{ let i = words2(v857); stj_u32(v830, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v800, v801, v802, v803, v804) = (v651, v652, v849, v855, v655);
																												break 'b152;
																											} else {
																												v863 = bsl_r(v830, add_r(v655, splat(1u32 as u32)), v655);
																												v865 = add_r(v551, mul_r(splat(4u32 as u32), v655));
																												{ let i = words2(v865); stj_u32(v830, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v800, v801, v802, v803, v804) = (v651, v652, v849, v654, v863);
																												break 'b152;
																											}
																										} else {
																											(v800, v801, v802, v803, v804) = (v651, v652, v849, v654, v655);
																											break 'b152;
																										}
																									}
																								}
																							}
																							(v870, v871, v872) = (v730, 0u32, splat(v674 as u32));
																							'l157: loop {
																								'b170: {
																									v873 = any(&v870);
																									if v873 {
																										v878 = splat(if ((v871 < v673)) { u32::MAX } else { 0 });
																										v879 = and_r(v870, v878);
																										v880 = any(&v879);
																										if v880 {
																											v883 = add_r(v872, splat(8u32 as u32));
																											v886 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v879, v883), 1);
																											v891 = bsl_r(v879, add_r(v872, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v886)))), v872);
																											v892 = bic_r(v879, v143);
																											v893 = any(&v892);
																											if v893 {
																												v896 = v871.wrapping_add(1u32);
																												(v870, v871, v872) = (v892, v896, v891);
																												continue 'l157;
																											} else {
																												v875 = v891;
																												break 'b170;
																											}
																										} else {
																											v875 = v872;
																											break 'b170;
																										}
																									} else {
																										v875 = v872;
																										break 'b170;
																									}
																								}
																								if v632 {
																									v899 = add_r(v875, splat(12u32 as u32));
																									v901 = add64(splat64(v156 as u64), cat_w(v899, R([vdupq_n_u32(0); 2])));
																									v902 = ld_u32(base_on(&v730, 0u64.wrapping_add((v156 as u64))), ix_on(v730, v899), 1);
																									{ let i = words2(v899); stj_u32(v730, orr_r(v902, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v707, v708, v709, v710, v711, v712, v713, v714) = (v741, v750, v753, v800, v801, v802, v803, v804);
																									break 'b136;
																								} else {
																									(v707, v708, v709, v710, v711, v712, v713, v714) = (v741, v750, v753, v800, v801, v802, v803, v804);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v707, v708, v709, v710, v711, v712, v713, v714) = (v648, v649, v650, v651, v652, v653, v654, v655);
																						break 'b136;
																					}
																				}
																				v715 = bic_r(v660, v143);
																				v716 = any(&v715);
																				if v716 {
																					v907 = v647.wrapping_add(1u32);
																					(v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v715, v907, v707, v708, v709, v710, v711, v712, v713, v714);
																					continue 'l110;
																				} else {
																					(v635, v636, v637, v638, v639, v640, v641, v642) = (v707, v708, v709, v710, v711, v712, v713, v714);
																					break 'b111;
																				}
																			} else {
																				(v635, v636, v637, v638, v639, v640, v641, v642) = (v648, v649, v650, v651, v652, v653, v654, v655);
																				break 'b111;
																			}
																		} else {
																			(v635, v636, v637, v638, v639, v640, v641, v642) = (v648, v649, v650, v651, v652, v653, v654, v655);
																			break 'b111;
																		}
																	}
																} else {
																	(v635, v636, v637, v638, v639, v640, v641, v642) = (v560, v561, v562, v563, v564, v565, v566, v567);
																	break 'b111;
																}
															}
															v643 = bic_r(v580, v143);
															v644 = any(&v643);
															if v644 {
																v910 = v555.wrapping_add(1u32);
																(v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567) = (v643, v910, v624, v625, v626, v627, v635, v636, v637, v638, v639, v640, v641, v642);
																continue 'l76;
															} else {
																(v570, v571, v572, v573, v574, v575, v576) = (v624, v636, v635, v637, v625, v626, v627);
																break 'b87;
															}
														} else {
															(v570, v571, v572, v573, v574, v575, v576) = (v556, v561, v560, v562, v557, v558, v559);
															break 'b87;
														}
													} else {
														(v570, v571, v572, v573, v574, v575, v576) = (v556, v561, v560, v562, v557, v558, v559);
														break 'b87;
													}
												}
												if v145 {
													'b105: {
														v913 = v156.wrapping_add(476u64);
														v914 = i534cded068a0c619(cx, fp.wrapping_add(44544), v144[0], v144[1], v156, v157);
														(((v913 as u64)) as *mut u32).write_unaligned(v914);
														(((v156.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v570)[last(&v144)] as u32));
														(((v156.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v571)[last(&v144)] as u32));
														(((v156.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v382)[last(&v144)] as u32));
														(((v160 as u64)) as *mut u32).write_unaligned(v161);
														(((v156.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v383)[last(&v144)] as u32));
														(((v156.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v547)[last(&v144)] as u32));
														(((v156.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v384)[last(&v144)] as u32));
														(((v156.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v549)[last(&v144)] as u32));
														(((v156.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v144)] as u32));
														(((v156.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v551)[last(&v144)] as u32));
														(((v156.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v572)[last(&v144)] as u32));
														(((v156.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v385)[last(&v144)] as u32));
														(((v156.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v573)[last(&v144)] as u32));
														v942 = cne_r(v574, splat(0u32 as u32));
														v943 = and_r(v144, v942);
														v944 = any(&v943);
														if v944 {
															(((v156.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v574)[last(&v943)] as u32));
															(((v156.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v575)[last(&v943)] as i32));
															(((v156.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v576)[last(&v943)] as u32));
															break 'b105;
														} else {
															break 'b105;
														}
													}
													v955 = v113.wrapping_add(412u64);
													v957 = (((v156.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
													(((v955 as u64)) as *mut u32).write_unaligned(v957.wrapping_sub(320u32));
													v961 = cne_r(v570, splat(0u32 as u32));
													v962 = and_r(v144, v961);
													v963 = any(&v962);
													if v963 {
														(((v114 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v574))[last(&v962)] as u32));
														return ;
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
									}
								}
							}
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
}

/// `cands_of`, called.
pub(super) unsafe extern "C" fn ic0d080f329c47df1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v27: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<4>;
	let mut v35: u64;
	let mut v49: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v52: R<4>;
	let mut v56: u64;
	let mut v65: bool;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: u64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v86: R<4>;
	let mut v90: R<4>;
	let mut v104: R<2>;
	let mut v102: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v14 = (((a1 as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = (v14 == 4294967295u32);
		if v17 {
			v27 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b8: {
				v20 = fla((fp as u64).wrapping_add(19200), 80);
				v21 = (l64(a0)[first(&v0) & 7] as u64);
				v23 = eq64(a0, splat64(v21 as u64));
				v24 = bic_r(v0, v23);
				v25 = any(&v24);
				if v25 {
					{ let c0: R<2> = splat(v14 as u32); iad622de0e857b3e1(cx, fp.wrapping_add(22528), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
					v31 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v0, 80);
					break 'b8;
				} else {
					i31b3a3c2fac97994(cx, fp.wrapping_add(22528), v0[0], v0[1], v21, v14);
					v35 = (fp as u64).wrapping_add(31232);
					cpy(at((fp as u64).wrapping_add(19200), iota(0), 80), [(v35 as u64); 8], &v0, 80);
					break 'b8;
				}
			}
			v39 = ld_u32(((fp as u64).wrapping_add(19200).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v27 = v39;
			break 'b3;
		}
	}
	'b9: {
		if ((v16 == 4294967295u32)) {
			v49 = splat(0u32 as u32);
			break 'b9;
		} else {
			'b13: {
				v42 = fla((fp as u64).wrapping_add(19200), 80);
				v43 = (l64(a0)[first(&v0) & 7] as u64);
				v45 = eq64(a0, splat64(v43 as u64));
				v46 = bic_r(v0, v45);
				v47 = any(&v46);
				if v47 {
					{ let c0: R<2> = splat(v16 as u32); iad622de0e857b3e1(cx, fp.wrapping_add(22528), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
					v52 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v0, 80);
					break 'b13;
				} else {
					i31b3a3c2fac97994(cx, fp.wrapping_add(22528), v0[0], v0[1], v43, v16);
					v56 = (fp as u64).wrapping_add(31232);
					cpy(at((fp as u64).wrapping_add(19200), iota(0), 80), [(v56 as u64); 8], &v0, 80);
					break 'b13;
				}
			}
			v60 = ld_u32(((fp as u64).wrapping_add(19200).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v49 = v60;
			break 'b9;
		}
	}
	(v62, v63, v64) = (v0, splat(v16 as u32), splat(0u32 as u32));
	'l12: loop {
		'b18: {
			v65 = any(&v62);
			if v65 {
				v68 = cne_r(v63, splat(4294967295u32 as u32));
				v71 = and_r(v68, cne_r(v63, splat(v14 as u32)));
				v72 = and_r(v62, v71);
				v73 = any(&v72);
				if v73 {
					'b23: {
						v76 = fla((fp as u64).wrapping_add(7168), 80);
						v77 = fla((fp as u64).wrapping_add(9728), 80);
						v78 = (l64(a0)[first(&v72) & 7] as u64);
						v80 = eq64(a0, splat64(v78 as u64));
						v81 = bic_r(v72, v80);
						v82 = any(&v81);
						if v82 {
							iad622de0e857b3e1(cx, fp.wrapping_add(13312), v72[0], v72[1], a0[0], a0[1], a0[2], a0[3], v63[0], v63[1]);
							v86 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(22016), &v72, 80);
							break 'b23;
						} else {
							icca6e903cb52d6e0(cx, fp.wrapping_add(13312), v72[0], v72[1], v78, v63[0], v63[1]);
							v90 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(22016), &v72, 80);
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v72, 80);
					v95 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v96 = ibdef143e38c1715e(cx, fp.wrapping_add(13312), v72[0], v72[1], v76[0], v76[1], v76[2], v76[3]);
					v98 = bsl_r(v72, add_r(v64, v96), v64);
					v99 = bsl_r(v72, v95, v63);
					(v62, v63, v64) = (v72, v99, v98);
					continue 'l12;
				} else {
					break 'b18;
				}
			} else {
				break 'b18;
			}
		}
		'b24: {
			if v17 {
				v104 = splat(if v17 { u32::MAX } else { 0 });
				break 'b24;
			} else {
				v102 = cne_r(v63, splat(v14 as u32));
				v104 = v102;
				break 'b24;
			}
		}
		'b27: {
			v105 = v104;
			v106 = and_r(v0, v105);
			v107 = bic_r(v0, v105);
			v108 = any(&v106);
			if v108 {
				v111 = cgt_r(v27, v49);
				v112 = bic_r(v106, v111);
				v113 = bsl_r(v112, v49, v27);
				v116 = v113;
				break 'b27;
			} else {
				v116 = splat(v8 as u32);
				break 'b27;
			}
		}
		v119 = bsl_r(v107, add_r(sub_r(v49, v27), v64), v116);
		v120 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v = splat(v14 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(v16 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = v27; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = v49; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = v119; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = and_r(v104, splat(1)); stj_u8(v0, v, |j| (((fp as u64).wrapping_add(12288).wrapping_add(640u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `order_fences_items`'s chunk of every lane.
pub(super) unsafe fn ic10bf6042d8efd04(cx: Cx) {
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
	i25d4d43fcec7a921(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `enc_join`, called.
pub(super) unsafe extern "C" fn ic11be2dc280afb79(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v272: R<4>;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: R<4>;
	let mut v35: R<4>;
	let mut v36: i64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: R<4>;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v279: u64;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v280: u64;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v133: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v179: R<4>;
	let mut v183: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v186: u32;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	v4 = k;
	v272 = fla((fp as u64).wrapping_add(0), 4);
	v273 = (fp as u64).wrapping_add(0);
	v274 = a1.wrapping_sub(v273);
	v275 = add64(v272, splat64(v274 as u64));
	v35 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v4);
	v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	v37 = fla((fp as u64).wrapping_add(13056), 88);
	v38 = add64(v37, splat64(40u64 as u64));
	v39 = (!0u64);
	v40 = (fp as u64).wrapping_add(22016);
	v41 = v40.wrapping_add(0u64);
	(((v41 as u64)) as *mut u64).write_unaligned(v39);
	v43 = v40.wrapping_add(8u64);
	(((v43 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v45 = (fp as u64).wrapping_add(15872);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v40 as u64); 8], &v4, 16);
	v48 = add64(v37, splat64(56u64 as u64));
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	(((v43 as u64)) as *mut i64).write_unaligned(v36);
	v51 = (fp as u64).wrapping_add(16384);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v40 as u64); 8], &v4, 16);
	v54 = add64(v275, splat64(640u64 as u64));
	v55 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	(v57, v58, v59, v60, v61, v62, v63, v64) = (v4, 0u32, splat64(0u64 as u64), splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v36 as u64), splat64(v36 as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v65 = any(&v57);
			if v65 {
				v79 = v58.wrapping_mul(128u32);
				v80 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v82 = clt_r(splat(v79 as u32), v80);
				v83 = and_r(v57, v82);
				v84 = any(&v83);
				if v84 {
					v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v90 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v92 = add_r(v88, mul_r(splat(v58 as u32), v90));
					v93 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v94 = sub_r(v93, splat(v79 as u32));
					v96 = clt_r(splat(128u32 as u32), v94);
					v97 = bic_r(v83, v96);
					v98 = bsl_r(v97, v94, splat(128u32 as u32));
					v101 = lda_u64(add64(v35, cat_w(v92, R([vdupq_n_u32(0); 2]))), v83);
					v105 = lda_u64(add64(v35, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v106 = fla((fp as u64).wrapping_add(18432), 4);
					v279 = (fp as u64).wrapping_add(18432);
					v110 = lda_u64(add64(v35, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v110; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v112 = fla((fp as u64).wrapping_add(18688), 4);
					v116 = lda_u64(add64(v35, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v116; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v118 = fla((fp as u64).wrapping_add(18944), 4);
					v280 = (fp as u64).wrapping_add(18944);
					v122 = lda_u64(add64(v35, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v122; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v124 = fla((fp as u64).wrapping_add(19200), 4);
					v128 = lda_u64(add64(v35, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v128; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v133 = lda_u32(add64(v35, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					sta_u64(add64(v35, cat_w(add_r(v92, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v83, v59);
					sta_u32(add64(v35, cat_w(add_r(v92, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v83, v60);
					v143 = lt64s(v101, v61);
					v144 = bic_r(v83, v143);
					v146 = bsl_w(v83, bsl_w(v144, v61, v101), v61);
					v148 = lt64s(v62, v105);
					v149 = bic_r(v83, v148);
					v151 = bsl_w(v83, bsl_w(v149, v62, v105), v62);
					v153 = lt64s(v63, v101);
					v154 = bic_r(v83, v153);
					v156 = bsl_w(v83, bsl_w(v154, v63, v101), v63);
					v157 = fla((fp as u64).wrapping_add(19712), 4);
					ib9c4a2039d54f0eb(cx, fp.wrapping_add(21504), v83[0], v83[1], v38[0], v38[1], v38[2], v38[3], v279);
					v159 = fla((fp as u64).wrapping_add(23040), 16);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((fp as u64).wrapping_add(23040), iota(0), 16), &v83, 16);
					v162 = fla((fp as u64).wrapping_add(20224), 4);
					i8279db59100aa1d9(cx, fp.wrapping_add(21504), v83[0], v83[1], v48[0], v48[1], v48[2], v48[3], v280);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((fp as u64).wrapping_add(23040), iota(0), 16), &v83, 16);
					v168 = bsl_r(v83, add_r(v60, and_r(v133, splat(65535u32 as u32))), v60);
					v169 = cat_w(v98, R([vdupq_n_u32(0); 2]));
					v170 = v105;
					v172 = sub64(v170, v101);
					v173 = { let w0 = l64(v172); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
					v179 = bsl_w(v83, add64(v59, mul64(v169, cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v173))), R([vdupq_n_u32(0); 2])))), v59);
					v183 = bsl_r(v83, orr_r(v64, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v133.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32))), v64);
					if v84 {
						v186 = v58.wrapping_add(1u32);
						(v57, v58, v59, v60, v61, v62, v63, v64) = (v83, v186, v179, v168, v146, v151, v156, v183);
						continue 'l1;
					} else {
						(v67, v68, v69, v70, v71, v72) = (v146, v151, v179, v168, v156, v183);
						break 'b6;
					}
				} else {
					(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
					break 'b6;
				}
			} else {
				(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
				break 'b6;
			}
		}
		'b11: {
			v73 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v75 = ceq_r(v73, splat(0u32 as u32));
			v76 = bic_r(v4, v75);
			v77 = any(&v76);
			if v77 {
				v189 = { let c0: R<2> = splat(0u32 as u32); i7e07dd971cfc540b(cx, fp.wrapping_add(21504), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1, c0[0], c0[1]) };
				v190 = bsl_w(v76, v189, splat64((0i64 as i64) as u64));
				v193 = v190;
				break 'b11;
			} else {
				v193 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			v194 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v196 = ceq_r(v194, splat(0u32 as u32));
			v197 = bic_r(v4, v196);
			v198 = any(&v197);
			if v198 {
				v200 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v202 = { let c0: R<2> = sub_r(v200, splat(1u32 as u32)); i7e07dd971cfc540b(cx, fp.wrapping_add(21504), v197[0], v197[1], a0[0], a0[1], a0[2], a0[3], a1, c0[0], c0[1]) };
				v203 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v204 = i51c95e7bfc9488c2(cx, fp.wrapping_add(21504), v197[0], v197[1], v193[0], v193[1], v193[2], v193[3], v202[0], v202[1], v202[2], v202[3], v203[0], v203[1]);
				v205 = bsl_w(v197, v204, splat64((0i64 as i64) as u64));
				v208 = v205;
				break 'b14;
			} else {
				v208 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64_o(add64(v35, cat_w(a2, R([vdupq_n_u32(0); 2]))), v4, v67);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v68);
		v218 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v219 = fla((fp as u64).wrapping_add(13096), 88);
		v220 = ld_u64(((fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64_o(v218, v4, v220);
		v224 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v225 = fla((fp as u64).wrapping_add(13104), 88);
		v226 = ld_u64(((fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64_o(v224, v4, v226);
		v230 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v231 = fla((fp as u64).wrapping_add(13112), 88);
		v232 = ld_u64(((fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64_o(v230, v4, v232);
		v236 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v237 = fla((fp as u64).wrapping_add(13120), 88);
		v238 = ld_u64(((fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64_o(v236, v4, v238);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v69);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v70);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v55);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v71);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v193);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v208);
		v266 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v267 = v72;
		v268 = bic_r(v4, v267);
		sta_u32_o(v266, v4, bsl_r(v268, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `ic_lower_bound`, called.
pub(super) unsafe extern "C" fn ic12ed0e1a015b720(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
				v23 = i7780d2e64be53af2(cx, fp.wrapping_add(2048), v17[0], v17[1], a0, v22[0], v22[1]);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `ow_same`, called.
pub(super) unsafe extern "C" fn ic18826346da45f2d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v22: R<2>;
	let mut v47: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), a4);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add64(a3, splat64((((v15 as u64)).wrapping_mul(4u64)) as u64));
					v34 = lda_u32(v33, v27);
					v35 = i3f4f8988b42066d0(cx, fp.wrapping_add(9728), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v34[0], v34[1]);
					v36 = lda_u32(v33, v27);
					v37 = i3f4f8988b42066d0(cx, fp.wrapping_add(9728), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v36[0], v36[1]);
					v39 = ne64(v35, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v47 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `semi_change_clear_items_inner`, called.
pub(super) unsafe extern "C" fn ic1bbaee804d382e0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i424a2b8e5cc3adbc(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_value`, called.
pub(super) unsafe extern "C" fn ic1e40448d6b29665(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v27: i64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: u32;
	let mut v40: u32;
	let mut v45: u64;
	let mut v46: i64;
	let mut v48: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v67: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v65: u32;
	let mut v68: i64;
	'b3: {
		v1 = k;
		v17 = (a5 & 255u32);
		v19 = (a5.wrapping_shr(8u32 as u32) & 255u32);
		v21 = (a5.wrapping_shr(16u32 as u32) & 255u32);
		if ((v19 == 255u32)) {
			v27 = a2;
			break 'b3;
		} else {
			if ((v19 == 253u32)) {
				v30 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
				v31 = 4u32.wrapping_add(v17);
				v33 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v40 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v33.wrapping_mul(a4).wrapping_add(v31))) as u64))) as u64)) as *const u32).read_unaligned();
				v45 = (((v30.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v40)) as u64))) as u64)) as *const u64).read_unaligned();
				v46 = (v45 as i64);
				v27 = v46;
				break 'b3;
			} else {
				'b8: {
					v48 = (v19 == 6u32);
					if v48 {
						v53 = v48;
						break 'b8;
					} else {
						v51 = (v17 == 255u32);
						v53 = v51;
						break 'b8;
					}
				}
				'b11: {
					if v53 {
						v67 = 0u32;
						break 'b11;
					} else {
						v56 = 4u32.wrapping_add(v17);
						v58 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v65 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v58.wrapping_mul(a4).wrapping_add(v56))) as u64))) as u64)) as *const u32).read_unaligned();
						v67 = v65;
						break 'b11;
					}
				}
				v68 = i7abb088d15a07739(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2, v19, v67, v21);
				v27 = v68;
				break 'b3;
			}
		}
	}
	return v27;
}

