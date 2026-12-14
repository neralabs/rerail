//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
pub(super) unsafe extern "C" fn i71f3710654d87ec8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v15: R<2>;
	let mut v58: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u32;
	let mut v113: bool;
	let mut v120: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v125: R<2>;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u32;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u64;
	let mut v217: u64;
	let mut v220: R<4>;
	let mut v221: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v228: u32;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: R<2>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v259: u32;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v310: R<2>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v313: bool;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v502: u32;
	let mut v504: u32;
	let mut v506: u32;
	let mut v507: u32;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v514: R<4>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v522: R<4>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v538: R<2>;
	let mut v539: R<4>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v323: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v402: u32;
	let mut v403: u64;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<4>;
	let mut v416: u64;
	let mut v417: u64;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v431: R<2>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v438: R<2>;
	let mut v444: R<2>;
	let mut v450: R<2>;
	let mut v456: R<2>;
	let mut v462: R<2>;
	let mut v468: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v547: R<2>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v474: R<2>;
	let mut v544: R<4>;
	let mut v545: bool;
	let mut v548: R<2>;
	let mut v624: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v633: R<2>;
	let mut v338: R<2>;
	let mut v339: u32;
	let mut v334: R<2>;
	let mut v554: R<4>;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v644: R<4>;
	let mut v647: R<2>;
	let mut v650: R<2>;
	let mut v653: R<4>;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v340: bool;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v556: R<4>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v662: R<2>;
	let mut v666: R<2>;
	let mut v667: R<4>;
	let mut v668: R<4>;
	let mut v686: R<2>;
	let mut v687: u32;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v386: u32;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v566: R<2>;
	let mut v688: bool;
	let mut v673: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v880: u32;
	let mut v884: R<2>;
	let mut v887: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v351: u32;
	let mut v352: R<2>;
	let mut v355: R<4>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v342: R<2>;
	let mut v570: bool;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v744: R<2>;
	let mut v748: R<2>;
	let mut v751: R<2>;
	let mut v753: R<2>;
	let mut v757: R<2>;
	let mut v758: R<4>;
	let mut v759: R<4>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v899: R<4>;
	let mut v900: R<2>;
	let mut v361: u32;
	let mut v364: R<4>;
	let mut v368: R<4>;
	let mut v366: R<4>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v609: u32;
	let mut v701: R<4>;
	let mut v702: u64;
	let mut v704: u64;
	let mut v706: R<4>;
	let mut v707: u64;
	let mut v708: u64;
	let mut v715: R<4>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v774: R<2>;
	let mut v775: u32;
	let mut v768: R<2>;
	let mut v903: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v581: u32;
	let mut v582: R<2>;
	let mut v585: R<4>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v572: R<4>;
	let mut v721: u32;
	let mut v724: R<4>;
	let mut v725: R<4>;
	let mut v776: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v909: u32;
	let mut v910: u64;
	let mut v911: u64;
	let mut v913: R<2>;
	let mut v916: R<2>;
	let mut v918: R<4>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v930: R<2>;
	let mut v936: R<2>;
	let mut v942: R<2>;
	let mut v948: R<2>;
	let mut v950: R<4>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: bool;
	let mut v956: R<2>;
	let mut v373: i32;
	let mut v591: u32;
	let mut v596: i32;
	let mut v729: R<4>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v735: R<4>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v826: R<2>;
	let mut v827: u32;
	let mut v960: R<2>;
	let mut v963: R<2>;
	let mut v966: R<2>;
	let mut v968: R<4>;
	let mut v969: R<2>;
	let mut v972: R<2>;
	let mut v957: R<2>;
	let mut v958: bool;
	let mut v375: R<4>;
	let mut v384: R<2>;
	let mut v598: R<4>;
	let mut v607: R<2>;
	let mut v799: R<4>;
	let mut v800: u64;
	let mut v802: u64;
	let mut v804: R<4>;
	let mut v805: u64;
	let mut v806: u64;
	let mut v813: R<4>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v778: R<2>;
	let mut v779: R<4>;
	let mut v782: R<4>;
	let mut v791: R<2>;
	let mut v828: bool;
	let mut v824: R<2>;
	let mut v977: R<2>;
	let mut v979: R<4>;
	let mut v984: R<2>;
	let mut v990: R<2>;
	let mut v1007: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<4>;
	let mut v1015: R<2>;
	let mut v1016: u32;
	let mut v819: u32;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v995: u32;
	let mut v996: u64;
	let mut v997: R<4>;
	let mut v999: R<2>;
	let mut v1017: bool;
	let mut v849: R<4>;
	let mut v850: u64;
	let mut v852: u64;
	let mut v854: R<4>;
	let mut v855: u64;
	let mut v856: u64;
	let mut v863: R<4>;
	let mut v865: R<2>;
	let mut v866: bool;
	let mut v830: R<2>;
	let mut v831: R<4>;
	let mut v834: R<4>;
	let mut v1005: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: bool;
	let mut v869: u32;
	let mut v1029: u64;
	let mut v1031: u64;
	let mut v1033: R<4>;
	let mut v1034: u64;
	let mut v1035: u64;
	let mut v1042: R<4>;
	let mut v1044: R<2>;
	let mut v1045: bool;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v1048: u32;
	let mut v1054: R<2>;
	let mut v1057: R<2>;
	let mut v1064: R<4>;
	let mut v1072: R<2>;
	let mut v1073: bool;
	let mut v1075: u32;
	let mut v1076: u64;
	let mut v1077: R<4>;
	let mut v1078: u64;
	let mut v1083: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: bool;
	let mut v1101: u32;
	let mut v1102: u64;
	let mut v1103: u32;
	let mut v1104: u64;
	let mut v1106: u32;
	v15 = k;
	v58 = 0u32;
	v80 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v82 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v83 = (((a3 as u64)) as *const u32).read_unaligned();
	v84 = (fp as u64).wrapping_add(7936);
	v85 = (fp as u64).wrapping_add(72704);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(55808), v15[0], v15[1], v84.wrapping_sub(v85));
	v88 = fla((fp as u64).wrapping_add(7936), 176);
	v89 = (l64(v88)[first(&v15) & 7] as u64);
	core::ptr::copy((v89 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	v91 = i21caf6f2fed31640(cx, fp.wrapping_add(55808), v15[0], v15[1], a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v95 = i7ae4700ab417ae6a(cx, fp.wrapping_add(55808), v15[0], v15[1], v91);
			v99 = a1.wrapping_add((((v91.wrapping_mul(v80) as u64)).wrapping_mul(4u64)));
			v102 = a2.wrapping_add(((v91.wrapping_mul(v82) as u64)));
			v108 = ((v91.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v109 = a4.wrapping_add(v108);
			v110 = a5.wrapping_add(v108);
			v112 = (((v110.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 != 0u32);
			if v113 {
				v120 = v113;
				break 'b5;
			} else {
				v117 = (((v110.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v118 = (v117 != 0u32);
				v120 = v118;
				break 'b5;
			}
		}
		if v120 {
			return ;
		} else {
			v125 = add_r(splat(a27.wrapping_sub(v95).wrapping_mul(8u32) as u32), a28);
			v130 = (((v109.wrapping_add((((0u32.wrapping_add(v83) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v132 = cge_r(v125, splat(v130 as u32));
			v133 = and_r(v15, v132);
			v134 = bic_r(v15, v133);
			v135 = any(&v134);
			if v135 {
				v138 = (((v99.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v134[0], v134[1], v84, v138);
				v141 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v134[0], v134[1], v84, v141);
				v144 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v134[0], v134[1], v84, v144);
				v147 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v148 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v134[0], v134[1], v84, v147);
				v150 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v151 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v134[0], v134[1], v84, v150);
				v153 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v154 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v134[0], v134[1], v84, v153);
				v155 = v151.wrapping_add(324u64);
				v156 = (((v155 as u64)) as *const u32).read_unaligned();
				v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v125), splat(3u32 as u32))));
				v163 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v134, v160), 1);
				v166 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v163.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v167 = and_r(v134, v166);
				v168 = orr_r(v133, v167);
				v169 = bic_r(v134, v168);
				v170 = any(&v169);
				if v170 {
					v173 = (((v102 as u64)) as *const u32).read_unaligned();
					v175 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = if09828a595568d5e(cx, fp.wrapping_add(55808), v169[0], v169[1], v139, v148, v151, v125[0], v125[1], v173);
					v177 = ifcea34728cbd14c8(cx, fp.wrapping_add(55808), v169[0], v169[1], v139, v148, v151, v125[0], v125[1], v173, v175);
					v178 = cne_r(v177, splat(4294967295u32 as u32));
					v180 = and_r(v178, cne_r(v177, splat(4294967294u32 as u32)));
					v182 = and_r(v180, cne_r(v177, splat(4294967293u32 as u32)));
					v186 = ceq_r(and_r(v182, cne_r(v177, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v187 = and_r(v169, v186);
					v188 = orr_r(v168, v187);
					v189 = bic_r(v169, v188);
					v190 = any(&v189);
					if v190 {
						'b18: {
							v193 = (((v155 as u64)) as *const u32).read_unaligned();
							v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v193 as u32), v125), splat(0u32 as u32))));
							v200 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v189, v197), 1);
							v201 = if74594e327578f6f(cx, fp.wrapping_add(55808), v189[0], v189[1], v139, v200[0], v200[1], v173);
							v202 = and_r(v163, splat(268435455u32 as u32));
							v203 = add_r(v201, splat(8u32 as u32));
							v206 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v189, v203), 1);
							v207 = v99.wrapping_add(56u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v189[0], v189[1], v84, v208);
							v210 = v99.wrapping_add(60u64);
							v211 = (((v210 as u64)) as *const u32).read_unaligned();
							v212 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v189[0], v189[1], v84, v211);
							v214 = (((v99.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v215 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v189[0], v189[1], v84, v214);
							v216 = (fp as u64).wrapping_add(23552);
							v217 = (fp as u64).wrapping_add(59392);
							i03e130c56ffe4eeb(cx, fp.wrapping_add(55808), v189[0], v189[1], v99, v209, v212, 5u32, v175, 2u32, v215, v216.wrapping_sub(v217));
							v220 = fla((fp as u64).wrapping_add(23552), 56);
							v221 = (l64(v220)[first(&v189) & 7] as u64);
							core::ptr::copy((v221 as u64) as *const u8, (v216 as u64) as *mut u8, 56);
							v224 = (((v216.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(splat(v175.wrapping_mul(8u32) as u32), v177);
							v228 = (((v148.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v231 = add_r(add_r(splat(v228 as u32), mul_r(splat(128u32 as u32), v226)), splat(8u32 as u32));
							v234 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v231), 1);
							v235 = cne_r(v234, splat(0u32 as u32));
							v236 = i7326e6ac7d05f1df(cx, fp.wrapping_add(55808), v189[0], v189[1], v139, v201[0], v201[1]);
							v237 = v236;
							v238 = and_r(v189, v237);
							v239 = any(&v238);
							if v239 {
								v242 = fla((fp as u64).wrapping_add(27392), 24);
								v243 = { let c0: R<4> = splat64(v84 as u64); let c1: R<4> = splat64(v139 as u64); let c2: R<4> = splat64(v142 as u64); let c3: R<4> = splat64(v145 as u64); let c4: R<4> = splat64(v148 as u64); let c5: R<4> = splat64(v216 as u64); let c6: R<4> = splat64(v151 as u64); let c7: R<4> = splat64(v154 as u64); i96ec289089ad4944(cx, fp.wrapping_add(55808), v238[0], v238[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], c7[0], c7[1], c7[2], c7[3], v125[0], v125[1], v173, v175, v242[0], v242[1], v242[2], v242[3]) };
								v245 = ceq_r(v243, splat(4294967295u32 as u32));
								v246 = and_r(v238, v245);
								v247 = orr_r(v188, v246);
								v248 = bic_r(v238, v247);
								v249 = any(&v248);
								if v249 {
									'b25: {
										v256 = fla((fp as u64).wrapping_add(27396), 24);
										v257 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
										v259 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v260 = fla((fp as u64).wrapping_add(28416), 1);
										v261 = fla((fp as u64).wrapping_add(29184), 8);
										v262 = fla((fp as u64).wrapping_add(28672), 1);
										v263 = fla((fp as u64).wrapping_add(29440), 8);
										v264 = fla((fp as u64).wrapping_add(28928), 1);
										v265 = { let c0: R<4> = splat64(v154 as u64); ifdb8e950b37f113d(cx, fp.wrapping_add(55808), v248[0], v248[1], c0[0], c0[1], c0[2], c0[3], v243[0], v243[1], v257[0], v257[1], v259, v260[0], v260[1], v260[2], v260[3], v261[0], v261[1], v261[2], v261[3], v262[0], v262[1], v262[2], v262[3], v263[0], v263[1], v263[2], v263[3], v264[0], v264[1], v264[2], v264[3]) };
										v266 = i4592c0607ed6e6a2(cx, fp.wrapping_add(55808), v248[0], v248[1], v154, v243[0], v243[1]);
										v267 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
										v270 = add_r(v266, mul_r(splat(8u32 as u32), add_r(v267, splat(9u32 as u32))));
										v273 = ldg_u64_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v248, v270), 1);
										v274 = lo::<2, 4>(v273);
										v275 = i4592c0607ed6e6a2(cx, fp.wrapping_add(55808), v248[0], v248[1], v154, v243[0], v243[1]);
										v276 = i4592c0607ed6e6a2(cx, fp.wrapping_add(55808), v248[0], v248[1], v154, v243[0], v243[1]);
										v277 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
										v280 = add_r(v276, mul_r(splat(8u32 as u32), add_r(v277, splat(10u32 as u32))));
										v283 = ldg_u64_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v248, v280), 1);
										v284 = lo::<2, 4>(v283);
										v285 = cne_r(v274, splat(268435455u32 as u32));
										v286 = v285;
										v287 = and_r(v248, v286);
										v288 = cne_r(ld_u8(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
										v289 = v288;
										v290 = bic_r(v287, v289);
										v291 = cne_r(ld_u8(((fp as u64).wrapping_add(28672)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
										v294 = and_r(v285, orr_r(v288, v291));
										v295 = and_r(v248, v294);
										v296 = any(&v295);
										if v296 {
											v299 = fla((fp as u64).wrapping_add(27408), 24);
											v300 = ld_u32(((fp as u64).wrapping_add(27408)) as *const u8, iota(0), 24);
											v301 = add_r(splat(5u32 as u32), v300);
											v305 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v295, v301), 4);
											v306 = if29bf7ac1a461212(cx, fp.wrapping_add(55808), v295[0], v295[1], v84, v305[0], v305[1]);
											if v296 {
												(v310, v311, v312) = (v295, 0u32, v274);
												'l28: loop {
													'b42: {
														v313 = (v311 == 0u32);
														if v313 {
															v317 = cne_r(ld_u8(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
															v318 = and_r(v317, splat(1));
															v323 = v318;
															break 'b42;
														} else {
															v320 = cne_r(ld_u8(((fp as u64).wrapping_add(28672)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
															v321 = and_r(v320, splat(1));
															v323 = v321;
															break 'b42;
														}
													}
													'b56: {
														v326 = ceq_r(cne_r(v323, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2]));
														v327 = and_r(v310, v326);
														v328 = bic_r(v310, v327);
														v329 = bic_r(v328, v247);
														v330 = any(&v329);
														if v330 {
															(v338, v339) = (v329, 0u32);
															'l55: loop {
																'b74: {
																	v340 = any(&v338);
																	if v340 {
																		v344 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
																		v346 = clt_r(splat(v339 as u32), v344);
																		v347 = and_r(v338, v346);
																		v348 = any(&v347);
																		if v348 {
																			v351 = 8u32.wrapping_mul(v339);
																			v352 = add_r(v275, splat(v351 as u32));
																			v355 = ld_u64((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v347, v352), 1);
																			{ let c0: R<2> = splat(v339 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(55808), v347[0], v347[1], v306[0], v306[1], v306[2], v306[3], v312[0], v312[1], c0[0], c0[1], v355[0], v355[1], v355[2], v355[3]) };
																			v357 = bic_r(v347, v247);
																			v358 = any(&v357);
																			if v358 {
																				v361 = v339.wrapping_add(1u32);
																				(v338, v339) = (v357, v361);
																				continue 'l55;
																			} else {
																				break 'b74;
																			}
																		} else {
																			break 'b74;
																		}
																	} else {
																		break 'b74;
																	}
																}
																'b101: {
																	v342 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
																	if v313 {
																		v364 = ld64n((fp as u64).wrapping_add(29184) as u64);
																		v368 = v364;
																		break 'b101;
																	} else {
																		v366 = ld64n((fp as u64).wrapping_add(29440) as u64);
																		v368 = v366;
																		break 'b101;
																	}
																}
																'b131: {
																	if9cf7d82670453b4(cx, fp.wrapping_add(55808), v329[0], v329[1], v306[0], v306[1], v306[2], v306[3], v312[0], v312[1], v342[0], v342[1], v368[0], v368[1], v368[2], v368[3]);
																	if v313 {
																		v373 = (-1i64 as i32);
																		break 'b131;
																	} else {
																		v373 = (1i64 as i32);
																		break 'b131;
																	}
																}
																v375 = lda_u64(add64(v306, splat64(600u64 as u64)), v329);
																sta_u32(add64(v306, add64(v375, mul64(splat64(4u64 as u64), cat_w(v312, R([vdupq_n_u32(0); 2]))))), v329, splat(v373 as u32));
																{ let c0: R<2> = splat(v373 as u32); i089cef7ceae86991(cx, fp.wrapping_add(57344), v329[0], v329[1], v306[0], v306[1], v306[2], v306[3], v312[0], v312[1], c0[0], c0[1]) };
																v384 = bsl_r(v329, add_r(v312, splat(1u32 as u32)), v312);
																v334 = v384;
																break 'b56;
															}
														} else {
															v334 = v312;
															break 'b56;
														}
													}
													v335 = bic_r(v310, v247);
													v336 = any(&v335);
													if v336 {
														v386 = v311.wrapping_add(1u32);
														if v336 {
															if ((v386 < 2u32)) {
																(v310, v311, v312) = (v335, v386, v334);
																continue 'l28;
															} else {
																break 'b25;
															}
														} else {
															break 'b25;
														}
													} else {
														break 'b25;
													}
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
									if v249 {
										'b43: {
											v394 = cne_r(ld_u8(((fp as u64).wrapping_add(28928)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
											v397 = and_r(v394, cne_r(v284, splat(268435455u32 as u32)));
											v398 = and_r(v248, v397);
											v399 = any(&v398);
											if v399 {
												v402 = (((v207 as u64)) as *const u32).read_unaligned();
												v403 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v398[0], v398[1], v84, v402);
												v404 = fla((fp as u64).wrapping_add(30720), 384);
												v405 = fla((fp as u64).wrapping_add(27404), 24);
												v406 = ld_u32(((fp as u64).wrapping_add(27404)) as *const u8, iota(0), 24);
												v410 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v406), splat(2u32 as u32))));
												v413 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v398, v410), 1);
												v414 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
												v415 = fla((fp as u64).wrapping_add(43008), 384);
												v416 = (fp as u64).wrapping_add(43008);
												v417 = (fp as u64).wrapping_add(87552);
												{ let c0: R<4> = splat64(v84 as u64); ib099d99f23d39af4(cx, fp.wrapping_add(55808), v398[0], v398[1], c0[0], c0[1], c0[2], c0[3], v413[0], v413[1], v154, v275[0], v275[1], v414[0], v414[1], v416.wrapping_sub(v417)) };
												cpyb((fp as u64).wrapping_add(30720), (fp as u64).wrapping_add(43008), &v398, 384);
												v421 = mul_r(splat(8u32 as u32), v284);
												v424 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(0u32 as u32))));
												v426 = add64(splat64(v403 as u64), cat_w(v424, R([vdupq_n_u32(0); 2])));
												v427 = ld_u32(((fp as u64).wrapping_add(27404)) as *const u8, iota(0), 24);
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v424, 1, v398, v427);
												v431 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(1u32 as u32))));
												v433 = add64(splat64(v403 as u64), cat_w(v431, R([vdupq_n_u32(0); 2])));
												v434 = i287fc33d2de4e71c(cx, fp.wrapping_add(55808), v398[0], v398[1], v404[0], v404[1], v404[2], v404[3]);
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v431, 1, v398, v434);
												v438 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v438, 1, v398, splat(0u32 as u32));
												v444 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(3u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v444, 1, v398, splat(268435455u32 as u32));
												v450 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(4u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v450, 1, v398, splat(0u32 as u32));
												v456 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(5u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v456, 1, v398, splat(8u32 as u32));
												v462 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v462, 1, v398, splat(0u32 as u32));
												v468 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(7u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v468, 1, v398, splat(0u32 as u32));
												break 'b43;
											} else {
												break 'b43;
											}
										}
										v474 = orr_r(v247, v248);
										v252 = v474;
										break 'b18;
									} else {
										v252 = v247;
										break 'b18;
									}
								} else {
									v252 = v247;
									break 'b18;
								}
							} else {
								v252 = v188;
								break 'b18;
							}
						}
						v253 = bic_r(v189, v252);
						v254 = any(&v253);
						if v254 {
							'b33: {
								v476 = if106d533df51d3ab(cx, fp.wrapping_add(55808), v253[0], v253[1], v139, v201[0], v201[1]);
								v477 = v476;
								v478 = and_r(v253, v477);
								v479 = any(&v478);
								if v479 {
									v482 = i2caaa056c0719cfe(cx, fp.wrapping_add(55808), v478[0], v478[1], v84, v139, v142, v145, v148, v216, v151, v154, v125[0], v125[1], v173, v175);
									v483 = sub_r(v206, splat(1u32 as u32));
									v484 = ceq_r(v482, splat(4294967295u32 as u32));
									v486 = orr_r(v484, ceq_r(v202, splat(268435455u32 as u32)));
									v489 = orr_r(v486, ceq_r(v202, splat(268435454u32 as u32)));
									v490 = and_r(v478, v489);
									v491 = orr_r(v252, v490);
									v492 = bic_r(v478, v491);
									v493 = any(&v492);
									if v493 {
										'b45: {
											v502 = (((v154.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v504 = 384u32.wrapping_add(16u32.wrapping_mul(v502));
											v506 = (((v154.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v507 = 8u32.wrapping_mul(v506);
											v509 = add_r(splat(v504 as u32), mul_r(splat(v507 as u32), v482));
											v511 = add_r(v509, mul_r(splat(8u32 as u32), v483));
											v514 = ldg_u64_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v492, v511), 1);
											v515 = mul_r(splat(4u32 as u32), v482);
											v518 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v515, splat(1u32 as u32))));
											v521 = ldg_u32_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v492, v518), 1);
											v522 = cat_w(v521, R([vdupq_n_u32(0); 2]));
											v525 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v515, splat(2u32 as u32))));
											v528 = ldg_u32_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v492, v525), 1);
											v533 = add64(v514, orr_r(v522, shl64(cat_w(v528, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)));
											v534 = add_r(splat(5u32 as u32), v177);
											v538 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v492, v534), 4);
											v539 = if29bf7ac1a461212(cx, fp.wrapping_add(55808), v492[0], v492[1], v84, v538[0], v538[1]);
											if v493 {
												(v542, v543) = (0u32, v202);
												'l44: loop {
													'b57: {
														v544 = fla((fp as u64).wrapping_add(29184), 8);
														v545 = (v542 == 0u32);
														if v545 {
															v554 = v514;
															break 'b57;
														} else {
															v554 = v533;
															break 'b57;
														}
													}
													'b78: {
														{ let o = ld64n((fp as u64).wrapping_add(29184) as u64); st64n((fp as u64).wrapping_add(29184) as u64, bsl_w(v492, v554, o)); }
														v556 = ld64n((fp as u64).wrapping_add(29184) as u64);
														v558 = eq64(v556, splat64((0i64 as i64) as u64));
														v559 = and_r(v492, v558);
														v560 = bic_r(v492, v559);
														v561 = bic_r(v560, v491);
														v562 = any(&v561);
														if v562 {
															(v568, v569) = (v561, 0u32);
															'l77: loop {
																'b104: {
																	v570 = any(&v568);
																	if v570 {
																		v576 = clt_r(splat(v569 as u32), v483);
																		v577 = and_r(v568, v576);
																		v578 = any(&v577);
																		if v578 {
																			v581 = 8u32.wrapping_mul(v569);
																			v582 = add_r(v509, splat(v581 as u32));
																			v585 = ld_u64((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v577, v582), 1);
																			{ let c0: R<2> = splat(v569 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(55808), v577[0], v577[1], v539[0], v539[1], v539[2], v539[3], v543[0], v543[1], c0[0], c0[1], v585[0], v585[1], v585[2], v585[3]) };
																			v587 = bic_r(v577, v491);
																			v588 = any(&v587);
																			if v588 {
																				v591 = v569.wrapping_add(1u32);
																				(v568, v569) = (v587, v591);
																				continue 'l77;
																			} else {
																				break 'b104;
																			}
																		} else {
																			break 'b104;
																		}
																	} else {
																		break 'b104;
																	}
																}
																'b132: {
																	v572 = ld64n((fp as u64).wrapping_add(29184) as u64);
																	if9cf7d82670453b4(cx, fp.wrapping_add(55808), v561[0], v561[1], v539[0], v539[1], v539[2], v539[3], v543[0], v543[1], v483[0], v483[1], v572[0], v572[1], v572[2], v572[3]);
																	if v545 {
																		v596 = (-1i64 as i32);
																		break 'b132;
																	} else {
																		v596 = (1i64 as i32);
																		break 'b132;
																	}
																}
																v598 = lda_u64(add64(v539, splat64(600u64 as u64)), v561);
																sta_u32(add64(v539, add64(v598, mul64(splat64(4u64 as u64), cat_w(v543, R([vdupq_n_u32(0); 2]))))), v561, splat(v596 as u32));
																{ let c0: R<2> = splat(v596 as u32); i089cef7ceae86991(cx, fp.wrapping_add(57344), v561[0], v561[1], v539[0], v539[1], v539[2], v539[3], v543[0], v543[1], c0[0], c0[1]) };
																v607 = bsl_r(v561, add_r(v543, splat(1u32 as u32)), v543);
																v566 = v607;
																break 'b78;
															}
														} else {
															v566 = v543;
															break 'b78;
														}
													}
													if v493 {
														v609 = v542.wrapping_add(1u32);
														if v493 {
															if ((v609 < 2u32)) {
																(v542, v543) = (v609, v566);
																continue 'l44;
															} else {
																v547 = v566;
																break 'b45;
															}
														} else {
															v547 = v566;
															break 'b45;
														}
													} else {
														v547 = v566;
														break 'b45;
													}
												}
											} else {
												v547 = v202;
												break 'b45;
											}
										}
										v548 = orr_r(v491, v492);
										(v496, v497) = (v548, v547);
										break 'b33;
									} else {
										(v496, v497) = (v491, v202);
										break 'b33;
									}
								} else {
									(v496, v497) = (v252, v202);
									break 'b33;
								}
							}
							v498 = bic_r(v253, v496);
							v499 = any(&v498);
							if v499 {
								'b54: {
									v617 = iea143186463241a3(cx, fp.wrapping_add(55808), v498[0], v498[1], v139, v148, v151, v125[0], v125[1], v173);
									v619 = cne_r(v617, splat(4294967295u32 as u32));
									v620 = and_r(v498, v619);
									v621 = any(&v620);
									if v621 {
										v624 = i9941942c0427c230(cx, fp.wrapping_add(55808), v620[0], v620[1], v84, v139, v142, v145, v148, v216, v151, v154, v125[0], v125[1], v173, v175);
										v626 = ceq_r(v624, splat(4294967295u32 as u32));
										v627 = and_r(v620, v626);
										v628 = orr_r(v496, v627);
										v629 = bic_r(v620, v628);
										v630 = any(&v629);
										if v630 {
											'b69: {
												v637 = mul_r(splat(4u32 as u32), v624);
												v640 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v637, splat(2u32 as u32))));
												v643 = ldg_u32_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v629, v640), 1);
												v644 = cat_w(v643, R([vdupq_n_u32(0); 2]));
												v647 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v637, splat(1u32 as u32))));
												v650 = ldg_u32_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v629, v647), 1);
												v653 = add64(v644, sx64(v650));
												v654 = cne_r(v497, splat(268435455u32 as u32));
												v657 = and_r(v654, cne_r(v497, splat(268435454u32 as u32)));
												v658 = and_r(v629, v657);
												v659 = any(&v658);
												if v659 {
													v662 = add_r(splat(5u32 as u32), v177);
													v666 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v658, v662), 4);
													v667 = if29bf7ac1a461212(cx, fp.wrapping_add(55808), v658[0], v658[1], v84, v666[0], v666[1]);
													v668 = v667;
													(v686, v687) = (v658, 0u32);
													'l68: loop {
														'b97: {
															v688 = any(&v686);
															if v688 {
																v696 = clt_r(splat(v687 as u32), v206);
																v697 = and_r(v686, v696);
																v698 = any(&v697);
																if v698 {
																	v701 = v668;
																	v702 = (fp as u64).wrapping_add(55808);
																	core::ptr::copy((v84 as u64) as *const u8, (v702 as u64) as *mut u8, 176);
																	v704 = (fp as u64).wrapping_add(62464);
																	core::ptr::copy((v216 as u64) as *const u8, (v704 as u64) as *mut u8, 56);
																	v706 = fla((fp as u64).wrapping_add(65280), 296);
																	v707 = (fp as u64).wrapping_add(65280);
																	v708 = (fp as u64).wrapping_add(102912);
																	icdb71bb85820b513(cx, fp.wrapping_add(75264), v697[0], v697[1], v702, v139, v142, v145, v148, v704, v151, v707.wrapping_sub(v708));
																	v715 = { let c0: R<2> = add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v687))) as u32)); ib831cb2839b0f189(cx, fp.wrapping_add(75264), v697[0], v697[1], v706[0], v706[1], v706[2], v706[3], v125[0], v125[1], c0[0], c0[1]) };
																	{ let c0: R<2> = splat(v687 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(55808), v697[0], v697[1], v701[0], v701[1], v701[2], v701[3], v497[0], v497[1], c0[0], c0[1], v715[0], v715[1], v715[2], v715[3]) };
																	v717 = bic_r(v697, v628);
																	v718 = any(&v717);
																	if v718 {
																		v721 = v687.wrapping_add(1u32);
																		(v686, v687) = (v717, v721);
																		continue 'l68;
																	} else {
																		break 'b97;
																	}
																} else {
																	break 'b97;
																}
															} else {
																break 'b97;
															}
														}
														'b123: {
															v690 = bic_r(v658, v628);
															v691 = v235;
															v692 = and_r(v690, v691);
															v693 = any(&v692);
															if v693 {
																v724 = v668;
																v725 = i518f5b06bf0e643b(cx, fp.wrapping_add(55808), v692[0], v692[1], v84, v139, v148, v216, v151, v125[0], v125[1]);
																if9cf7d82670453b4(cx, fp.wrapping_add(55808), v692[0], v692[1], v724[0], v724[1], v724[2], v724[3], v497[0], v497[1], v206[0], v206[1], v725[0], v725[1], v725[2], v725[3]);
																break 'b123;
															} else {
																break 'b123;
															}
														}
														v729 = v668;
														v731 = eq64(v644, splat64((0i64 as i64) as u64));
														v732 = bic_r(v690, v731);
														v733 = bsl_r(v732, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
														v735 = lda_u64_o(add64(v729, splat64(600u64 as u64)), v690);
														sta_u32_o(add64(v729, add64(v735, mul64(splat64(4u64 as u64), cat_w(v497, R([vdupq_n_u32(0); 2]))))), v690, v733);
														i089cef7ceae86991(cx, fp.wrapping_add(57344), v690[0], v690[1], v729[0], v729[1], v729[2], v729[3], v497[0], v497[1], v733[0], v733[1]);
														break 'b69;
													}
												} else {
													break 'b69;
												}
											}
											v673 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v637, splat(3u32 as u32))));
											v676 = ldg_u32_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v629, v673), 1);
											v677 = eq64(v644, v653);
											v680 = orr_r(v677, ceq_r(v676, splat(268435455u32 as u32)));
											v681 = and_r(v629, v680);
											v682 = orr_r(v628, v681);
											v683 = bic_r(v629, v682);
											v684 = any(&v683);
											if v684 {
												'b112: {
													v744 = iea143186463241a3(cx, fp.wrapping_add(57856), v683[0], v683[1], v139, v148, v151, v125[0], v125[1], v173);
													v748 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v744), splat(4u32 as u32))));
													v751 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v683, v748), 1);
													v753 = add_r(splat(5u32 as u32), and_r(v751, splat(7)));
													v757 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v683, v753), 4);
													v758 = if29bf7ac1a461212(cx, fp.wrapping_add(55808), v683[0], v683[1], v84, v757[0], v757[1]);
													v759 = v758;
													v761 = lt64s(splat64((0i64 as i64) as u64), v644);
													v762 = and_r(v683, v761);
													v763 = any(&v762);
													if v763 {
														(v774, v775) = (v762, 0u32);
														'l111: loop {
															'b135: {
																v776 = any(&v774);
																if v776 {
																	v794 = clt_r(splat(v775 as u32), v206);
																	v795 = and_r(v774, v794);
																	v796 = any(&v795);
																	if v796 {
																		v799 = v759;
																		v800 = (fp as u64).wrapping_add(55808);
																		core::ptr::copy((v84 as u64) as *const u8, (v800 as u64) as *mut u8, 176);
																		v802 = (fp as u64).wrapping_add(62464);
																		core::ptr::copy((v216 as u64) as *const u8, (v802 as u64) as *mut u8, 56);
																		v804 = fla((fp as u64).wrapping_add(65280), 296);
																		v805 = (fp as u64).wrapping_add(65280);
																		v806 = (fp as u64).wrapping_add(102912);
																		icdb71bb85820b513(cx, fp.wrapping_add(75264), v795[0], v795[1], v800, v139, v142, v145, v148, v802, v151, v805.wrapping_sub(v806));
																		v813 = { let c0: R<2> = add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v775))) as u32)); ib831cb2839b0f189(cx, fp.wrapping_add(75264), v795[0], v795[1], v804[0], v804[1], v804[2], v804[3], v125[0], v125[1], c0[0], c0[1]) };
																		{ let c0: R<2> = splat(v775 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(55808), v795[0], v795[1], v799[0], v799[1], v799[2], v799[3], v676[0], v676[1], c0[0], c0[1], v813[0], v813[1], v813[2], v813[3]) };
																		v815 = bic_r(v795, v682);
																		v816 = any(&v815);
																		if v816 {
																			v819 = v775.wrapping_add(1u32);
																			(v774, v775) = (v815, v819);
																			continue 'l111;
																		} else {
																			break 'b135;
																		}
																	} else {
																		break 'b135;
																	}
																} else {
																	break 'b135;
																}
															}
															v778 = bic_r(v762, v682);
															v779 = v759;
															if9cf7d82670453b4(cx, fp.wrapping_add(55808), v778[0], v778[1], v779[0], v779[1], v779[2], v779[3], v676[0], v676[1], v206[0], v206[1], v644[0], v644[1], v644[2], v644[3]);
															v782 = lda_u64_o(add64(v779, splat64(600u64 as u64)), v778);
															sta_u32_o(add64(v779, add64(v782, mul64(splat64(4u64 as u64), cat_w(v676, R([vdupq_n_u32(0); 2]))))), v778, splat((-1i64 as i32) as u32));
															{ let c0: R<2> = splat((-1i64 as i32) as u32); i089cef7ceae86991(cx, fp.wrapping_add(57344), v778[0], v778[1], v779[0], v779[1], v779[2], v779[3], v676[0], v676[1], c0[0], c0[1]) };
															v791 = bsl_r(v778, add_r(v676, splat(1u32 as u32)), v676);
															v768 = v791;
															break 'b112;
														}
													} else {
														v768 = v676;
														break 'b112;
													}
												}
												'b137: {
													v770 = lt64s(splat64((0i64 as i64) as u64), v653);
													v771 = and_r(v683, v770);
													v772 = any(&v771);
													if v772 {
														(v826, v827) = (v771, 0u32);
														'l136: loop {
															'b150: {
																v828 = any(&v826);
																if v828 {
																	v844 = clt_r(splat(v827 as u32), v206);
																	v845 = and_r(v826, v844);
																	v846 = any(&v845);
																	if v846 {
																		v849 = v759;
																		v850 = (fp as u64).wrapping_add(55808);
																		core::ptr::copy((v84 as u64) as *const u8, (v850 as u64) as *mut u8, 176);
																		v852 = (fp as u64).wrapping_add(62464);
																		core::ptr::copy((v216 as u64) as *const u8, (v852 as u64) as *mut u8, 56);
																		v854 = fla((fp as u64).wrapping_add(65280), 296);
																		v855 = (fp as u64).wrapping_add(65280);
																		v856 = (fp as u64).wrapping_add(102912);
																		icdb71bb85820b513(cx, fp.wrapping_add(75264), v845[0], v845[1], v850, v139, v142, v145, v148, v852, v151, v855.wrapping_sub(v856));
																		v863 = { let c0: R<2> = add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v827))) as u32)); ib831cb2839b0f189(cx, fp.wrapping_add(75264), v845[0], v845[1], v854[0], v854[1], v854[2], v854[3], v125[0], v125[1], c0[0], c0[1]) };
																		{ let c0: R<2> = splat(v827 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(55808), v845[0], v845[1], v849[0], v849[1], v849[2], v849[3], v768[0], v768[1], c0[0], c0[1], v863[0], v863[1], v863[2], v863[3]) };
																		v865 = bic_r(v845, v682);
																		v866 = any(&v865);
																		if v866 {
																			v869 = v827.wrapping_add(1u32);
																			(v826, v827) = (v865, v869);
																			continue 'l136;
																		} else {
																			break 'b150;
																		}
																	} else {
																		break 'b150;
																	}
																} else {
																	break 'b150;
																}
															}
															v830 = bic_r(v771, v682);
															v831 = v759;
															if9cf7d82670453b4(cx, fp.wrapping_add(55808), v830[0], v830[1], v831[0], v831[1], v831[2], v831[3], v768[0], v768[1], v206[0], v206[1], v653[0], v653[1], v653[2], v653[3]);
															v834 = lda_u64_o(add64(v831, splat64(600u64 as u64)), v830);
															sta_u32_o(add64(v831, add64(v834, mul64(splat64(4u64 as u64), cat_w(v768, R([vdupq_n_u32(0); 2]))))), v830, splat((1i64 as i32) as u32));
															{ let c0: R<2> = splat((1i64 as i32) as u32); i089cef7ceae86991(cx, fp.wrapping_add(57344), v830[0], v830[1], v831[0], v831[1], v831[2], v831[3], v768[0], v768[1], c0[0], c0[1]) };
															break 'b137;
														}
													} else {
														break 'b137;
													}
												}
												v824 = orr_r(v682, v683);
												v633 = v824;
												break 'b54;
											} else {
												v633 = v682;
												break 'b54;
											}
										} else {
											v633 = v628;
											break 'b54;
										}
									} else {
										v633 = v496;
										break 'b54;
									}
								}
								v634 = bic_r(v498, v633);
								v635 = any(&v634);
								if v635 {
									v873 = ceq_r(v497, splat(268435455u32 as u32));
									v874 = and_r(v634, v873);
									v875 = orr_r(v633, v874);
									v876 = bic_r(v634, v875);
									v877 = any(&v876);
									if v877 {
										'b100: {
											v880 = (((v155 as u64)) as *const u32).read_unaligned();
											v884 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v880 as u32), v125), splat(2u32 as u32))));
											v887 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v876, v884), 1);
											v889 = v887;
											v890 = i4919f1ef33957372(cx, fp.wrapping_add(55808), v876[0], v876[1], v139, v148, v151, v125[0], v125[1], v173, v175);
											v891 = ibebadab1f2c2b0d7(cx, fp.wrapping_add(55808), v876[0], v876[1], v84, v139, v142, v145, v148, v216, v151, v154, v125[0], v125[1], v201[0], v201[1], v890[0], v890[1], v173, v175);
											v893 = and_r(v235, splat(if ((v224 != 0u32)) { u32::MAX } else { 0 }));
											v894 = v893;
											v895 = and_r(v876, v894);
											v896 = any(&v895);
											if v896 {
												v899 = fla((fp as u64).wrapping_add(28160), 128);
												v900 = { let c0: R<4> = splat64(v84 as u64); let c1: R<4> = splat64(v139 as u64); let c2: R<4> = splat64(v142 as u64); let c3: R<4> = splat64(v145 as u64); let c4: R<4> = splat64(v148 as u64); let c5: R<4> = splat64(v216 as u64); let c6: R<4> = splat64(v151 as u64); iae0663e768b73480(cx, fp.wrapping_add(55808), v895[0], v895[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], v125[0], v125[1], v201[0], v201[1], v899[0], v899[1], v899[2], v899[3]) };
												break 'b100;
											} else {
												break 'b100;
											}
										}
										'b130: {
											v903 = v889;
											v905 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v903.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v906 = and_r(v876, v905);
											v907 = any(&v906);
											if v907 {
												'b138: {
													v909 = (((v207 as u64)) as *const u32).read_unaligned();
													v910 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v906[0], v906[1], v84, v909);
													v911 = (fp as u64).wrapping_add(55808);
													core::ptr::copy((v84 as u64) as *const u8, (v911 as u64) as *mut u8, 176);
													v913 = mul_r(splat(8u32 as u32), v176);
													v916 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v913, splat(2u32 as u32))));
													v918 = add64(splat64(v148 as u64), cat_w(v916, R([vdupq_n_u32(0); 2])));
													v919 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v906, v916), 1);
													v920 = i841d9182564fed60(cx, fp.wrapping_add(63488), v906[0], v906[1], v911, v154, v891[0], v891[1], v206[0], v206[1], v919[0], v919[1]);
													v921 = mul_r(splat(8u32 as u32), v497);
													v924 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(0u32 as u32))));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v924, 1, v906, v176);
													v930 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(1u32 as u32))));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v930, 1, v906, v920);
													v936 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(2u32 as u32))));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v936, 1, v906, splat(0u32 as u32));
													v942 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(3u32 as u32))));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v942, 1, v906, splat(268435455u32 as u32));
													v948 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(4u32 as u32))));
													v950 = add64(splat64(v910 as u64), cat_w(v948, R([vdupq_n_u32(0); 2])));
													v951 = and_r(v906, v894);
													v952 = bic_r(v906, v894);
													v953 = any(&v951);
													if v953 {
														v960 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v951, v916), 1);
														v963 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v913, splat(1u32 as u32))));
														v966 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v951, v963), 1);
														v968 = { let c0: R<2> = sub_r(v966, splat(1u32 as u32)); ibe9dff4241179e57(cx, fp.wrapping_add(55808), v951[0], v951[1], v84, v960[0], v960[1], v920[0], v920[1], c0[0], c0[1]) };
														v969 = lo::<2, 4>(v968);
														v972 = v969;
														break 'b138;
													} else {
														v972 = splat(v58 as u32);
														break 'b138;
													}
												}
												'b151: {
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v948, 1, v906, bsl_r(v952, splat(0u32 as u32), v972));
													v977 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(5u32 as u32))));
													v979 = add64(splat64(v910 as u64), cat_w(v977, R([vdupq_n_u32(0); 2])));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v977, 1, v906, bsl_r(v952, splat(0u32 as u32), splat(1u32 as u32)));
													v984 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(6u32 as u32))));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v984, 1, v906, splat(0u32 as u32));
													v990 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(7u32 as u32))));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v990, 1, v906, splat(0u32 as u32));
													if v953 {
														v995 = (((v210 as u64)) as *const u32).read_unaligned();
														v996 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v951[0], v951[1], v84, v995);
														v997 = fla((fp as u64).wrapping_add(28160), 128);
														v999 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														{ let c0: R<4> = splat64(v84 as u64); let c1: R<4> = splat64(v148 as u64); let c2: R<4> = splat64(v216 as u64); let c3: R<4> = splat64(v996 as u64); let c4: R<2> = splat(if false { u32::MAX } else { 0 }); let c5: R<2> = orr_r(v999, add_r(v497, splat(1u32 as u32))); i07b3dcb1c38e08b5(cx, fp.wrapping_add(55808), v951[0], v951[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v177[0], v177[1], v997[0], v997[1], v997[2], v997[3], v206[0], v206[1], c4[0], c4[1], c5[0], c5[1]) };
														break 'b151;
													} else {
														break 'b151;
													}
												}
												v1005 = orr_r(v875, v906);
												v956 = v1005;
												break 'b130;
											} else {
												v956 = v875;
												break 'b130;
											}
										}
										v957 = bic_r(v876, v956);
										v958 = any(&v957);
										if v958 {
											v1007 = add_r(splat(5u32 as u32), v177);
											v1011 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v957, v1007), 4);
											v1012 = if29bf7ac1a461212(cx, fp.wrapping_add(55808), v957[0], v957[1], v84, v1011[0], v1011[1]);
											(v1015, v1016) = (v957, 0u32);
											'l147: loop {
												'b158: {
													v1017 = any(&v1015);
													if v1017 {
														v1024 = clt_r(splat(v1016 as u32), v206);
														v1025 = and_r(v1015, v1024);
														v1026 = any(&v1025);
														if v1026 {
															v1029 = (fp as u64).wrapping_add(55808);
															core::ptr::copy((v84 as u64) as *const u8, (v1029 as u64) as *mut u8, 176);
															v1031 = (fp as u64).wrapping_add(62464);
															core::ptr::copy((v216 as u64) as *const u8, (v1031 as u64) as *mut u8, 56);
															v1033 = fla((fp as u64).wrapping_add(65280), 296);
															v1034 = (fp as u64).wrapping_add(65280);
															v1035 = (fp as u64).wrapping_add(102912);
															icdb71bb85820b513(cx, fp.wrapping_add(75264), v1025[0], v1025[1], v1029, v139, v142, v145, v148, v1031, v151, v1034.wrapping_sub(v1035));
															v1042 = { let c0: R<2> = add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v1016))) as u32)); ib831cb2839b0f189(cx, fp.wrapping_add(75264), v1025[0], v1025[1], v1033[0], v1033[1], v1033[2], v1033[3], v125[0], v125[1], c0[0], c0[1]) };
															{ let c0: R<2> = splat(v1016 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(55808), v1025[0], v1025[1], v1012[0], v1012[1], v1012[2], v1012[3], v497[0], v497[1], c0[0], c0[1], v1042[0], v1042[1], v1042[2], v1042[3]) };
															v1044 = bic_r(v1025, v956);
															v1045 = any(&v1044);
															if v1045 {
																v1048 = v1016.wrapping_add(1u32);
																(v1015, v1016) = (v1044, v1048);
																continue 'l147;
															} else {
																break 'b158;
															}
														} else {
															break 'b158;
														}
													} else {
														break 'b158;
													}
												}
												'b163: {
													v1019 = v235;
													v1020 = and_r(v957, v1019);
													v1021 = any(&v1020);
													if v1021 {
														v1054 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v891), splat(2u32 as u32))));
														v1057 = ldg_u32_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v1020, v1054), 1);
														{ let c0: R<4> = cat_w(sub_r(splat(4294967295u32 as u32), v1057), R([vdupq_n_u32(0); 2])); if9cf7d82670453b4(cx, fp.wrapping_add(55808), v1020[0], v1020[1], v1012[0], v1012[1], v1012[2], v1012[3], v497[0], v497[1], v206[0], v206[1], c0[0], c0[1], c0[2], c0[3]) };
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b166: {
													v1064 = lda_u64_o(add64(v1012, splat64(600u64 as u64)), v957);
													sta_u32_o(add64(v1012, add64(v1064, mul64(splat64(4u64 as u64), cat_w(v497, R([vdupq_n_u32(0); 2]))))), v957, v903);
													i089cef7ceae86991(cx, fp.wrapping_add(57344), v957[0], v957[1], v1012[0], v1012[1], v1012[2], v1012[3], v497[0], v497[1], v903[0], v903[1]);
													v1072 = and_r(v957, v894);
													v1073 = any(&v1072);
													if v1073 {
														v1075 = (((v210 as u64)) as *const u32).read_unaligned();
														v1076 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v1072[0], v1072[1], v84, v1075);
														v1077 = fla((fp as u64).wrapping_add(28160), 128);
														v1078 = (fp as u64).wrapping_add(55808);
														core::ptr::copy((v84 as u64) as *const u8, (v1078 as u64) as *mut u8, 176);
														v1083 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v176), splat(2u32 as u32))));
														v1086 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v1072, v1083), 1);
														v1087 = i841d9182564fed60(cx, fp.wrapping_add(63488), v1072[0], v1072[1], v1078, v154, v891[0], v891[1], v206[0], v206[1], v1086[0], v1086[1]);
														v1088 = cne_r(v1087, splat(4294967295u32 as u32));
														v1089 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														{ let c0: R<4> = splat64(v84 as u64); let c1: R<4> = splat64(v148 as u64); let c2: R<4> = splat64(v216 as u64); let c3: R<4> = splat64(v1076 as u64); let c4: R<2> = orr_r(v1089, add_r(v497, splat(1u32 as u32))); i07b3dcb1c38e08b5(cx, fp.wrapping_add(55808), v1072[0], v1072[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v177[0], v177[1], v1077[0], v1077[1], v1077[2], v1077[3], v206[0], v206[1], v1088[0], v1088[1], c4[0], c4[1]) };
														break 'b166;
													} else {
														break 'b166;
													}
												}
												v1097 = and_r(v893, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v903.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v1098 = and_r(v957, v1097);
												v1099 = any(&v1098);
												if v1099 {
													v1101 = (((v210 as u64)) as *const u32).read_unaligned();
													v1102 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v1098[0], v1098[1], v84, v1101);
													v1103 = (((v207 as u64)) as *const u32).read_unaligned();
													v1104 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v1098[0], v1098[1], v84, v1103);
													v1106 = (((v1104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
													{ let c0: R<4> = splat64(v1102 as u64); let c1: R<2> = splat(v1106 as u32); ie219542852171c18(cx, fp.wrapping_add(55808), v1098[0], v1098[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v177[0], v177[1], v1012[0], v1012[1], v1012[2], v1012[3], v497[0], v497[1]) };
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `src_diff`, called.
pub(super) unsafe extern "C" fn i71f8567d2e71261e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: i32;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v82: u64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0i32;
		v13 = add64(a0, splat64(176u64 as u64));
		v14 = lda_u64(v13, v1);
		v16 = ne64(v14, splat64(0u64 as u64));
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(v13, v17);
			v22 = lda_u64_o(add64(v20, splat64(600u64 as u64)), v17);
			v28 = lda_u32_o(add64(v20, add64(v22, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v17);
			(v31, v32) = (v17, v28);
			break 'b3;
		} else {
			(v31, v32) = (v5, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v1, v31);
		v34 = any(&v33);
		if v34 {
			'b11: {
				v36 = fla((fp as u64).wrapping_add(7168), 4);
				v82 = (fp as u64).wrapping_add(7168);
				v37 = fla((fp as u64).wrapping_add(7424), 1);
				v38 = fla((fp as u64).wrapping_add(10240), 80);
				v39 = (fp as u64).wrapping_add(10240);
				v40 = (fp as u64).wrapping_add(29696);
				i60b1b5b399eb10a7(cx, fp.wrapping_add(13312), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v82, v37[0], v37[1], v37[2], v37[3], v39.wrapping_sub(v40));
				v44 = ld_u64(((fp as u64).wrapping_add(10240).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v46 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v48 = cne_r(ld_u8(((fp as u64).wrapping_add(10240).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v49 = cne_r(ld_u8(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v50 = v49;
				v51 = bic_r(v33, v50);
				v52 = any(&v51);
				if v52 {
					'b12: {
						v57 = v48;
						v58 = and_r(v51, v57);
						v59 = bic_r(v51, v57);
						v60 = any(&v58);
						if v60 {
							v66 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v67 = sub_r(v66, v46);
							v69 = lda_u64_o(add64(v44, splat64(600u64 as u64)), v58);
							v75 = lda_u32_o(add64(v44, add64(v69, mul64(splat64(4u64 as u64), cat_w(v67, R([vdupq_n_u32(0); 2]))))), v58);
							v78 = v75;
							break 'b12;
						} else {
							v78 = splat(v7 as u32);
							break 'b12;
						}
					}
					v80 = bsl_r(v51, bsl_r(v59, splat((1i64 as i32) as u32), v78), splat((-1i64 as i32) as u32));
					v63 = v80;
					break 'b11;
				} else {
					v63 = splat((-1i64 as i32) as u32);
					break 'b11;
				}
			}
			v64 = bsl_r(v33, v63, v32);
			v55 = v64;
			break 'b8;
		} else {
			v55 = v32;
			break 'b8;
		}
	}
	return v55;
}

/// `bloom_word_at`, called.
pub(super) unsafe extern "C" fn i71f9411c6a30b034(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = { let c0: R<2> = ({ let w0 = words2(a3); let w1 = words2(a2); let mut _o = [0u32; 8]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }); i412eecac046176e0(cx, fp.wrapping_add(2048), v2[0], v2[1], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
			v26 = lda_u64_o(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lo::<2, 4>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v33 = lda_u32_o(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v2);
			v37 = lo::<2, 4>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), ({ let w0 = words2(a3); let w1 = words2(a2); let mut _o = [0u32; 8]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) })));
			v44 = v40;
			break 'b3;
		} else {
			v42 = ifb1ed543f1d5944c(cx, fp.wrapping_add(0), v2[0], v2[1], v9, v13, a2[0], a2[1], a3[0], a3[1]);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `state_owner`, called.
pub(super) unsafe extern "C" fn i71fddba0aa4369b6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v26: R<2>;
	let mut v65: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	(v14, v15, v16, v17, v18, v19, v20, v21) = (v0, a1, 0u32, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), v5);
	'l1: loop {
		'b6: {
			v22 = any(&v14);
			if v22 {
				v29 = cne_r(v15, splat(4294967295u32 as u32));
				v32 = and_r(v29, splat(if ((v16 < 65u32)) { u32::MAX } else { 0 }));
				v33 = and_r(v14, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla((fp as u64).wrapping_add(9216), 80);
					v38 = (fp as u64).wrapping_add(9216);
					v39 = (fp as u64).wrapping_add(20992);
					ifb83bfaadca1cf06(cx, fp.wrapping_add(12288), v33[0], v33[1], a0, v15[0], v15[1], v38.wrapping_sub(v39));
					v43 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v45 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v47 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v43, v17);
					v49 = bsl_r(v33, v45, v18);
					v50 = bsl_r(v33, v47, v19);
					v52 = cge_r(splat(a2 as u32), v48);
					v53 = and_r(v33, v52);
					v55 = clt_r(splat(a2 as u32), v49);
					v56 = bic_r(v53, v55);
					v58 = bsl_r(v53, bsl_r(v56, splat(4294967295u32 as u32), v15), v20);
					v59 = orr_r(v21, v53);
					v60 = bic_r(v33, v59);
					v61 = bsl_r(v60, v50, v15);
					v62 = any(&v60);
					if v62 {
						v65 = v16.wrapping_add(1u32);
						(v14, v15, v16, v17, v18, v19, v20, v21) = (v60, v61, v65, v48, v49, v50, v58, v59);
						continue 'l1;
					} else {
						(v24, v25) = (v59, v58);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `probe_of_key`, called.
pub(super) unsafe extern "C" fn i71fe963988dc06e0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v17: R<4>;
	let mut v47: u64;
	let mut v52: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v55: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v42 = clt_r(splat(v13 as u32), a4);
				v43 = and_r(v12, v42);
				v44 = any(&v43);
				if v44 {
					v47 = (v13 as u64);
					v52 = bsl_w(v43, orr_r(v14, splat64(v47.wrapping_shl(((4u32.wrapping_mul(v13) as u64)) as u32) as u64)), v14);
					if v44 {
						v55 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v43, v55, v52);
						continue 'l1;
					} else {
						v17 = v52;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		v18 = (fp as u64).wrapping_add(38656);
		v19 = (fp as u64).wrapping_add(94208);
		iff83f045f382973f(cx, fp.wrapping_add(75776), v1[0], v1[1], a0, a1[0], a1[1], v18.wrapping_sub(v19));
		v22 = fla((fp as u64).wrapping_add(38960), 384);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(38960)).wrapping_add(j as u64 * 384)) as *mut u8);
		v24 = fla((fp as u64).wrapping_add(38832), 384);
		stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(38832)).wrapping_add(j as u64 * 384)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(38952), 384);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38952)).wrapping_add(j as u64 * 384)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(38936), 384);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(38936)).wrapping_add(j as u64 * 384)) as *mut u8);
		v30 = fla((fp as u64).wrapping_add(38944), 384);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(38944)).wrapping_add(j as u64 * 384)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(38656), 384);
		v33 = fla((fp as u64).wrapping_add(63488), 4);
		v35 = fla((fp as u64).wrapping_add(6912), 4);
		v37 = fla((fp as u64).wrapping_add(19456), 384);
		cpyb((fp as u64).wrapping_add(19456).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(38656), &v1, 384);
		return ;
	}
}

/// `consolidate_pscan_inner`, called.
pub(super) unsafe extern "C" fn i721c8195e83e75e9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: u64;
	let mut v124: u64;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v148: u64;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(63488);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(46592), v6[0], v6[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v6) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(46592), v6[0], v6[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46592), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v50) as u64)));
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
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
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
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = (fp as u64).wrapping_add(20992);
			v124 = (fp as u64).wrapping_add(66560);
			i767a4e028e321af8(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v67, v70, true, v123.wrapping_sub(v124));
			v128 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = v67.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v130);
			v132 = (fp as u64).wrapping_add(34816);
			v133 = (fp as u64).wrapping_add(49664);
			i7489e3539928ab5c(cx, fp.wrapping_add(46592), v6[0], v6[1], v131, v128[0], v128[1], v132.wrapping_sub(v133));
			v136 = (((v129 as u64)) as *const u32).read_unaligned();
			v137 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v136);
			v139 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v140 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v139);
			v141 = fla((fp as u64).wrapping_add(34816), 64);
			v142 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v144 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v146 = lda_u32_o(add64(v144, splat64(4u64 as u64)), v6);
			v147 = (fp as u64).wrapping_add(39168);
			v148 = (fp as u64).wrapping_add(60416);
			{ let c0: R<4> = splat64(v140 as u64); if90de104be2fec94(cx, fp.wrapping_add(46592), v6[0], v6[1], c0[0], c0[1], c0[2], c0[3], v122[0], v122[1], v122[2], v122[3], v146[0], v146[1], v147.wrapping_sub(v148)) };
			i2a26dd88bc564153(cx, fp.wrapping_add(46592), v6[0], v6[1], v141[0], v141[1], v141[2], v141[3], v137, a30[0], a30[1], a31, a27, v78);
			v152 = fla((fp as u64).wrapping_add(39168), 104);
			i5b283861c1f6a849(cx, fp.wrapping_add(46592), v6[0], v6[1], v141[0], v141[1], v141[2], v141[3], v152[0], v152[1], v152[2], v152[3], a30[0], a30[1], a31, a28);
			return ;
		}
	}
}

/// `ch_pv_head_rel`, called.
pub(super) unsafe extern "C" fn i721d6add9a571f4d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v0: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v101: R<4>;
	'b5: {
		v0 = k;
		v15 = add64(a1, splat64(28u64 as u64));
		v16 = lda_u32(v15, v0);
		v18 = ceq_r(v16, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v21 = lda_u64(add64(a1, splat64(16u64 as u64)), v19);
		v22 = bic_r(v0, v19);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = add64(a1, splat64(32u64 as u64));
				v26 = lda_u32(v25, v22);
				v30 = lda_u32_o(add64(a0, cat_w(add_r(v26, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v22);
				v31 = lda_u32(v25, v22);
				v35 = lda_u32_o(add64(a0, cat_w(add_r(v31, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v22);
				v36 = lda_u32(v15, v22);
				v38 = ceq_r(v36, splat(1u32 as u32));
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v46 = lda_u32(add64(a1, splat64(24u64 as u64)), v39);
					v48 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v46.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v53 = bsl_w(v39, cat_w(orr_r(v48, add_r(mul_r(splat(4u32 as u32), v30), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])), v21);
					v54 = orr_r(v19, v39);
					(v57, v58) = (v54, v53);
					break 'b6;
				} else {
					(v57, v58) = (v19, v21);
					break 'b6;
				}
			}
			v59 = bic_r(v22, v57);
			v60 = any(&v59);
			if v60 {
				'b11: {
					v63 = lda_u32(add64(a1, splat64(52u64 as u64)), v59);
					v65 = ceq_r(v63, splat(1u32 as u32));
					v66 = and_r(v59, v65);
					v67 = any(&v66);
					if v67 {
						v71 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
						v73 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v71.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v78 = bsl_w(v66, cat_w(orr_r(v73, add_r(mul_r(splat(4u32 as u32), v30), splat(3u32 as u32))), R([vdupq_n_u32(0); 2])), v58);
						v79 = orr_r(v57, v66);
						(v82, v83) = (v79, v78);
						break 'b11;
					} else {
						(v82, v83) = (v57, v58);
						break 'b11;
					}
				}
				v84 = bic_r(v59, v82);
				v85 = any(&v84);
				if v85 {
					v88 = lda_u32(add64(a1, splat64(24u64 as u64)), v84);
					v89 = ceq_r(v35, splat(3u32 as u32));
					v92 = orr_r(v89, ceq_r(v35, splat(4u32 as u32)));
					v93 = bic_r(v84, v92);
					v94 = bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32));
					v96 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v88.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v101 = bsl_w(v84, cat_w(orr_r(v96, add_r(mul_r(splat(4u32 as u32), v30), v94)), R([vdupq_n_u32(0); 2])), v83);
					v43 = v101;
					break 'b5;
				} else {
					v43 = v83;
					break 'b5;
				}
			} else {
				v43 = v58;
				break 'b5;
			}
		} else {
			v43 = v21;
			break 'b5;
		}
	}
	return v43;
}

/// `cache_find`, called.
pub(super) unsafe extern "C" fn i722026e60b8d2ee4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v41: R<2>;
	let mut v29: u32;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	let mut v82: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v41 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = v25.wrapping_sub(1u32);
			if ((((v25 & v29)) != 0u32)) {
				v41 = splat(4294967295u32 as u32);
				break 'b6;
			} else {
				'b12: {
					v34 = (((v14 as u64)) as *const u64).read_unaligned();
					v36 = ((v34 as u32)).wrapping_add(32u32);
					v37 = i430f0037dedd57b3(cx, fp.wrapping_add(3072), v1[0], v1[1], a1[0], a1[1], a2, a3[0], a3[1], a3[2], a3[3]);
					v38 = and_r(v37, splat(v29 as u32));
					if ((0u32 < v25)) {
						(v43, v44, v45, v46, v47) = (v1, v38, splat(v13 as u32), v6, 0u32);
						'l11: loop {
							'b15: {
								v49 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v44));
								v52 = ld_u32(base_on(&v43, 0u64.wrapping_add((a0 as u64))), ix_on(v43, v49), 1);
								v54 = ceq_r(v52, splat(0u32 as u32));
								v55 = and_r(v43, v54);
								v56 = bsl_r(v55, splat(4294967295u32 as u32), v45);
								v57 = orr_r(v46, v55);
								v58 = bic_r(v43, v57);
								v59 = any(&v58);
								if v59 {
									v68 = i4373aea033c39b88(cx, fp.wrapping_add(3072), v58[0], v58[1], a0, v52[0], v52[1], a1[0], a1[1], a2, a3[0], a3[1], a3[2], a3[3]);
									v69 = v68;
									v70 = and_r(v58, v69);
									v71 = bsl_r(v70, v52, v56);
									v72 = orr_r(v57, v70);
									(v75, v76) = (v72, v71);
									break 'b15;
								} else {
									(v75, v76) = (v57, v56);
									break 'b15;
								}
							}
							v77 = bic_r(v43, v75);
							v78 = any(&v77);
							if v78 {
								v80 = v47.wrapping_add(1u32);
								v82 = and_r(add_r(v44, splat(1u32 as u32)), splat(v29 as u32));
								if v78 {
									if ((v80 < v25)) {
										(v43, v44, v45, v46, v47) = (v77, v82, v76, v75, v80);
										continue 'l11;
									} else {
										(v61, v62) = (v75, v76);
										break 'b12;
									}
								} else {
									(v61, v62) = (v75, v76);
									break 'b12;
								}
							} else {
								(v61, v62) = (v75, v76);
								break 'b12;
							}
						}
					} else {
						(v61, v62) = (v6, splat(v13 as u32));
						break 'b12;
					}
				}
				v63 = bic_r(v1, v61);
				v64 = bsl_r(v63, splat(4294967295u32 as u32), v62);
				v41 = v64;
				break 'b6;
			}
		}
	}
	return v41;
}

/// `ic_runs`, called.
#[inline]
pub(super) unsafe extern "C" fn i729336f92c7873b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `rl_col`, called.
pub(super) unsafe extern "C" fn i72956fcfd1d38e18(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
		v19 = cne_r(v17, splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		if ((a2 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v27 = 1u32;
				break 'b3;
			} else {
				v27 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return bsl_r(v21, splat(v27 as u32), splat(a2 as u32));
}

/// `scan_item`, called.
pub(super) unsafe extern "C" fn i729df7d51188b3e2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v71: u32;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<4>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: u64;
	let mut v221: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	'b3: {
		v5 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v28 = clt_r(a4, a3);
		v29 = and_r(v5, v28);
		v30 = any(&v29);
		if v30 {
			v32 = fla((fp as u64).wrapping_add(1280), 32);
			v34 = lda_u64_o(add64(a0, splat64(24u64 as u64)), v29);
			v35 = fla((fp as u64).wrapping_add(2304), 24);
			v36 = (l64(v34)[first(&v29) & 7] as u64);
			v37 = (fp as u64).wrapping_add(2304);
			v38 = (fp as u64).wrapping_add(11264);
			i84fd98f5330245fa(cx, fp.wrapping_add(8704), v29[0], v29[1], v36, a4[0], a4[1], v37.wrapping_sub(v38));
			cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2304), iota(0), 24), &v29, 24);
			v42 = fla((fp as u64).wrapping_add(7680), 32);
			v43 = add64(splat64(a5 as u64), v42);
			v44 = add64(v43, splat64(0u64 as u64));
			cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v29, 24);
			stj_u8(v29, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u8(v29, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u32(v29, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			v55 = v29;
			break 'b3;
		} else {
			v55 = v13;
			break 'b3;
		}
	}
	v56 = bic_r(v5, v55);
	v57 = any(&v56);
	if v57 {
		'b8: {
			v59 = sub_r(a4, a3);
			v61 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v63 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v65 = ceq_r(v59, splat(0u32 as u32));
			v66 = and_r(v56, v65);
			v67 = any(&v66);
			if v67 {
				v70 = fla((fp as u64).wrapping_add(1280), 32);
				v71 = 328u32.wrapping_add(v61);
				v72 = fla((fp as u64).wrapping_add(9472), 24);
				zrob((fp as u64).wrapping_add(9472), &v66, 24);
				stj_u64(v66, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
				v75 = fla((fp as u64).wrapping_add(9480), 24);
				stj_u32(v66, splat(328u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
				v77 = fla((fp as u64).wrapping_add(9484), 24);
				stj_u32(v66, splat(v71 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
				v79 = fla((fp as u64).wrapping_add(9488), 24);
				stj_u8(v66, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
				v81 = fla((fp as u64).wrapping_add(10240), 24);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v66, 24);
				v83 = fla((fp as u64).wrapping_add(2816), 24);
				cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v66, 24);
				cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v66, 24);
				v86 = bsl_r(v66, splat(320u32 as u32), splat(4294967295u32 as u32));
				v87 = fla((fp as u64).wrapping_add(7680), 32);
				v88 = add64(splat64(a5 as u64), v87);
				v89 = add64(v88, splat64(0u64 as u64));
				cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v66, 24);
				stj_u8(v66, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u8(v66, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u32(v66, v86, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				v98 = orr_r(v55, v66);
				(v101, v102) = (v98, v86);
				break 'b8;
			} else {
				(v101, v102) = (v55, splat(4294967295u32 as u32));
				break 'b8;
			}
		}
		v103 = bic_r(v56, v101);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v107 = ceq_r(v59, splat(1u32 as u32));
				v108 = and_r(v103, v107);
				v109 = any(&v108);
				if v109 {
					v112 = fla((fp as u64).wrapping_add(1280), 32);
					v113 = 328u32.wrapping_add(v61);
					v114 = v113.wrapping_add(v63);
					v115 = fla((fp as u64).wrapping_add(9472), 24);
					zrob((fp as u64).wrapping_add(9472), &v108, 24);
					stj_u64(v108, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(9480), 24);
					stj_u32(v108, splat(v113 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
					v120 = fla((fp as u64).wrapping_add(9484), 24);
					stj_u32(v108, splat(v114 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
					v122 = fla((fp as u64).wrapping_add(9488), 24);
					stj_u8(v108, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(10240), 24);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v108, 24);
					v126 = fla((fp as u64).wrapping_add(2816), 24);
					cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v108, 24);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v108, 24);
					v129 = bsl_r(v108, splat(324u32 as u32), v102);
					v130 = fla((fp as u64).wrapping_add(7680), 32);
					v131 = add64(splat64(a5 as u64), v130);
					v132 = add64(v131, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v108, 24);
					stj_u8(v108, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v108, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v108, v129, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					v141 = orr_r(v101, v108);
					v144 = v141;
					break 'b13;
				} else {
					v144 = v101;
					break 'b13;
				}
			}
			v145 = bic_r(v103, v144);
			v146 = any(&v145);
			if v146 {
				'b18: {
					v148 = sub_r(v59, splat(2u32 as u32));
					v149 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v148.0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v153 = lo::<2, 4>(add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(v149, R([vdupq_n_u32(0); 2])))));
					v154 = and_r(v148, splat(1));
					v156 = add_r(v153, mul_r(splat(4u32 as u32), v154));
					v159 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v145, v156), 1);
					v160 = ceq_r(v154, splat(1u32 as u32));
					v161 = v160;
					v162 = bic_r(v145, v161);
					v164 = add_r(v153, bsl_r(v162, splat(0u32 as u32), splat(4u32 as u32)));
					v165 = ceq_r(v159, splat(4294967295u32 as u32));
					v166 = and_r(v165, splat(1));
					v171 = cne_r(bsl_r(v162, and_r(orr_r(v165, ceq_r(v159, splat(4294967294u32 as u32))), splat(1)), v166), R([vdupq_n_u32(0); 2]));
					v173 = ceq_r(v171, R([vdupq_n_u32(0); 2]));
					v174 = and_r(v145, v173);
					v175 = any(&v174);
					if v175 {
						v178 = fla((fp as u64).wrapping_add(1280), 32);
						v179 = fla((fp as u64).wrapping_add(9472), 24);
						zrob((fp as u64).wrapping_add(9472), &v174, 24);
						stj_u64(v174, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
						v182 = fla((fp as u64).wrapping_add(9480), 24);
						stj_u32(v174, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
						v184 = fla((fp as u64).wrapping_add(9484), 24);
						stj_u32(v174, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
						v186 = fla((fp as u64).wrapping_add(9488), 24);
						stj_u8(v174, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
						v188 = fla((fp as u64).wrapping_add(10240), 24);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v174, 24);
						v190 = fla((fp as u64).wrapping_add(3840), 24);
						cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(9472), &v174, 24);
						cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v174, 24);
						v193 = fla((fp as u64).wrapping_add(7680), 32);
						v194 = add64(splat64(a5 as u64), v193);
						v195 = add64(v194, splat64(0u64 as u64));
						cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v174, 24);
						stj_u8(v174, and_r(v171, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u8(v174, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u32(v174, v164, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						v204 = orr_r(v144, v174);
						v207 = v204;
						break 'b18;
					} else {
						v207 = v144;
						break 'b18;
					}
				}
				v208 = bic_r(v145, v207);
				v209 = any(&v208);
				if v209 {
					'b23: {
						v211 = fla((fp as u64).wrapping_add(3840), 56);
						v212 = fla((fp as u64).wrapping_add(5632), 56);
						v213 = (l64(a0)[first(&v208) & 7] as u64);
						v215 = eq64(a0, splat64(v213 as u64));
						v216 = bic_r(v208, v215);
						v217 = any(&v216);
						if v217 {
							v220 = (fp as u64).wrapping_add(5632);
							v221 = (fp as u64).wrapping_add(12288);
							i2d872f2fc9137513(cx, fp.wrapping_add(8704), v208[0], v208[1], a0[0], a0[1], a0[2], a0[3], v149[0], v149[1], v220.wrapping_sub(v221));
							break 'b23;
						} else {
							v225 = (fp as u64).wrapping_add(5632);
							v226 = (fp as u64).wrapping_add(12288);
							i90d8f831e5f8f294(cx, fp.wrapping_add(8704), v208[0], v208[1], v213, v149[0], v149[1], v225.wrapping_sub(v226));
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(5632), &v208, 56);
					v231 = and_r(v208, v161);
					v232 = bic_r(v208, v161);
					v233 = fla((fp as u64).wrapping_add(3890), 56);
					v234 = cne_r(ld_u8(((fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v235 = and_r(v234, splat(1));
					v236 = fla((fp as u64).wrapping_add(3888), 56);
					v237 = cne_r(ld_u8(((fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v240 = cne_r(bsl_r(v232, and_r(v237, splat(1)), v235), R([vdupq_n_u32(0); 2]));
					v241 = orr_r(v160, v165);
					v242 = fla((fp as u64).wrapping_add(1280), 32);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v232, v211, add64(v211, splat64(24u64 as u64)))), &v208, 24);
					v246 = fla((fp as u64).wrapping_add(7680), 32);
					v247 = add64(splat64(a5 as u64), v246);
					v248 = add64(v247, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v208, 24);
					stj_u8(v208, and_r(v240, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v208, and_r(v241, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v208, v164, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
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

/// `merge_open_items`'s chunk of every lane.
pub(super) unsafe fn i72e384e3eeb4672c(cx: Cx) {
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
	i35ae7fb8f70a5a97(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `own_print`, called.
pub(super) unsafe extern "C" fn i7309a9dbf3c7cb1e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v22: R<4>;
	let mut v34: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v47: u32;
	v2 = k;
	v15 = lda_u32_o(add64(a2, cat_w(add_r(a3, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	(v17, v18, v19) = (v2, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v27 = clt_r(splat(v18 as u32), v15);
				v28 = and_r(v17, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add64(add64(a2, cat_w(a3, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
					v38 = lda_u16(add64(v34, splat64(((2u32.wrapping_mul(v18) as u64)) as u64)), v28);
					v40 = iff42f3be10bc96c4(cx, fp.wrapping_add(10240), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v38[0], v38[1]);
					v44 = bsl_w(v28, mul64(eor_r(v19, v40), splat64(15485907386658061715u64 as u64)), v19);
					if v29 {
						v47 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v28, v47, v44);
						continue 'l1;
					} else {
						v22 = v44;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v22, (56u64 as u32) % 64)));
	}
}

/// `ch_pv_arity`, called.
pub(super) unsafe extern "C" fn i731765ff7f0f3e08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v18 = ceq_r(a3, splat(4294967294u32 as u32));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lda_u32(add64(a2, splat64(32u64 as u64)), v19);
			v27 = lda_u32_o(add64(a1, cat_w(add_r(v23, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
			v28 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v27.0[r]); r += 1; } R(_o) };
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v36 = i8ce72290802a6b48(cx, fp.wrapping_add(10240), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
				v38 = cne_r(v36, splat(4294967295u32 as u32));
				v39 = and_r(v33, v38);
				v40 = any(&v39);
				if v40 {
					v48 = lda_u32_o(add64(a1, cat_w(add_r(v36, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v39);
					v50 = bsl_r(v39, add_r(v48, splat(1u32 as u32)), v32);
					v51 = orr_r(v31, v39);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v31, v32);
					break 'b9;
				}
			}
			v56 = bic_r(v33, v54);
			v57 = any(&v56);
			if v57 {
				v59 = lda_u64(a2, v56);
				v61 = lda_u64(add64(a2, splat64(8u64 as u64)), v56);
				v62 = add64(a0, splat64(180u64 as u64));
				v63 = lda_u32(v62, v56);
				v64 = { let c0: R<2> = splat(2u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(17920), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], v63[0], v63[1], a3[0], a3[1], c0[0], c0[1]) };
				v65 = lda_u32(v62, v56);
				v66 = { let c0: R<2> = splat(3u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(17920), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], v65[0], v65[1], a3[0], a3[1], c0[0], c0[1]) };
				v67 = i17feb19dd151e172(cx, fp.wrapping_add(10240), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], v59[0], v59[1], v59[2], v59[3], v61[0], v61[1], v61[2], v61[3], v64[0], v64[1], v64[2], v64[3], v66[0], v66[1], v66[2], v66[3]);
				v68 = bsl_r(v56, v67, v55);
				v43 = v68;
				break 'b8;
			} else {
				v43 = v55;
				break 'b8;
			}
		} else {
			v43 = v32;
			break 'b8;
		}
	}
	return v43;
}

/// `st_windowed`, called.
pub(super) unsafe extern "C" fn i7326e6ac7d05f1df(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b5: {
		v0 = k;
		v11 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v12 = ceq_r(v11, splat(6u32 as u32));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add_r(a1, splat(12u32 as u32));
				v19 = add64(splat64(a0 as u64), cat_w(v17, R([vdupq_n_u32(0); 2])));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v17), 1);
				v23 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v20, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v24 = v23;
				v25 = bic_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v17), 1);
					v35 = bsl_r(v25, ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v31, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(4u32 as u32)), v23);
					v38 = v35;
					break 'b6;
				} else {
					v38 = v23;
					break 'b6;
				}
			}
			v39 = bsl_r(v14, v38, v12);
			v29 = v39;
			break 'b5;
		} else {
			v29 = v12;
			break 'b5;
		}
	}
	return v29;
}

