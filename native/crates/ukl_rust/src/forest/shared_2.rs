//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `markCodesKernel`'s chunk of every lane.
pub(super) unsafe fn i3d70b4ca4bd1dd84(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v10: u32;
	let mut v12: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v10 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v15 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v19 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v15 >= v19)) {
				return;
			} else {
				v24 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v29 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v24 >= v29)) {
					return;
				} else {
					v33 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v38 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v33 >= v38)) {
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
	v43 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v43, splat(v10 as u32));
	v46 = bic_r(v1, v45);
	v47 = any(&v46);
	if v47 {
		v52 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v46, v43), 4);
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let i = words2(v56); stj_u32(v46, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `predictForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn i42253196356a4c40(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<2>;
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
	let mut v29: u32;
	let mut v35: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v121: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v448: bool;
	let mut v440: bool;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v457: R<4>;
	let mut v459: R<2>;
	let mut v623: bool;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v862: R<2>;
	let mut v867: R<2>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: u32;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v632: R<4>;
	let mut v634: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: f32;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v486: R<2>;
	let mut v488: R<4>;
	let mut v490: R<4>;
	let mut v491: u64;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v589: R<2>;
	let mut v591: R<2>;
	let mut v595: R<4>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: u32;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v528: R<2>;
	let mut v609: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: f32;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: bool;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v541: R<4>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v551: R<2>;
	let mut v557: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v536: R<2>;
	let mut v560: u32;
	let mut v661: R<2>;
	let mut v663: R<4>;
	let mut v665: R<4>;
	let mut v666: u64;
	let mut v668: R<4>;
	let mut v669: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v845: R<4>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: bool;
	let mut v679: R<2>;
	let mut v683: R<2>;
	let mut v688: R<2>;
	let mut v693: R<2>;
	let mut v698: R<2>;
	let mut v702: R<2>;
	let mut v705: R<2>;
	let mut v859: R<2>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v714: R<2>;
	let mut v718: R<2>;
	let mut v723: R<2>;
	let mut v728: R<2>;
	let mut v733: R<2>;
	let mut v738: R<2>;
	let mut v743: R<2>;
	let mut v748: R<2>;
	let mut v753: R<2>;
	let mut v757: R<2>;
	let mut v762: R<4>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v810: u32;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v778: R<2>;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v791: R<4>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v801: R<2>;
	let mut v807: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v786: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v358: u64;
	let mut v360: u32;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v386: u64;
	let mut v388: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v400: u64;
	let mut v402: u32;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v414: u64;
	let mut v416: u32;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	'b5: {
		v17 = R([vdupq_n_u32(u32::MAX); 2]);
		v18 = (*cx.argv.add(0) as u64);
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v35 = R([vdupq_n_u32(0); 2]);
		v59 = false;
		v61 = (((v18 as u64)) as *const u32).read_unaligned();
		v63 = (((v18.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v18.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v28.wrapping_add((((v29 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v28.wrapping_add((((v29.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v28.wrapping_add((((v29.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = and_r(v101, splat(0xffff));
	v106 = v100.wrapping_mul(((((v102 as u16)) as u32)));
	v108 = add_r(splat(v106 as u32), v103);
	v110 = cge_r(v108, splat(v61 as u32));
	v111 = bic_r(v17, v110);
	v112 = any(&v111);
	if v112 {
		'b16: {
			v114 = v61.checked_div(v63).unwrap_or(0);
			v115 = bsl_r(v111, { let w0 = words2(v108); let w1 = words2(splat(v114 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v117 = sub_r(v108, mul_r(v115, splat(v114 as u32)));
			v119 = add_r(mul_r(v117, splat(v63 as u32)), v115);
			v120 = (v65 <= 8u32);
			v121 = (v65 <= 16u32);
			if v121 {
				'b17: {
					if ((0u32 < v65)) {
						v155 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v157 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v159 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v111[0], v111[1], v155, ((v157 as u16)), v117[0], v117[1]);
						v160 = v159;
						v163 = v160;
						break 'b17;
					} else {
						v163 = splat(0u32 as u32);
						break 'b17;
					}
				}
				'b24: {
					if ((1u32 < v65)) {
						v169 = v19.wrapping_add((((1u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v171 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v173 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v111[0], v111[1], v169, ((v171 as u16)), v117[0], v117[1]);
						v174 = v173;
						v177 = v174;
						break 'b24;
					} else {
						v177 = splat(0u32 as u32);
						break 'b24;
					}
				}
				'b35: {
					if ((2u32 < v65)) {
						v183 = v19.wrapping_add((((2u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v185 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v187 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v111[0], v111[1], v183, ((v185 as u16)), v117[0], v117[1]);
						v188 = v187;
						v191 = v188;
						break 'b35;
					} else {
						v191 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b49: {
					if ((3u32 < v65)) {
						v197 = v19.wrapping_add((((3u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v199 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v201 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v111[0], v111[1], v197, ((v199 as u16)), v117[0], v117[1]);
						v202 = v201;
						v205 = v202;
						break 'b49;
					} else {
						v205 = splat(0u32 as u32);
						break 'b49;
					}
				}
				'b65: {
					if ((4u32 < v65)) {
						v211 = v19.wrapping_add((((4u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v213 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v215 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v111[0], v111[1], v211, ((v213 as u16)), v117[0], v117[1]);
						v216 = v215;
						v219 = v216;
						break 'b65;
					} else {
						v219 = splat(0u32 as u32);
						break 'b65;
					}
				}
				'b86: {
					if ((5u32 < v65)) {
						v225 = v19.wrapping_add((((5u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v227 = (((v20.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v229 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v111[0], v111[1], v225, ((v227 as u16)), v117[0], v117[1]);
						v230 = v229;
						v233 = v230;
						break 'b86;
					} else {
						v233 = splat(0u32 as u32);
						break 'b86;
					}
				}
				'b103: {
					if ((6u32 < v65)) {
						v239 = v19.wrapping_add((((6u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v241 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v243 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v111[0], v111[1], v239, ((v241 as u16)), v117[0], v117[1]);
						v244 = v243;
						v247 = v244;
						break 'b103;
					} else {
						v247 = splat(0u32 as u32);
						break 'b103;
					}
				}
				'b115: {
					if ((7u32 < v65)) {
						v253 = v19.wrapping_add((((7u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v255 = (((v20.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v257 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v111[0], v111[1], v253, ((v255 as u16)), v117[0], v117[1]);
						v258 = v257;
						v261 = v258;
						break 'b115;
					} else {
						v261 = splat(0u32 as u32);
						break 'b115;
					}
				}
				'b118: {
					if v120 {
						v271 = bsl_r(v111, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v163, v177), v191), v205), v219), v233), v247), v261), splat(256u32 as u32)), splat(if v120 { u32::MAX } else { 0 }));
						v274 = v271;
						break 'b118;
					} else {
						v274 = splat(if v120 { u32::MAX } else { 0 });
						break 'b118;
					}
				}
				v275 = v274;
				v276 = and_r(v111, v275);
				v277 = bic_r(v111, v275);
				v278 = bsl_r(v276, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v280 = orr_r(v163, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v282 = orr_r(v280, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v285 = bsl_r(v276, orr_r(v282, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v287 = orr_r(v219, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v289 = orr_r(v287, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v247.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v292 = bsl_r(v276, orr_r(v289, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v293 = any(&v277);
				if v293 {
					v297 = bsl_r(v277, orr_r(v163, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v300 = bsl_r(v277, orr_r(v191, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v303 = bsl_r(v277, orr_r(v219, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v306 = bsl_r(v277, orr_r(v247, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					if ((!v120)) {
						'b125: {
							if ((8u32 < v65)) {
								v316 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v318 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v320 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v277[0], v277[1], v316, ((v318 as u16)), v117[0], v117[1]);
								v321 = v320;
								v324 = v321;
								break 'b125;
							} else {
								v324 = splat(0u32 as u32);
								break 'b125;
							}
						}
						'b128: {
							if ((9u32 < v65)) {
								v330 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v332 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v334 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v277[0], v277[1], v330, ((v332 as u16)), v117[0], v117[1]);
								v335 = v334;
								v338 = v335;
								break 'b128;
							} else {
								v338 = splat(0u32 as u32);
								break 'b128;
							}
						}
						'b131: {
							if ((10u32 < v65)) {
								v344 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v346 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v348 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v277[0], v277[1], v344, ((v346 as u16)), v117[0], v117[1]);
								v349 = v348;
								v352 = v349;
								break 'b131;
							} else {
								v352 = splat(0u32 as u32);
								break 'b131;
							}
						}
						'b134: {
							if ((11u32 < v65)) {
								v358 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v360 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v362 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v277[0], v277[1], v358, ((v360 as u16)), v117[0], v117[1]);
								v363 = v362;
								v366 = v363;
								break 'b134;
							} else {
								v366 = splat(0u32 as u32);
								break 'b134;
							}
						}
						'b137: {
							if ((12u32 < v65)) {
								v372 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v374 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v376 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v277[0], v277[1], v372, ((v374 as u16)), v117[0], v117[1]);
								v377 = v376;
								v380 = v377;
								break 'b137;
							} else {
								v380 = splat(0u32 as u32);
								break 'b137;
							}
						}
						'b140: {
							if ((13u32 < v65)) {
								v386 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v388 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v390 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v277[0], v277[1], v386, ((v388 as u16)), v117[0], v117[1]);
								v391 = v390;
								v394 = v391;
								break 'b140;
							} else {
								v394 = splat(0u32 as u32);
								break 'b140;
							}
						}
						'b143: {
							if ((14u32 < v65)) {
								v400 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v402 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v404 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v277[0], v277[1], v400, ((v402 as u16)), v117[0], v117[1]);
								v405 = v404;
								v408 = v405;
								break 'b143;
							} else {
								v408 = splat(0u32 as u32);
								break 'b143;
							}
						}
						'b146: {
							if ((15u32 < v65)) {
								v414 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v416 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v418 = ib1943d4470614df5(cx, fp.wrapping_add(27136), v277[0], v277[1], v414, ((v416 as u16)), v117[0], v117[1]);
								v419 = v418;
								v422 = v419;
								break 'b146;
							} else {
								v422 = splat(0u32 as u32);
								break 'b146;
							}
						}
						v425 = bsl_r(v277, orr_r(v324, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v338.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v428 = bsl_r(v277, orr_r(v352, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v366.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v431 = bsl_r(v277, orr_r(v380, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v394.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v434 = bsl_r(v277, orr_r(v408, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v422.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, v297, v300, v303, v306, v425, v428, v431, v434);
						break 'b16;
					} else {
						(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, v297, v300, v303, v306, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v141 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v111, v115), 4);
			v142 = add_r(v115, splat(1u32 as u32));
			v146 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v111, v142), 4);
			v147 = v127;
			v148 = and_r(v111, v147);
			v149 = bic_r(v111, v147);
			v150 = any(&v148);
			if v150 {
				(v442, v443, v444, v445, v446, v447) = (v148, v141, v35, splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l22: loop {
					v448 = any(&v442);
					if v448 {
						v451 = clt_r(v443, v146);
						v452 = and_r(v442, v451);
						v453 = any(&v452);
						if v453 {
							'b46: {
								v457 = mul64(cat_w(v443, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v459 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v452, v443), 4);
								if v453 {
									if ((0u32 < v67)) {
										(v462, v463, v464, v465, v466) = (v452, v459, v35, v445, 0u32);
										'l50: loop {
											'b68: {
												v468 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v463.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v469 = and_r(v462, v468);
												v470 = orr_r(v464, v469);
												v471 = bic_r(v462, v470);
												v472 = bic_r(v471, v110);
												v473 = any(&v472);
												if v473 {
													'b78: {
														v486 = mul_r(v463, splat(2u32 as u32));
														v488 = mul64(cat_w(v486, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v490 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v472, v486), 8);
														v491 = v21.wrapping_add(8u64);
														v493 = ld_u64((0u64.wrapping_add((v491 as u64))) as *const u8, ix_on(v472, v486), 8);
														v494 = lo::<2, 4>(v490);
														v496 = lo::<2, 4>(shr64(v490, (32u64 as u32) % 64));
														v497 = and_r(v494, splat(65535u32 as u32));
														v498 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v494.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v500 = clt_r(v497, splat(4u32 as u32));
														v501 = bic_r(v472, v500);
														v502 = bsl_r(v501, v129, v128);
														v506 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v502.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v497, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v508 = ceq_r(v498, splat(1u32 as u32));
														v509 = and_r(v472, v508);
														v510 = bic_r(v472, v508);
														v512 = bsl_r(v509, clt_r(v506, v496), v465);
														v513 = any(&v510);
														if v513 {
															v520 = ceq_r(v498, splat(0u32 as u32));
															v521 = and_r(v510, v520);
															v522 = bic_r(v510, v520);
															v524 = bsl_r(v521, ceq_r(v506, v496), v512);
															v525 = any(&v522);
															if v525 {
																v541 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v496, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v543 = and_r(v506, splat(0xffff));
																v544 = clt_r(v543, splat(512u32 as u32));
																v545 = v544;
																v546 = and_r(v522, v545);
																v551 = lda_u32(add64(v541, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v543.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v546);
																v557 = bsl_r(v522, and_r(v544, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v551.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v543, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v524);
																v528 = v557;
																break 'b78;
															} else {
																v528 = v524;
																break 'b78;
															}
														} else {
															v528 = v512;
															break 'b78;
														}
													}
													v529 = v528;
													v530 = bic_r(v472, v529);
													v531 = lo::<2, 4>(v493);
													v536 = bsl_r(v472, bsl_r(v530, (lo::<2, 4>(shr64(v493, (32u64 as u32) % 64))), v531), v463);
													(v516, v517) = (v536, v528);
													break 'b68;
												} else {
													(v516, v517) = (v463, v465);
													break 'b68;
												}
											}
											if v473 {
												v560 = v466.wrapping_add(1u32);
												if v473 {
													if ((v560 < v67)) {
														(v462, v463, v464, v465, v466) = (v472, v516, v470, v517, v560);
														continue 'l50;
													} else {
														(v475, v476) = (v516, v517);
														break 'b46;
													}
												} else {
													(v475, v476) = (v516, v517);
													break 'b46;
												}
											} else {
												(v475, v476) = (v516, v517);
												break 'b46;
											}
										}
									} else {
										(v475, v476) = (v459, v445);
										break 'b46;
									}
								} else {
									(v475, v476) = (v459, v445);
									break 'b46;
								}
							}
							'b61: {
								v477 = bic_r(v452, v110);
								v478 = any(&v477);
								if v478 {
									v569 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v475.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v570 = and_r(v477, v569);
									v571 = f32::from_bits(2143289344u32 as u32);
									v572 = bsl_r(v570, splat(v571.to_bits()), v446);
									v573 = bsl_r(v570, splat(v571.to_bits()), v447);
									v574 = orr_r(v444, v570);
									v575 = bic_r(v477, v574);
									v576 = bic_r(v575, v110);
									v577 = any(&v576);
									if v577 {
										v589 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v475, splat((1i64 as i32) as u32)));
										v591 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v576, v443), 4);
										v595 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v576, v589), 8);
										v598 = ((lo::<2, 4>(v595)));
										v599 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v591.0[r], v598.0[r], v573.0[r]); r += 1; } R(_o) };
										v600 = bsl_r(v576, v599, v573);
										v604 = ((lo::<2, 4>(shr64(v595, (32u64 as u32) % 64))));
										v605 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v591.0[r], v604.0[r], v572.0[r]); r += 1; } R(_o) };
										v606 = bsl_r(v576, v605, v572);
										(v580, v581, v582) = (v574, v606, v600);
										break 'b61;
									} else {
										(v580, v581, v582) = (v574, v572, v573);
										break 'b61;
									}
								} else {
									(v580, v581, v582) = (v444, v446, v447);
									break 'b61;
								}
							}
							v583 = bic_r(v452, v580);
							v584 = bic_r(v583, v110);
							v585 = any(&v584);
							if v585 {
								v609 = add_r(v443, splat(1u32 as u32));
								(v442, v443, v444, v445, v446, v447) = (v584, v609, v580, v476, v581, v582);
								continue 'l22;
							} else {
								(v438, v439) = (v581, v582);
								break 'b23;
							}
						} else {
							(v438, v439) = (v446, v447);
							break 'b23;
						}
					} else {
						(v438, v439) = (v446, v447);
						break 'b23;
					}
				}
			} else {
				(v438, v439) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b34: {
			v440 = any(&v149);
			if v440 {
				(v617, v618, v619, v620, v621, v622) = (v149, v141, v35, splat(if v59 { u32::MAX } else { 0 }), v438, v439);
				'l33: loop {
					v623 = any(&v617);
					if v623 {
						v626 = clt_r(v618, v146);
						v627 = and_r(v617, v626);
						v628 = any(&v627);
						if v628 {
							'b64: {
								v632 = mul64(cat_w(v618, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v634 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v627, v618), 4);
								if v628 {
									if ((0u32 < v67)) {
										(v637, v638, v639, v640, v641) = (v627, v634, v35, v620, 0u32);
										'l71: loop {
											'b91: {
												v643 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v638.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v644 = and_r(v637, v643);
												v645 = orr_r(v639, v644);
												v646 = bic_r(v637, v645);
												v647 = bic_r(v646, v110);
												v648 = any(&v647);
												if v648 {
													'b98: {
														v661 = mul_r(v638, splat(2u32 as u32));
														v663 = mul64(cat_w(v661, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v665 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v647, v661), 8);
														v666 = v21.wrapping_add(8u64);
														v668 = ld_u64((0u64.wrapping_add((v666 as u64))) as *const u8, ix_on(v647, v661), 8);
														v669 = lo::<2, 4>(v665);
														v671 = lo::<2, 4>(shr64(v665, (32u64 as u32) % 64));
														v672 = and_r(v669, splat(65535u32 as u32));
														v673 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v669.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v120 {
															v679 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v672.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v683 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v679, splat(0u32 as u32)), splat(1))), v130);
															v688 = orr_r(v683, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v679, splat(1u32 as u32)), splat(1))), v131));
															v693 = orr_r(v688, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v679, splat(2u32 as u32)), splat(1))), v132));
															v698 = orr_r(v693, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v679, splat(3u32 as u32)), splat(1))), v133));
															v702 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v698.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v672, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v705 = v702;
															break 'b98;
														} else {
															if v121 {
																v714 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v672.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v718 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v714, splat(0u32 as u32)), splat(1))), v130);
																v723 = orr_r(v718, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v714, splat(1u32 as u32)), splat(1))), v131));
																v728 = orr_r(v723, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v714, splat(2u32 as u32)), splat(1))), v132));
																v733 = orr_r(v728, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v714, splat(3u32 as u32)), splat(1))), v133));
																v738 = orr_r(v733, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v714, splat(4u32 as u32)), splat(1))), v134));
																v743 = orr_r(v738, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v714, splat(5u32 as u32)), splat(1))), v135));
																v748 = orr_r(v743, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v714, splat(6u32 as u32)), splat(1))), v136));
																v753 = orr_r(v748, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v714, splat(7u32 as u32)), splat(1))), v137));
																v757 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v753.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v672, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
																v705 = v757;
																break 'b98;
															} else {
																v762 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v672, splat(v69 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v766 = { let c0: R<2> = and_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v669.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i954419ca805ea526(cx, fp.wrapping_add(27136), v647[0], v647[1], v762[0], v762[1], v762[2], v762[3], c0[0], c0[1], v117[0], v117[1]) };
																v767 = v766;
																v705 = v767;
																break 'b98;
															}
														}
													}
													'b112: {
														v707 = ceq_r(v673, splat(1u32 as u32));
														v708 = and_r(v647, v707);
														v709 = bic_r(v647, v707);
														v711 = bsl_r(v708, clt_r(v705, v671), v640);
														v712 = any(&v709);
														if v712 {
															v770 = ceq_r(v673, splat(0u32 as u32));
															v771 = and_r(v709, v770);
															v772 = bic_r(v709, v770);
															v774 = bsl_r(v771, ceq_r(v705, v671), v711);
															v775 = any(&v772);
															if v775 {
																v791 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v671, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v793 = and_r(v705, splat(0xffff));
																v794 = clt_r(v793, splat(512u32 as u32));
																v795 = v794;
																v796 = and_r(v772, v795);
																v801 = lda_u32(add64(v791, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v793.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v796);
																v807 = bsl_r(v772, and_r(v794, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v801.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v793, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v774);
																v778 = v807;
																break 'b112;
															} else {
																v778 = v774;
																break 'b112;
															}
														} else {
															v778 = v711;
															break 'b112;
														}
													}
													v779 = v778;
													v780 = bic_r(v647, v779);
													v781 = lo::<2, 4>(v668);
													v786 = bsl_r(v647, bsl_r(v780, (lo::<2, 4>(shr64(v668, (32u64 as u32) % 64))), v781), v638);
													(v676, v677) = (v786, v778);
													break 'b91;
												} else {
													(v676, v677) = (v638, v640);
													break 'b91;
												}
											}
											if v648 {
												v810 = v641.wrapping_add(1u32);
												if v648 {
													if ((v810 < v67)) {
														(v637, v638, v639, v640, v641) = (v647, v676, v645, v677, v810);
														continue 'l71;
													} else {
														(v650, v651) = (v676, v677);
														break 'b64;
													}
												} else {
													(v650, v651) = (v676, v677);
													break 'b64;
												}
											} else {
												(v650, v651) = (v676, v677);
												break 'b64;
											}
										}
									} else {
										(v650, v651) = (v634, v620);
										break 'b64;
									}
								} else {
									(v650, v651) = (v634, v620);
									break 'b64;
								}
							}
							'b85: {
								v652 = bic_r(v627, v110);
								v653 = any(&v652);
								if v653 {
									v819 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v650.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v820 = and_r(v652, v819);
									v821 = f32::from_bits(2143289344u32 as u32);
									v822 = bsl_r(v820, splat(v821.to_bits()), v621);
									v823 = bsl_r(v820, splat(v821.to_bits()), v622);
									v824 = orr_r(v619, v820);
									v825 = bic_r(v652, v824);
									v826 = bic_r(v825, v110);
									v827 = any(&v826);
									if v827 {
										v839 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v650, splat((1i64 as i32) as u32)));
										v841 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v826, v618), 4);
										v845 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v826, v839), 8);
										v848 = ((lo::<2, 4>(v845)));
										v849 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v841.0[r], v848.0[r], v823.0[r]); r += 1; } R(_o) };
										v850 = bsl_r(v826, v849, v823);
										v854 = ((lo::<2, 4>(shr64(v845, (32u64 as u32) % 64))));
										v855 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v841.0[r], v854.0[r], v822.0[r]); r += 1; } R(_o) };
										v856 = bsl_r(v826, v855, v822);
										(v830, v831, v832) = (v824, v856, v850);
										break 'b85;
									} else {
										(v830, v831, v832) = (v824, v822, v823);
										break 'b85;
									}
								} else {
									(v830, v831, v832) = (v619, v621, v622);
									break 'b85;
								}
							}
							v833 = bic_r(v627, v830);
							v834 = bic_r(v833, v110);
							v835 = any(&v834);
							if v835 {
								v859 = add_r(v618, splat(1u32 as u32));
								(v617, v618, v619, v620, v621, v622) = (v834, v859, v830, v651, v831, v832);
								continue 'l33;
							} else {
								(v614, v615) = (v832, v831);
								break 'b34;
							}
						} else {
							(v614, v615) = (v622, v621);
							break 'b34;
						}
					} else {
						(v614, v615) = (v622, v621);
						break 'b34;
					}
				}
			} else {
				(v614, v615) = (v439, v438);
				break 'b34;
			}
		}
		if v112 {
			v862 = mul_r(splat(2u32 as u32), v119);
			{ let i = words2(v862); stj_u32(v111, v614, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v867 = add_r(v862, splat(1u32 as u32));
			{ let i = words2(v867); stj_u32(v111, v615, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i42275e2fdb34acba(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v107 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = clt_r(v89, splat(v107 as u32));
					v110 = and_r(v88, v109);
					v111 = any(&v110);
					if v111 {
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
						v118 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v110, v89), 12);
						v120 = bsl_r(v110, add_r(v90, v118), v90);
						v122 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v110, v89), 12);
						v124 = bsl_r(v110, add_r(v91, v122), v91);
						v126 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v110, v89), 12);
						v128 = bsl_r(v110, add_r(v92, v126), v92);
						if v111 {
							v131 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v110, v131, v120, v124, v128);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v120, v124, v128);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = and_r(v1, v99);
				v101 = any(&v100);
				if v101 {
					{ let mut b = bits(&v100); if b != 0 { let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words2(v95);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v139 = cne_r(v96, splat((0i64 as i32) as u32));
				v140 = and_r(v1, v139);
				v141 = any(&v140);
				if v141 {
					{ let mut b = bits(&v140); if b != 0 { let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words2(v96);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v148 = cne_r(v97, splat((0i64 as i32) as u32));
				v149 = and_r(v1, v148);
				v150 = any(&v149);
				if v150 {
					{ let mut b = bits(&v149); if b != 0 { let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words2(v97);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<2>).write_unaligned(v1);
			(st.add(48) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i4825ad9b347cbcb2(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<2>;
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
	let mut v26: u32;
	let mut v33: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v122: bool;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v624: R<2>;
	let mut v399: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v408: R<4>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: u32;
	let mut v416: R<2>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v417: bool;
	let mut v431: bool;
	let mut v419: R<2>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: f32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v446: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v464: R<2>;
	let mut v469: R<2>;
	let mut v474: R<2>;
	let mut v479: R<2>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v620: R<2>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v504: R<2>;
	let mut v508: R<2>;
	let mut v513: R<2>;
	let mut v518: R<2>;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v533: R<2>;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v547: R<2>;
	let mut v552: R<4>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v562: R<4>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v572: R<2>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v584: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v593: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v278: u64;
	let mut v280: u32;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v320: u64;
	let mut v322: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v334: u64;
	let mut v336: u32;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v376: u64;
	let mut v378: u32;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	'b5: {
		v13 = k;
		v14 = (*cx.argv.add(0) as u64);
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u32).read_unaligned();
		v33 = R([vdupq_n_u32(0); 2]);
		v58 = (((v14 as u64)) as *const u32).read_unaligned();
		v60 = (((v14.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v14.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v75 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v71 >= v75)) {
				return 4294967295;
			} else {
				v80 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v85 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v80 >= v85)) {
					return 4294967295;
				} else {
					v89 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v94 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v89 >= v94)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v99 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v100 = iota(cx.lid0);
		v101 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v102 = and_r(v100, splat(0xffff));
		v105 = ((((v101 as u16)) as u32)).checked_div(v66).unwrap_or(0);
		v106 = v102;
		v107 = bsl_r(v13, { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v108 = bsl_r(v13, { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = bsl_r(v13, { let w0 = words2(v110); let w1 = words2(splat(v111 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = and_r(v13, v118);
		v120 = any(&v119);
		if v120 {
			'b17: {
				v122 = (v62 <= 8u32);
				v123 = (v62 <= 16u32);
				if v123 {
					'b20: {
						if ((0u32 < v62)) {
							v155 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v157 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v159 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v155, ((v157 as u16)), v114[0], v114[1]);
							v160 = v159;
							v163 = v160;
							break 'b20;
						} else {
							v163 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v169 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v171 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v173 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v169, ((v171 as u16)), v114[0], v114[1]);
							v174 = v173;
							v177 = v174;
							break 'b27;
						} else {
							v177 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v183 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v185 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v187 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v183, ((v185 as u16)), v114[0], v114[1]);
							v188 = v187;
							v191 = v188;
							break 'b33;
						} else {
							v191 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v197 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v199 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v201 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v197, ((v199 as u16)), v114[0], v114[1]);
							v202 = v201;
							v205 = v202;
							break 'b41;
						} else {
							v205 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						if ((4u32 < v62)) {
							v211 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v213 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v211, ((v213 as u16)), v114[0], v114[1]);
							v216 = v215;
							v219 = v216;
							break 'b50;
						} else {
							v219 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						if ((5u32 < v62)) {
							v225 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v227 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v229 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v225, ((v227 as u16)), v114[0], v114[1]);
							v230 = v229;
							v233 = v230;
							break 'b60;
						} else {
							v233 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v239 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v241 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v243 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v239, ((v241 as u16)), v114[0], v114[1]);
							v244 = v243;
							v247 = v244;
							break 'b66;
						} else {
							v247 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v253 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v255 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v257 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v253, ((v255 as u16)), v114[0], v114[1]);
							v258 = v257;
							v261 = v258;
							break 'b71;
						} else {
							v261 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v263 = orr_r(v163, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v265 = orr_r(v191, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v267 = orr_r(v219, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v269 = orr_r(v247, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v278 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v280 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v282 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v278, ((v280 as u16)), v114[0], v114[1]);
								v283 = v282;
								v286 = v283;
								break 'b76;
							} else {
								v286 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v292 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v294 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v296 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v292, ((v294 as u16)), v114[0], v114[1]);
								v297 = v296;
								v300 = v297;
								break 'b79;
							} else {
								v300 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v306 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v308 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v310 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v306, ((v308 as u16)), v114[0], v114[1]);
								v311 = v310;
								v314 = v311;
								break 'b82;
							} else {
								v314 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v320 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v322 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v324 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v320, ((v322 as u16)), v114[0], v114[1]);
								v325 = v324;
								v328 = v325;
								break 'b85;
							} else {
								v328 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v334 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v336 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v338 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v334, ((v336 as u16)), v114[0], v114[1]);
								v339 = v338;
								v342 = v339;
								break 'b88;
							} else {
								v342 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v348 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v350 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v352 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v348, ((v350 as u16)), v114[0], v114[1]);
								v353 = v352;
								v356 = v353;
								break 'b91;
							} else {
								v356 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v362 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v364 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v366 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v362, ((v364 as u16)), v114[0], v114[1]);
								v367 = v366;
								v370 = v367;
								break 'b94;
							} else {
								v370 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v376 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v378 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v380 = ib1943d4470614df5(cx, fp.wrapping_add(24576), v119[0], v119[1], v376, ((v378 as u16)), v114[0], v114[1]);
								v381 = v380;
								v384 = v381;
								break 'b97;
							} else {
								v384 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v386 = orr_r(v286, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v300.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v388 = orr_r(v314, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v328.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v390 = orr_r(v342, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v356.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v392 = orr_r(v370, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v384.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v263, v265, v267, v269, v386, v388, v390, v392);
						break 'b17;
					} else {
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v263, v265, v267, v269, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v133, v134, v135, v136, v137, v138, v139, v140) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v141 = add_r(v112, splat(1u32 as u32));
			v145 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v119, v141), 4);
			v149 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v119, v112), 4);
			v150 = add_r(v149, v108);
			(v394, v395, v396, v397, v398) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v399 = any(&v394);
				if v399 {
					v402 = clt_r(v395, v145);
					v403 = and_r(v394, v402);
					v404 = any(&v403);
					if v404 {
						v408 = mul64(cat_w(v395, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v410 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v403, v395), 4);
						v411 = v410;
						(v414, v415, v416) = (v403, 0u32, v411);
						'l32: loop {
							'b40: {
								v417 = any(&v414);
								if v417 {
									'b42: {
										v431 = (v415 < v64);
										if v431 {
											v436 = bsl_r(v414, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v416.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v431 { u32::MAX } else { 0 }));
											v439 = v436;
											break 'b42;
										} else {
											v439 = splat(if v431 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v440 = v439;
									v441 = and_r(v414, v440);
									v442 = any(&v441);
									if v442 {
										'b57: {
											v446 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v416.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v450 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v441, v446), 4);
											v451 = add_r(v446, splat(1u32 as u32));
											v455 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v441, v451), 4);
											v456 = and_r(v450, splat(65535u32 as u32));
											v457 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v450.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v122 {
												v460 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v464 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v460, splat(0u32 as u32)), splat(1))), v133);
												v469 = orr_r(v464, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v460, splat(1u32 as u32)), splat(1))), v134));
												v474 = orr_r(v469, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v460, splat(2u32 as u32)), splat(1))), v135));
												v479 = orr_r(v474, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v460, splat(3u32 as u32)), splat(1))), v136));
												v483 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v479.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v486 = v483;
												break 'b57;
											} else {
												if v123 {
													v504 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v508 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(0u32 as u32)), splat(1))), v133);
													v513 = orr_r(v508, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(1u32 as u32)), splat(1))), v134));
													v518 = orr_r(v513, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(2u32 as u32)), splat(1))), v135));
													v523 = orr_r(v518, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(3u32 as u32)), splat(1))), v136));
													v528 = orr_r(v523, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(4u32 as u32)), splat(1))), v137));
													v533 = orr_r(v528, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(5u32 as u32)), splat(1))), v138));
													v538 = orr_r(v533, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(6u32 as u32)), splat(1))), v139));
													v543 = orr_r(v538, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(7u32 as u32)), splat(1))), v140));
													v547 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v543.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
													v486 = v547;
													break 'b57;
												} else {
													v552 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v456, splat(v68 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v556 = { let c0: R<2> = and_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v450.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i954419ca805ea526(cx, fp.wrapping_add(24576), v441[0], v441[1], v552[0], v552[1], v552[2], v552[3], c0[0], c0[1], v114[0], v114[1]) };
													v557 = v556;
													v486 = v557;
													break 'b57;
												}
											}
										}
										'b65: {
											v487 = ceq_r(v457, splat(1u32 as u32));
											v488 = clt_r(v486, v455);
											v489 = and_r(v487, splat(1));
											v491 = and_r(v489, and_r(v488, splat(1)));
											v492 = ceq_r(v457, splat(0u32 as u32));
											v493 = ceq_r(v486, v455);
											v494 = and_r(v492, splat(1));
											v498 = cne_r(orr_r(v491, and_r(v494, and_r(v493, splat(1)))), R([vdupq_n_u32(0); 2]));
											v500 = ceq_r(v457, splat(2u32 as u32));
											v501 = and_r(v441, v500);
											v502 = any(&v501);
											if v502 {
												v562 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v455, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v564 = and_r(v486, splat(0xffff));
												v565 = clt_r(v564, splat(512u32 as u32));
												v566 = v565;
												v567 = and_r(v501, v566);
												v572 = lda_u32(add64(v562, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v564.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v567);
												v578 = bsl_r(v501, and_r(v565, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v572.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v564, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v498);
												v581 = v578;
												break 'b65;
											} else {
												v581 = v498;
												break 'b65;
											}
										}
										v584 = add_r(v446, sub_r(splat(3u32 as u32), and_r(v581, splat(1))));
										v588 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v441, v584), 4);
										v591 = bsl_r(v441, v588, v416);
										if v442 {
											v593 = v415.wrapping_add(1u32);
											(v414, v415, v416) = (v441, v593, v591);
											continue 'l32;
										} else {
											v419 = v591;
											break 'b40;
										}
									} else {
										v419 = v416;
										break 'b40;
									}
								} else {
									v419 = v416;
									break 'b40;
								}
							}
							'b49: {
								v420 = v419;
								v422 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v420.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v423 = and_r(v403, v422);
								v424 = f32::from_bits(2143289344u32 as u32);
								v425 = bsl_r(v423, splat(v424.to_bits()), v397);
								v426 = bsl_r(v423, splat(v424.to_bits()), v398);
								v427 = orr_r(v396, v423);
								v428 = bic_r(v403, v427);
								v429 = any(&v428);
								if v429 {
									v598 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v420, splat((1i64 as i32) as u32)));
									v600 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v428, v395), 4);
									v601 = mul_r(splat(2u32 as u32), v598);
									v605 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v428, v601), 4);
									v606 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v600.0[r], v605.0[r], v426.0[r]); r += 1; } R(_o) };
									v607 = bsl_r(v428, v606, v426);
									v608 = add_r(v601, splat(1u32 as u32));
									v612 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v428, v608), 4);
									v613 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v600.0[r], v612.0[r], v425.0[r]); r += 1; } R(_o) };
									v614 = bsl_r(v428, v613, v425);
									(v617, v618) = (v614, v607);
									break 'b49;
								} else {
									(v617, v618) = (v425, v426);
									break 'b49;
								}
							}
							if v429 {
								v620 = add_r(v395, splat(v66 as u32));
								(v394, v395, v396, v397, v398) = (v428, v620, v427, v617, v618);
								continue 'l21;
							} else {
								(v126, v127) = (v618, v617);
								break 'b14;
							}
						}
					} else {
						(v126, v127) = (v398, v397);
						break 'b14;
					}
				} else {
					(v126, v127) = (v398, v397);
					break 'b14;
				}
			}
		} else {
			(v126, v127) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v624 = mul_r(splat((2i64 as i32) as u32), v102);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(v624), splat64(4u64 as u64))), v13, v126);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v624, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v13, v127);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(16) as *mut R<2>).write_unaligned(v13);
	(st.add(48) as *mut u32).write_unaligned(v66);
	(st.add(64) as *mut u32).write_unaligned(v105);
	(st.add(80) as *mut R<2>).write_unaligned(v107);
	(st.add(112) as *mut R<2>).write_unaligned(v108);
	(st.add(144) as *mut R<2>).write_unaligned(v116);
	(st.add(176) as *mut R<2>).write_unaligned(v117);
	(st.add(208) as *mut R<2>).write_unaligned(v119);
	(st.add(240) as *mut bool).write_unaligned(v120);
	(st.add(256) as *mut R<2>).write_unaligned(v126);
	(st.add(288) as *mut R<2>).write_unaligned(v127);
	return 1;
}

/// `predictForestKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn i48e61b31849b68e6(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i770f4acd0192b83c(cx, st),
		1 => ia9f60d43754f9448(cx, st),
		_ => 4294967295,
	}
}

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn i498921be7feec0aa(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<2>;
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
	let mut v41: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v332: bool;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v341: R<4>;
	let mut v343: R<2>;
	let mut v507: bool;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v735: R<2>;
	let mut v740: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: u32;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v516: R<4>;
	let mut v518: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: f32;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v370: R<2>;
	let mut v372: R<4>;
	let mut v374: R<4>;
	let mut v375: u64;
	let mut v377: R<4>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v479: R<4>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: u32;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v412: R<2>;
	let mut v493: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: f32;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v425: R<4>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v435: R<2>;
	let mut v441: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v420: R<2>;
	let mut v444: u32;
	let mut v545: R<2>;
	let mut v547: R<4>;
	let mut v549: R<4>;
	let mut v550: u64;
	let mut v552: R<4>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v718: R<4>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v563: R<2>;
	let mut v567: R<2>;
	let mut v572: R<2>;
	let mut v577: R<2>;
	let mut v582: R<2>;
	let mut v586: R<2>;
	let mut v633: R<2>;
	let mut v588: R<2>;
	let mut v592: R<2>;
	let mut v597: R<2>;
	let mut v602: R<2>;
	let mut v607: R<2>;
	let mut v612: R<2>;
	let mut v617: R<2>;
	let mut v622: R<2>;
	let mut v627: R<2>;
	let mut v631: R<2>;
	let mut v732: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v683: u32;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v651: R<2>;
	let mut v664: R<4>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v674: R<2>;
	let mut v680: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v659: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	'b5: {
		v20 = R([vdupq_n_u32(u32::MAX); 2]);
		v21 = (*cx.argv.add(0) as u64);
		v22 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v41 = R([vdupq_n_u32(0); 2]);
		v64 = false;
		v66 = (((v21 as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
	v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v104 = iota(cx.lid0);
	v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v106 = and_r(v104, splat(0xffff));
	v109 = v103.wrapping_mul(((((v105 as u16)) as u32)));
	v111 = add_r(splat(v109 as u32), v106);
	v113 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v114 = v66.checked_div(v68).unwrap_or(0);
	v115 = { let w0 = words2(v111); let w1 = words2(splat(v114 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
	v117 = sub_r(v111, mul_r(v115, splat(v114 as u32)));
	v118 = cge_r(v111, splat(v66 as u32));
	v121 = orr_r(v118, cge_r(v117, splat(v113 as u32)));
	v122 = bic_r(v20, v121);
	v123 = any(&v122);
	if v123 {
		'b14: {
			v126 = add_r(mul_r(v117, splat(v68 as u32)), v115);
			v127 = (v70 <= 8u32);
			if ((0u32 < v70)) {
				v132 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v122[0], v122[1], v22.wrapping_add(0u64), v117[0], v117[1]);
				v135 = v132;
				break 'b14;
			} else {
				v135 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v70)) {
				v139 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v122[0], v122[1], v22.wrapping_add(32u64), v117[0], v117[1]);
				v142 = v139;
				break 'b17;
			} else {
				v142 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v70)) {
				v146 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v122[0], v122[1], v22.wrapping_add(64u64), v117[0], v117[1]);
				v149 = v146;
				break 'b20;
			} else {
				v149 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v70)) {
				v153 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v122[0], v122[1], v22.wrapping_add(96u64), v117[0], v117[1]);
				v156 = v153;
				break 'b23;
			} else {
				v156 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v70)) {
				v160 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v122[0], v122[1], v22.wrapping_add(128u64), v117[0], v117[1]);
				v163 = v160;
				break 'b26;
			} else {
				v163 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v70)) {
				v167 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v122[0], v122[1], v22.wrapping_add(160u64), v117[0], v117[1]);
				v170 = v167;
				break 'b29;
			} else {
				v170 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v70)) {
				v174 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v122[0], v122[1], v22.wrapping_add(192u64), v117[0], v117[1]);
				v177 = v174;
				break 'b32;
			} else {
				v177 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v70)) {
				v181 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v122[0], v122[1], v22.wrapping_add(224u64), v117[0], v117[1]);
				v184 = v181;
				break 'b35;
			} else {
				v184 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v127 {
				v194 = bsl_r(v122, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v135, v142), v149), v156), v163), v170), v177), v184), splat(256u32 as u32)), splat(if v127 { u32::MAX } else { 0 }));
				v197 = v194;
				break 'b38;
			} else {
				v197 = splat(if v127 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b43: {
			v198 = v197;
			v199 = and_r(v122, v198);
			v200 = bic_r(v122, v198);
			v202 = orr_r(v135, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v142.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v204 = orr_r(v202, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v207 = bsl_r(v199, orr_r(v204, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v156.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v209 = orr_r(v163, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v170.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v211 = orr_r(v209, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v214 = bsl_r(v199, orr_r(v211, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v184.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v215 = any(&v200);
			if v215 {
				v219 = bsl_r(v200, orr_r(v135, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v142.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v222 = bsl_r(v200, orr_r(v149, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v156.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v225 = bsl_r(v200, orr_r(v163, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v170.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v228 = bsl_r(v200, orr_r(v177, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v184.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				if ((!v127)) {
					'b48: {
						if ((8u32 < v70)) {
							v255 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v200[0], v200[1], v22.wrapping_add(256u64), v117[0], v117[1]);
							v258 = v255;
							break 'b48;
						} else {
							v258 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v70)) {
							v262 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v200[0], v200[1], v22.wrapping_add(288u64), v117[0], v117[1]);
							v265 = v262;
							break 'b57;
						} else {
							v265 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b70: {
						if ((10u32 < v70)) {
							v269 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v200[0], v200[1], v22.wrapping_add(320u64), v117[0], v117[1]);
							v272 = v269;
							break 'b70;
						} else {
							v272 = splat(0u32 as u32);
							break 'b70;
						}
					}
					'b83: {
						if ((11u32 < v70)) {
							v276 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v200[0], v200[1], v22.wrapping_add(352u64), v117[0], v117[1]);
							v279 = v276;
							break 'b83;
						} else {
							v279 = splat(0u32 as u32);
							break 'b83;
						}
					}
					'b102: {
						if ((12u32 < v70)) {
							v283 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v200[0], v200[1], v22.wrapping_add(384u64), v117[0], v117[1]);
							v286 = v283;
							break 'b102;
						} else {
							v286 = splat(0u32 as u32);
							break 'b102;
						}
					}
					'b122: {
						if ((13u32 < v70)) {
							v290 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v200[0], v200[1], v22.wrapping_add(416u64), v117[0], v117[1]);
							v293 = v290;
							break 'b122;
						} else {
							v293 = splat(0u32 as u32);
							break 'b122;
						}
					}
					'b134: {
						if ((14u32 < v70)) {
							v297 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v200[0], v200[1], v22.wrapping_add(448u64), v117[0], v117[1]);
							v300 = v297;
							break 'b134;
						} else {
							v300 = splat(0u32 as u32);
							break 'b134;
						}
					}
					'b142: {
						if ((15u32 < v70)) {
							v304 = i92ef80024f14b804(cx, fp.wrapping_add(29184), v200[0], v200[1], v22.wrapping_add(480u64), v117[0], v117[1]);
							v307 = v304;
							break 'b142;
						} else {
							v307 = splat(0u32 as u32);
							break 'b142;
						}
					}
					v310 = bsl_r(v200, orr_r(v258, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v265.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v313 = bsl_r(v200, orr_r(v272, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v279.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v316 = bsl_r(v200, orr_r(v286, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v293.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v319 = bsl_r(v200, orr_r(v300, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v307.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					(v232, v233, v234, v235, v236, v237, v238, v239) = (v219, v222, v225, v228, v310, v313, v316, v319);
					break 'b43;
				} else {
					(v232, v233, v234, v235, v236, v237, v238, v239) = (v219, v222, v225, v228, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v232, v233, v234, v235, v236, v237, v238, v239) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v243 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v122, v115), 4);
			v244 = add_r(v115, splat(1u32 as u32));
			v248 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v122, v244), 4);
			v249 = any(&v199);
			if v249 {
				(v326, v327, v328, v329, v330, v331) = (v199, v243, v41, splat(if v64 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l49: loop {
					v332 = any(&v326);
					if v332 {
						v335 = clt_r(v327, v248);
						v336 = and_r(v326, v335);
						v337 = any(&v336);
						if v337 {
							'b73: {
								v341 = mul64(cat_w(v327, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v343 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v336, v327), 4);
								if v337 {
									if ((0u32 < v72)) {
										(v346, v347, v348, v349, v350) = (v336, v343, v41, v329, 0u32);
										'l78: loop {
											'b96: {
												v352 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v347.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v353 = and_r(v346, v352);
												v354 = orr_r(v348, v353);
												v355 = bic_r(v346, v354);
												v356 = bic_r(v355, v121);
												v357 = any(&v356);
												if v357 {
													'b105: {
														v370 = mul_r(v347, splat(2u32 as u32));
														v372 = mul64(cat_w(v370, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v374 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v356, v370), 8);
														v375 = v27.wrapping_add(8u64);
														v377 = ld_u64((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v356, v370), 8);
														v378 = lo::<2, 4>(v374);
														v380 = lo::<2, 4>(shr64(v374, (32u64 as u32) % 64));
														v381 = and_r(v378, splat(65535u32 as u32));
														v382 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v378.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v384 = clt_r(v381, splat(4u32 as u32));
														v385 = bic_r(v356, v384);
														v386 = bsl_r(v385, v214, v207);
														v390 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v386.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v381, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v392 = ceq_r(v382, splat(1u32 as u32));
														v393 = and_r(v356, v392);
														v394 = bic_r(v356, v392);
														v396 = bsl_r(v393, clt_r(v390, v380), v349);
														v397 = any(&v394);
														if v397 {
															v404 = ceq_r(v382, splat(0u32 as u32));
															v405 = and_r(v394, v404);
															v406 = bic_r(v394, v404);
															v408 = bsl_r(v405, ceq_r(v390, v380), v396);
															v409 = any(&v406);
															if v409 {
																v425 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v380, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v427 = and_r(v390, splat(0xffff));
																v428 = clt_r(v427, splat(512u32 as u32));
																v429 = v428;
																v430 = and_r(v406, v429);
																v435 = lda_u32(add64(v425, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v427.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v430);
																v441 = bsl_r(v406, and_r(v428, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v435.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v427, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v408);
																v412 = v441;
																break 'b105;
															} else {
																v412 = v408;
																break 'b105;
															}
														} else {
															v412 = v396;
															break 'b105;
														}
													}
													v413 = v412;
													v414 = bic_r(v356, v413);
													v415 = lo::<2, 4>(v377);
													v420 = bsl_r(v356, bsl_r(v414, (lo::<2, 4>(shr64(v377, (32u64 as u32) % 64))), v415), v347);
													(v400, v401) = (v420, v412);
													break 'b96;
												} else {
													(v400, v401) = (v347, v349);
													break 'b96;
												}
											}
											if v357 {
												v444 = v350.wrapping_add(1u32);
												if v357 {
													if ((v444 < v72)) {
														(v346, v347, v348, v349, v350) = (v356, v400, v354, v401, v444);
														continue 'l78;
													} else {
														(v359, v360) = (v400, v401);
														break 'b73;
													}
												} else {
													(v359, v360) = (v400, v401);
													break 'b73;
												}
											} else {
												(v359, v360) = (v400, v401);
												break 'b73;
											}
										}
									} else {
										(v359, v360) = (v343, v329);
										break 'b73;
									}
								} else {
									(v359, v360) = (v343, v329);
									break 'b73;
								}
							}
							'b88: {
								v361 = bic_r(v336, v121);
								v362 = any(&v361);
								if v362 {
									v453 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v359.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v454 = and_r(v361, v453);
									v455 = f32::from_bits(2143289344u32 as u32);
									v456 = bsl_r(v454, splat(v455.to_bits()), v330);
									v457 = bsl_r(v454, splat(v455.to_bits()), v331);
									v458 = orr_r(v328, v454);
									v459 = bic_r(v361, v458);
									v460 = bic_r(v459, v121);
									v461 = any(&v460);
									if v461 {
										v473 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v359, splat((1i64 as i32) as u32)));
										v475 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v460, v327), 4);
										v479 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v460, v473), 8);
										v482 = ((lo::<2, 4>(v479)));
										v483 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v475.0[r], v482.0[r], v457.0[r]); r += 1; } R(_o) };
										v484 = bsl_r(v460, v483, v457);
										v488 = ((lo::<2, 4>(shr64(v479, (32u64 as u32) % 64))));
										v489 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v475.0[r], v488.0[r], v456.0[r]); r += 1; } R(_o) };
										v490 = bsl_r(v460, v489, v456);
										(v464, v465, v466) = (v458, v490, v484);
										break 'b88;
									} else {
										(v464, v465, v466) = (v458, v456, v457);
										break 'b88;
									}
								} else {
									(v464, v465, v466) = (v328, v330, v331);
									break 'b88;
								}
							}
							v467 = bic_r(v336, v464);
							v468 = bic_r(v467, v121);
							v469 = any(&v468);
							if v469 {
								v493 = add_r(v327, splat(1u32 as u32));
								(v326, v327, v328, v329, v330, v331) = (v468, v493, v464, v360, v465, v466);
								continue 'l49;
							} else {
								(v323, v324) = (v465, v466);
								break 'b50;
							}
						} else {
							(v323, v324) = (v330, v331);
							break 'b50;
						}
					} else {
						(v323, v324) = (v330, v331);
						break 'b50;
					}
				}
			} else {
				(v323, v324) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b61: {
			if v215 {
				(v501, v502, v503, v504, v505, v506) = (v200, v243, v41, splat(if v64 { u32::MAX } else { 0 }), v323, v324);
				'l60: loop {
					v507 = any(&v501);
					if v507 {
						v510 = clt_r(v502, v248);
						v511 = and_r(v501, v510);
						v512 = any(&v511);
						if v512 {
							'b91: {
								v516 = mul64(cat_w(v502, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v518 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v511, v502), 4);
								if v512 {
									if ((0u32 < v72)) {
										(v521, v522, v523, v524, v525) = (v511, v518, v41, v504, 0u32);
										'l99: loop {
											'b119: {
												v527 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v522.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v528 = and_r(v521, v527);
												v529 = orr_r(v523, v528);
												v530 = bic_r(v521, v529);
												v531 = bic_r(v530, v121);
												v532 = any(&v531);
												if v532 {
													'b125: {
														v545 = mul_r(v522, splat(2u32 as u32));
														v547 = mul64(cat_w(v545, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v549 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v531, v545), 8);
														v550 = v27.wrapping_add(8u64);
														v552 = ld_u64((0u64.wrapping_add((v550 as u64))) as *const u8, ix_on(v531, v545), 8);
														v553 = lo::<2, 4>(v549);
														v555 = lo::<2, 4>(shr64(v549, (32u64 as u32) % 64));
														v556 = and_r(v553, splat(65535u32 as u32));
														v557 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v553.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v127 {
															v563 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v556.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v567 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v563, splat(0u32 as u32)), splat(1))), v232);
															v572 = orr_r(v567, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v563, splat(1u32 as u32)), splat(1))), v233));
															v577 = orr_r(v572, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v563, splat(2u32 as u32)), splat(1))), v234));
															v582 = orr_r(v577, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v563, splat(3u32 as u32)), splat(1))), v235));
															v586 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v582.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v556, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v633 = v586;
															break 'b125;
														} else {
															v588 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v556.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v592 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(0u32 as u32)), splat(1))), v232);
															v597 = orr_r(v592, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(1u32 as u32)), splat(1))), v233));
															v602 = orr_r(v597, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(2u32 as u32)), splat(1))), v234));
															v607 = orr_r(v602, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(3u32 as u32)), splat(1))), v235));
															v612 = orr_r(v607, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(4u32 as u32)), splat(1))), v236));
															v617 = orr_r(v612, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(5u32 as u32)), splat(1))), v237));
															v622 = orr_r(v617, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(6u32 as u32)), splat(1))), v238));
															v627 = orr_r(v622, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(7u32 as u32)), splat(1))), v239));
															v631 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v627.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v556, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v633 = v631;
															break 'b125;
														}
													}
													'b137: {
														v635 = ceq_r(v557, splat(1u32 as u32));
														v636 = and_r(v531, v635);
														v637 = bic_r(v531, v635);
														v639 = bsl_r(v636, clt_r(v633, v555), v524);
														v640 = any(&v637);
														if v640 {
															v643 = ceq_r(v557, splat(0u32 as u32));
															v644 = and_r(v637, v643);
															v645 = bic_r(v637, v643);
															v647 = bsl_r(v644, ceq_r(v633, v555), v639);
															v648 = any(&v645);
															if v648 {
																v664 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v555, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v666 = and_r(v633, splat(0xffff));
																v667 = clt_r(v666, splat(512u32 as u32));
																v668 = v667;
																v669 = and_r(v645, v668);
																v674 = lda_u32(add64(v664, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v666.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v669);
																v680 = bsl_r(v645, and_r(v667, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v674.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v666, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v647);
																v651 = v680;
																break 'b137;
															} else {
																v651 = v647;
																break 'b137;
															}
														} else {
															v651 = v639;
															break 'b137;
														}
													}
													v652 = v651;
													v653 = bic_r(v531, v652);
													v654 = lo::<2, 4>(v552);
													v659 = bsl_r(v531, bsl_r(v653, (lo::<2, 4>(shr64(v552, (32u64 as u32) % 64))), v654), v522);
													(v560, v561) = (v659, v651);
													break 'b119;
												} else {
													(v560, v561) = (v522, v524);
													break 'b119;
												}
											}
											if v532 {
												v683 = v525.wrapping_add(1u32);
												if v532 {
													if ((v683 < v72)) {
														(v521, v522, v523, v524, v525) = (v531, v560, v529, v561, v683);
														continue 'l99;
													} else {
														(v534, v535) = (v560, v561);
														break 'b91;
													}
												} else {
													(v534, v535) = (v560, v561);
													break 'b91;
												}
											} else {
												(v534, v535) = (v560, v561);
												break 'b91;
											}
										}
									} else {
										(v534, v535) = (v518, v504);
										break 'b91;
									}
								} else {
									(v534, v535) = (v518, v504);
									break 'b91;
								}
							}
							'b112: {
								v536 = bic_r(v511, v121);
								v537 = any(&v536);
								if v537 {
									v692 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v534.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v693 = and_r(v536, v692);
									v694 = f32::from_bits(2143289344u32 as u32);
									v695 = bsl_r(v693, splat(v694.to_bits()), v505);
									v696 = bsl_r(v693, splat(v694.to_bits()), v506);
									v697 = orr_r(v503, v693);
									v698 = bic_r(v536, v697);
									v699 = bic_r(v698, v121);
									v700 = any(&v699);
									if v700 {
										v712 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v534, splat((1i64 as i32) as u32)));
										v714 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v699, v502), 4);
										v718 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v699, v712), 8);
										v721 = ((lo::<2, 4>(v718)));
										v722 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v714.0[r], v721.0[r], v696.0[r]); r += 1; } R(_o) };
										v723 = bsl_r(v699, v722, v696);
										v727 = ((lo::<2, 4>(shr64(v718, (32u64 as u32) % 64))));
										v728 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v714.0[r], v727.0[r], v695.0[r]); r += 1; } R(_o) };
										v729 = bsl_r(v699, v728, v695);
										(v703, v704, v705) = (v697, v729, v723);
										break 'b112;
									} else {
										(v703, v704, v705) = (v697, v695, v696);
										break 'b112;
									}
								} else {
									(v703, v704, v705) = (v503, v505, v506);
									break 'b112;
								}
							}
							v706 = bic_r(v511, v703);
							v707 = bic_r(v706, v121);
							v708 = any(&v707);
							if v708 {
								v732 = add_r(v502, splat(1u32 as u32));
								(v501, v502, v503, v504, v505, v506) = (v707, v732, v703, v535, v704, v705);
								continue 'l60;
							} else {
								(v498, v499) = (v705, v704);
								break 'b61;
							}
						} else {
							(v498, v499) = (v506, v505);
							break 'b61;
						}
					} else {
						(v498, v499) = (v506, v505);
						break 'b61;
					}
				}
			} else {
				(v498, v499) = (v324, v323);
				break 'b61;
			}
		}
		if v123 {
			v735 = mul_r(splat(2u32 as u32), v126);
			{ let i = words2(v735); stj_u32(v122, v498, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v740 = add_r(v735, splat(1u32 as u32));
			{ let i = words2(v740); stj_u32(v122, v499, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

