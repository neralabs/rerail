//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id55f54eff8905878(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(55808), v15, v84.wrapping_sub(v85));
	v88 = fla((fp as u64).wrapping_add(7936), 176);
	v89 = (l64(v88)[first(&v15) & 7] as u64);
	core::ptr::copy((v89 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	v91 = ia215259217eebe44(cx, fp.wrapping_add(55808), v15, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v95 = i6506bd37c82c5674(cx, fp.wrapping_add(55808), v15, v91);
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
				v139 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v134, v84, v138);
				v141 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v134, v84, v141);
				v144 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v134, v84, v144);
				v147 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v148 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v134, v84, v147);
				v150 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v151 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v134, v84, v150);
				v153 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v154 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v134, v84, v153);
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
					v176 = i9d2b6c655e5ba272(cx, fp.wrapping_add(55808), v169, v139, v148, v151, v125, v173);
					v177 = i122cf8c6e4b9b30c(cx, fp.wrapping_add(55808), v169, v139, v148, v151, v125, v173, v175);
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
							v201 = i15e3c223888abed2(cx, fp.wrapping_add(55808), v189, v139, v200, v173);
							v202 = and_r(v163, splat(268435455u32 as u32));
							v203 = add_r(v201, splat(8u32 as u32));
							v206 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v189, v203), 1);
							v207 = v99.wrapping_add(56u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v189, v84, v208);
							v210 = v99.wrapping_add(60u64);
							v211 = (((v210 as u64)) as *const u32).read_unaligned();
							v212 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v189, v84, v211);
							v214 = (((v99.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v215 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v189, v84, v214);
							v216 = (fp as u64).wrapping_add(23552);
							v217 = (fp as u64).wrapping_add(59392);
							i1c573199502ecbeb(cx, fp.wrapping_add(55808), v189, v99, v209, v212, 5u32, v175, 2u32, v215, v216.wrapping_sub(v217));
							v220 = fla((fp as u64).wrapping_add(23552), 56);
							v221 = (l64(v220)[first(&v189) & 7] as u64);
							core::ptr::copy((v221 as u64) as *const u8, (v216 as u64) as *mut u8, 56);
							v224 = (((v216.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(splat(v175.wrapping_mul(8u32) as u32), v177);
							v228 = (((v148.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v231 = add_r(add_r(splat(v228 as u32), mul_r(splat(128u32 as u32), v226)), splat(8u32 as u32));
							v234 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v231), 1);
							v235 = cne_r(v234, splat(0u32 as u32));
							v236 = id6147b2fc718d4f0(cx, fp.wrapping_add(55808), v189, v139, v201);
							v237 = v236;
							v238 = and_r(v189, v237);
							v239 = any(&v238);
							if v239 {
								v242 = fla((fp as u64).wrapping_add(27392), 24);
								v243 = i8b4343035ea04f63(cx, fp.wrapping_add(55808), v238, splat64(v84 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v151 as u64), splat64(v154 as u64), v125, v173, v175, v242);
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
										v265 = ibe43dc350869fd73(cx, fp.wrapping_add(55808), v248, splat64(v154 as u64), v243, v257, v259, v260, v261, v262, v263, v264);
										v266 = i739db7f31ec694ef(cx, fp.wrapping_add(55808), v248, v154, v243);
										v267 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
										v270 = add_r(v266, mul_r(splat(8u32 as u32), add_r(v267, splat(9u32 as u32))));
										v273 = ldg_u64_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v248, v270), 1);
										v274 = lo::<2, 4>(v273);
										v275 = i739db7f31ec694ef(cx, fp.wrapping_add(55808), v248, v154, v243);
										v276 = i739db7f31ec694ef(cx, fp.wrapping_add(55808), v248, v154, v243);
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
											v305 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v301.0[r], v295.0[r]); r += 1; } R(_o) };
											v306 = ie57194e366189d18(cx, fp.wrapping_add(55808), v295, v84, v305);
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
																			i32289030552f3ed7(cx, fp.wrapping_add(55808), v347, v306, v312, splat(v339 as u32), v355);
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
																	i32289030552f3ed7(cx, fp.wrapping_add(55808), v329, v306, v312, v342, v368);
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
																i227c97949e61718d(cx, fp.wrapping_add(57344), v329, v306, v312, splat(v373 as u32));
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
												v403 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v398, v84, v402);
												v404 = fla((fp as u64).wrapping_add(30720), 384);
												v405 = fla((fp as u64).wrapping_add(27404), 24);
												v406 = ld_u32(((fp as u64).wrapping_add(27404)) as *const u8, iota(0), 24);
												v410 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v406), splat(2u32 as u32))));
												v413 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v398, v410), 1);
												v414 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
												v415 = fla((fp as u64).wrapping_add(43008), 384);
												v416 = (fp as u64).wrapping_add(43008);
												v417 = (fp as u64).wrapping_add(87552);
												i508c037e87f06118(cx, fp.wrapping_add(55808), v398, splat64(v84 as u64), v413, v154, v275, v414, v416.wrapping_sub(v417));
												cpyb((fp as u64).wrapping_add(30720), (fp as u64).wrapping_add(43008), &v398, 384);
												v421 = mul_r(splat(8u32 as u32), v284);
												v424 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(0u32 as u32))));
												v426 = add64(splat64(v403 as u64), cat_w(v424, R([vdupq_n_u32(0); 2])));
												v427 = ld_u32(((fp as u64).wrapping_add(27404)) as *const u8, iota(0), 24);
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v424, 1, v398, v427);
												v431 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(1u32 as u32))));
												v433 = add64(splat64(v403 as u64), cat_w(v431, R([vdupq_n_u32(0); 2])));
												v434 = i94256fa14f289fee(cx, fp.wrapping_add(55808), v398, v404);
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
								v476 = i50c276257e92f9f4(cx, fp.wrapping_add(55808), v253, v139, v201);
								v477 = v476;
								v478 = and_r(v253, v477);
								v479 = any(&v478);
								if v479 {
									v482 = iff942fc9f5565ae2(cx, fp.wrapping_add(55808), v478, v84, v139, v142, v145, v148, v216, v151, v154, v125, v173, v175);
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
											v538 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v534.0[r], v492.0[r]); r += 1; } R(_o) };
											v539 = ie57194e366189d18(cx, fp.wrapping_add(55808), v492, v84, v538);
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
																			i32289030552f3ed7(cx, fp.wrapping_add(55808), v577, v539, v543, splat(v569 as u32), v585);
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
																	i32289030552f3ed7(cx, fp.wrapping_add(55808), v561, v539, v543, v483, v572);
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
																i227c97949e61718d(cx, fp.wrapping_add(57344), v561, v539, v543, splat(v596 as u32));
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
									v617 = ia4d7349e7f4a70c3(cx, fp.wrapping_add(55808), v498, v139, v148, v151, v125, v173);
									v619 = cne_r(v617, splat(4294967295u32 as u32));
									v620 = and_r(v498, v619);
									v621 = any(&v620);
									if v621 {
										v624 = idcf50d6611647d2a(cx, fp.wrapping_add(55808), v620, v84, v139, v142, v145, v148, v216, v151, v154, v125, v173, v175);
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
													v666 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v662.0[r], v658.0[r]); r += 1; } R(_o) };
													v667 = ie57194e366189d18(cx, fp.wrapping_add(55808), v658, v84, v666);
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
																	i32ac44ef0875a4aa(cx, fp.wrapping_add(75264), v697, v702, v139, v142, v145, v148, v704, v151, v707.wrapping_sub(v708));
																	v715 = ibdffb73eaf90f573(cx, fp.wrapping_add(75264), v697, v706, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v687))) as u32)));
																	i32289030552f3ed7(cx, fp.wrapping_add(55808), v697, v701, v497, splat(v687 as u32), v715);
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
																v725 = iecb7438960906a12(cx, fp.wrapping_add(55808), v692, v84, v139, v148, v216, v151, v125);
																i32289030552f3ed7(cx, fp.wrapping_add(55808), v692, v724, v497, v206, v725);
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
														i227c97949e61718d(cx, fp.wrapping_add(57344), v690, v729, v497, v733);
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
													v744 = ia4d7349e7f4a70c3(cx, fp.wrapping_add(57856), v683, v139, v148, v151, v125, v173);
													v748 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v744), splat(4u32 as u32))));
													v751 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v683, v748), 1);
													v753 = add_r(splat(5u32 as u32), and_r(v751, splat(7)));
													v757 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v753.0[r], v683.0[r]); r += 1; } R(_o) };
													v758 = ie57194e366189d18(cx, fp.wrapping_add(55808), v683, v84, v757);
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
																		i32ac44ef0875a4aa(cx, fp.wrapping_add(75264), v795, v800, v139, v142, v145, v148, v802, v151, v805.wrapping_sub(v806));
																		v813 = ibdffb73eaf90f573(cx, fp.wrapping_add(75264), v795, v804, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v775))) as u32)));
																		i32289030552f3ed7(cx, fp.wrapping_add(55808), v795, v799, v676, splat(v775 as u32), v813);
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
															i32289030552f3ed7(cx, fp.wrapping_add(55808), v778, v779, v676, v206, v644);
															v782 = lda_u64_o(add64(v779, splat64(600u64 as u64)), v778);
															sta_u32_o(add64(v779, add64(v782, mul64(splat64(4u64 as u64), cat_w(v676, R([vdupq_n_u32(0); 2]))))), v778, splat((-1i64 as i32) as u32));
															i227c97949e61718d(cx, fp.wrapping_add(57344), v778, v779, v676, splat((-1i64 as i32) as u32));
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
																		i32ac44ef0875a4aa(cx, fp.wrapping_add(75264), v845, v850, v139, v142, v145, v148, v852, v151, v855.wrapping_sub(v856));
																		v863 = ibdffb73eaf90f573(cx, fp.wrapping_add(75264), v845, v854, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v827))) as u32)));
																		i32289030552f3ed7(cx, fp.wrapping_add(55808), v845, v849, v768, splat(v827 as u32), v863);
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
															i32289030552f3ed7(cx, fp.wrapping_add(55808), v830, v831, v768, v206, v653);
															v834 = lda_u64_o(add64(v831, splat64(600u64 as u64)), v830);
															sta_u32_o(add64(v831, add64(v834, mul64(splat64(4u64 as u64), cat_w(v768, R([vdupq_n_u32(0); 2]))))), v830, splat((1i64 as i32) as u32));
															i227c97949e61718d(cx, fp.wrapping_add(57344), v830, v831, v768, splat((1i64 as i32) as u32));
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
											v890 = i557dba00870bbfe1(cx, fp.wrapping_add(55808), v876, v139, v148, v151, v125, v173, v175);
											v891 = i519b942efdafa7d0(cx, fp.wrapping_add(55808), v876, v84, v139, v142, v145, v148, v216, v151, v154, v125, v201, v890, v173, v175);
											v893 = and_r(v235, splat(if ((v224 != 0u32)) { u32::MAX } else { 0 }));
											v894 = v893;
											v895 = and_r(v876, v894);
											v896 = any(&v895);
											if v896 {
												v899 = fla((fp as u64).wrapping_add(28160), 128);
												v900 = i65694cb19057f840(cx, fp.wrapping_add(55808), v895, splat64(v84 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v151 as u64), v125, v201, v899);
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
													v910 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v906, v84, v909);
													v911 = (fp as u64).wrapping_add(55808);
													core::ptr::copy((v84 as u64) as *const u8, (v911 as u64) as *mut u8, 176);
													v913 = mul_r(splat(8u32 as u32), v176);
													v916 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v913, splat(2u32 as u32))));
													v918 = add64(splat64(v148 as u64), cat_w(v916, R([vdupq_n_u32(0); 2])));
													v919 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v906, v916), 1);
													v920 = i90740f5d083dedc3(cx, fp.wrapping_add(63488), v906, v911, v154, v891, v206, v919);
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
														v968 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(55808), v951, v84, v960, v920, sub_r(v966, splat(1u32 as u32)));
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
														v996 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v951, v84, v995);
														v997 = fla((fp as u64).wrapping_add(28160), 128);
														v999 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														i2c81305fed8c8cf7(cx, fp.wrapping_add(55808), v951, splat64(v84 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v996 as u64), v177, v997, v206, splat(if false { u32::MAX } else { 0 }), orr_r(v999, add_r(v497, splat(1u32 as u32))));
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
											v1011 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v1007.0[r], v957.0[r]); r += 1; } R(_o) };
											v1012 = ie57194e366189d18(cx, fp.wrapping_add(55808), v957, v84, v1011);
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
															i32ac44ef0875a4aa(cx, fp.wrapping_add(75264), v1025, v1029, v139, v142, v145, v148, v1031, v151, v1034.wrapping_sub(v1035));
															v1042 = ibdffb73eaf90f573(cx, fp.wrapping_add(75264), v1025, v1033, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v1016))) as u32)));
															i32289030552f3ed7(cx, fp.wrapping_add(55808), v1025, v1012, v497, splat(v1016 as u32), v1042);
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
														i32289030552f3ed7(cx, fp.wrapping_add(55808), v1020, v1012, v497, v206, cat_w(sub_r(splat(4294967295u32 as u32), v1057), R([vdupq_n_u32(0); 2])));
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b166: {
													v1064 = lda_u64_o(add64(v1012, splat64(600u64 as u64)), v957);
													sta_u32_o(add64(v1012, add64(v1064, mul64(splat64(4u64 as u64), cat_w(v497, R([vdupq_n_u32(0); 2]))))), v957, v903);
													i227c97949e61718d(cx, fp.wrapping_add(57344), v957, v1012, v497, v903);
													v1072 = and_r(v957, v894);
													v1073 = any(&v1072);
													if v1073 {
														v1075 = (((v210 as u64)) as *const u32).read_unaligned();
														v1076 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v1072, v84, v1075);
														v1077 = fla((fp as u64).wrapping_add(28160), 128);
														v1078 = (fp as u64).wrapping_add(55808);
														core::ptr::copy((v84 as u64) as *const u8, (v1078 as u64) as *mut u8, 176);
														v1083 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v176), splat(2u32 as u32))));
														v1086 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v1072, v1083), 1);
														v1087 = i90740f5d083dedc3(cx, fp.wrapping_add(63488), v1072, v1078, v154, v891, v206, v1086);
														v1088 = cne_r(v1087, splat(4294967295u32 as u32));
														v1089 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														i2c81305fed8c8cf7(cx, fp.wrapping_add(55808), v1072, splat64(v84 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v1076 as u64), v177, v1077, v206, v1088, orr_r(v1089, add_r(v497, splat(1u32 as u32))));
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
													v1102 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v1098, v84, v1101);
													v1103 = (((v207 as u64)) as *const u32).read_unaligned();
													v1104 = if4d177b29973b08b(cx, fp.wrapping_add(55808), v1098, v84, v1103);
													v1106 = (((v1104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
													ibe5487118642d5e8(cx, fp.wrapping_add(55808), v1098, splat64(v1102 as u64), splat(v1106 as u32), v177, v1012, v497);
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

/// `member_serves`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id5a7cab245d49f80(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: i32;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v3 = k;
		v11 = 0i32;
		v13 = ceq_r(a2, splat(0u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v15), R([vdupq_n_u32(0); 2]));
				v20 = v19;
				v21 = and_r(v15, v20);
				v22 = bic_r(v15, v20);
				v23 = any(&v21);
				if v23 {
					v28 = lda_u64(a0, v21);
					v35 = lda_u64_o(add64(v28, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v21);
					v37 = and_r(ne64(v35, splat64(0u64 as u64)), splat(1));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat(v11 as u32);
					break 'b6;
				}
			}
			'b9: {
				v41 = any(&v22);
				if v41 {
					v43 = i93eae3c0eb9d9b26(cx, fp.wrapping_add(3584), v22, a0, a1, a2);
					v45 = bsl_r(v22, and_r(v43, splat(1)), v40);
					v48 = v45;
					break 'b9;
				} else {
					v48 = v40;
					break 'b9;
				}
			}
			v50 = bsl_r(v15, cne_r(v48, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
			v26 = v50;
			break 'b5;
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v26;
}

/// `ch_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id5de4cdd8c4f9c18(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v53: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v1, splat(12u32 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v36 = clt_r(v27, a2);
						v37 = and_r(v26, v36);
						v38 = any(&v37);
						if v38 {
							v46 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v27, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
							(v49, v50, v51, v52) = (v37, 0u32, v28, v29);
							'l10: loop {
								'b15: {
									v53 = any(&v49);
									if v53 {
										v64 = clt_r(splat(v50 as u32), v46);
										v65 = and_r(v49, v64);
										v66 = any(&v65);
										if v66 {
											'b20: {
												v69 = add_r(v27, splat(8u32 as u32));
												v71 = add_r(v69, splat(4u32.wrapping_mul(v50) as u32));
												v73 = cge_r(v71, a2);
												v74 = and_r(v65, v73);
												v75 = bsl_r(v74, splat(4294967295u32 as u32), v51);
												v76 = orr_r(v52, v74);
												v77 = bic_r(v65, v76);
												v78 = any(&v77);
												if v78 {
													'b21: {
														v85 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v71)), R([vdupq_n_u32(0); 2]))), v77);
														v86 = ceq_r(v85, splat(1u32 as u32));
														v87 = v86;
														v88 = and_r(v77, v87);
														v89 = any(&v88);
														if v89 {
															v99 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v71, splat(2u32 as u32))));
															v102 = lda_u32(add64(a0, cat_w(v99, R([vdupq_n_u32(0); 2]))), v88);
															v103 = cat_w(v102, R([vdupq_n_u32(0); 2]));
															v107 = lda_u32(add64(a0, cat_w(add_r(v99, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v88);
															v113 = bsl_r(v88, eq64(orr_r(v103, shl64(cat_w(v107, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v86);
															v116 = v113;
															break 'b21;
														} else {
															v116 = v86;
															break 'b21;
														}
													}
													v117 = v116;
													v118 = and_r(v77, v117);
													v119 = bsl_r(v118, v71, v75);
													v120 = orr_r(v76, v118);
													(v92, v93) = (v120, v119);
													break 'b20;
												} else {
													(v92, v93) = (v76, v75);
													break 'b20;
												}
											}
											v94 = bic_r(v65, v92);
											v95 = any(&v94);
											if v95 {
												v122 = v50.wrapping_add(1u32);
												(v49, v50, v51, v52) = (v94, v122, v93, v92);
												continue 'l10;
											} else {
												(v55, v56) = (v92, v93);
												break 'b15;
											}
										} else {
											(v55, v56) = (v52, v51);
											break 'b15;
										}
									} else {
										(v55, v56) = (v52, v51);
										break 'b15;
									}
								}
								v57 = bic_r(v37, v55);
								v61 = bsl_r(v57, add_r(v27, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46))), v27);
								(v26, v27, v28, v29) = (v57, v61, v56, v55);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v32 = bic_r(v1, v29);
				v33 = bsl_r(v32, splat(4294967295u32 as u32), v28);
				v24 = v33;
				break 'b4;
			}
		} else {
			v22 = i7fa764f0e8e83539(cx, fp.wrapping_add(0), v1, v15, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `i128_min`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id5ea3d67fd49b567(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	v0 = k;
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a0, splat64(8u64 as u64));
	v9 = lda_u64(v8, v0);
	v10 = lt64s(v7, v9);
	v11 = v10;
	v12 = bic_r(v0, v11);
	v13 = lda_u64(v6, v12);
	v14 = lda_u64(v8, v12);
	v15 = eq64(v13, v14);
	v16 = v15;
	v17 = and_r(v12, v16);
	v18 = lda_u64(a1, v17);
	v19 = lda_u64(a0, v17);
	v23 = orr_r(v10, and_r(v15, lt64(v18, v19)));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v23);
	v26 = lda_u64(a1, v24);
	v27 = lda_u64(a0, v25);
	v28 = bsl_w(v25, v27, v26);
	v29 = lda_u64(v6, v24);
	v30 = lda_u64(v8, v25);
	v31 = bsl_w(v25, v30, v29);
	v32 = fla((fp as u64).wrapping_add(4096), 16);
	stj_u64(v0, v28, |j| (((fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v31, |j| (((fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(1024), 4);
	v39 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(4096), &v0, 16);
	return ;
}

/// `st_windowed`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6147b2fc718d4f0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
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

/// `wv_xsame`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id64aa88870e4657d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>, a12: u32, a13: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v55: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v62: R<2>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: R<4>;
	let mut v77: u64;
	let mut v81: u32;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v63: R<2>;
	let mut v94: u32;
	'b4: {
		v3 = k;
		v23 = fla((fp as u64).wrapping_add(10496), 24);
		v24 = if6e45e584afa5ca3(cx, fp.wrapping_add(12800), v3, splat64(a1 as u64), splat64(a4 as u64), splat64(a6 as u64), a11, a12, a13, v23);
		v25 = ceq_r(v24, R([vdupq_n_u32(0); 2]));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v28 = fla((fp as u64).wrapping_add(10512), 24);
		v29 = ld_u32(((fp as u64).wrapping_add(10512)) as *const u8, iota(0), 24);
		v31 = orr_r(v25, cne_r(v29, a10));
		v32 = v31;
		v33 = bic_r(v3, v32);
		v34 = fla((fp as u64).wrapping_add(10500), 24);
		v35 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 24);
		v38 = orr_r(v31, cne_r(v35, a9));
		v39 = and_r(v3, v38);
		v40 = bic_r(v3, v39);
		v41 = any(&v40);
		if v41 {
			v44 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v44 as u32), a11), splat(0u32 as u32))));
			v51 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v40, v48), 1);
			v52 = i15e3c223888abed2(cx, fp.wrapping_add(12800), v40, a1, v51, a12);
			(v57, v58, v59) = (v40, 0u32, splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v60 = any(&v57);
					if v60 {
						v67 = and_r(clt_r(splat(v58 as u32), a9), v59);
						v68 = and_r(v57, v67);
						v69 = any(&v68);
						if v69 {
							v72 = (fp as u64).wrapping_add(22272);
							v73 = (fp as u64).wrapping_add(59904);
							v74 = v72.wrapping_sub(v73);
							i32ac44ef0875a4aa(cx, fp.wrapping_add(32256), v68, a0, a1, a2, a3, a4, a5, a6, v74);
							v76 = fla((fp as u64).wrapping_add(22272), 296);
							v77 = (l64(v76)[first(&v68) & 7] as u64);
							core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 296);
							v81 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)));
							v83 = i50659ddda3f6bcc1(cx, fp.wrapping_add(32256), v68, v72, a7, add_r(a8, splat(v81 as u32)));
							i32ac44ef0875a4aa(cx, fp.wrapping_add(32256), v68, a0, a1, a2, a3, a4, a5, a6, v74);
							core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 296);
							v87 = i50659ddda3f6bcc1(cx, fp.wrapping_add(32256), v68, v72, a11, add_r(v52, splat(v81 as u32)));
							v89 = bsl_r(v68, eq64(v83, v87), v59);
							v90 = bic_r(v68, v39);
							v91 = any(&v90);
							if v91 {
								v94 = v58.wrapping_add(1u32);
								(v57, v58, v59) = (v90, v94, v89);
								continue 'l3;
							} else {
								v62 = v89;
								break 'b9;
							}
						} else {
							v62 = v59;
							break 'b9;
						}
					} else {
						v62 = v59;
						break 'b9;
					}
				}
				v63 = bsl_r(v40, v62, splat(if false { u32::MAX } else { 0 }));
				v55 = v63;
				break 'b4;
			}
		} else {
			v55 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v55;
}

/// `phase_segments`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id65f7a39b1ceebfa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v136: R<2>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32_o(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32_o(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32_o(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v29);
			v45 = i8171e6ba7db75d71(cx, fp.wrapping_add(10752), v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32_o(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(212u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v94);
									v115 = i8171e6ba7db75d71(cx, fp.wrapping_add(10752), v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v100);
						v129 = i05fedb789d884f3a(cx, fp.wrapping_add(10752), v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v136 = add_r(v72, splat(1u32 as u32));
							(v71, v72, v73) = (v132, v136, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r])); r += 1; } R(_o) };
				v78 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r])); r += 1; } R(_o) };
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v139 = lda_u64(a1, v81);
					{ let mut b = bits(&v81); if b != 0 { let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v144 = lda_u64(a1, v66);
			v146 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v150 = add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2])));
			v151 = v77;
			v152 = bic_r(v66, v151);
			v153 = v78;
			v154 = bic_r(v152, v153);
			sta_u32_o(v150, v66, bsl_r(v152, bsl_r(v154, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `src_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id66a444ae749d209(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool, a4: u64) {
	let mut v5: R<2>;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v64: u32;
	let mut v87: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v116: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v114: bool;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v29 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v32 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v33 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v32);
	v34 = v33.wrapping_add(432u64);
	if a3 {
		'b7: {
			v37 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v38 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v37);
			v39 = v38.wrapping_add(344u64);
			v40 = (((a2 as u64)) as *const u32).read_unaligned();
			v42 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v64 = v42;
				break 'b7;
			} else {
				v64 = v44;
				break 'b7;
			}
		}
		v65 = fla((fp as u64).wrapping_add(19968), 216);
		v66 = add64(splat64(a4 as u64), v65);
		v67 = add64(v66, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 216), [(v29.wrapping_add(0u64) as u64); 8], &v5, 176);
		stj_u64(v5, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v34 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v40 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v64 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	} else {
		'b8: {
			v47 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (((v47 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(13316);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (fp as u64).wrapping_add(13320);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (((v47 as u64)) as *const u32).read_unaligned();
			v55 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v54);
			v56 = (((v47 as u64)) as *const u32).read_unaligned();
			v57 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v56);
			v59 = (((v57.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v59 == 810440018u32)) {
				v87 = 344u32;
				break 'b8;
			} else {
				v87 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v89 = v55.wrapping_add(((v87 as u64)));
			v90 = (((v47 as u64)) as *const u32).read_unaligned();
			v91 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v91)) {
				(v94, v95, v96) = (v90, 0u32, 0u32);
				'l11: loop {
					v97 = (fp as u64).wrapping_add(14592);
					v98 = (fp as u64).wrapping_add(35840);
					ib3902fc347b9622f(cx, fp.wrapping_add(27136), v5, a0, v94, v97.wrapping_sub(v98));
					v101 = fla((fp as u64).wrapping_add(14592), 80);
					v102 = (l64(v101)[first(&v5) & 7] as u64);
					core::ptr::copy((v102 as u64) as *const u8, (v97 as u64) as *mut u8, 80);
					v105 = (((v97.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v107 = (((v97.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v109 = (((v97.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v110 = v107.wrapping_sub(v105);
					v111 = i5b2b9be2d0159a11(cx, fp.wrapping_add(27136), v5, v97);
					v113 = v95.wrapping_add(v110.wrapping_add(v111));
					v114 = any(&v5);
					if v114 {
						v139 = v96.wrapping_add(1u32);
						if v114 {
							v142 = (((v50 as u64)) as *const u32).read_unaligned();
							if ((v139 < v142)) {
								(v94, v95, v96) = (v109, v113, v139);
								continue 'l11;
							} else {
								v116 = v113;
								break 'b12;
							}
						} else {
							v116 = v113;
							break 'b12;
						}
					} else {
						v116 = v113;
						break 'b12;
					}
				}
			} else {
				v116 = 0u32;
				break 'b12;
			}
		}
		v117 = fla((fp as u64).wrapping_add(19968), 216);
		v118 = add64(splat64(a4 as u64), v117);
		v119 = add64(v118, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 216), [(v29.wrapping_add(0u64) as u64); 8], &v5, 176);
		stj_u64(v5, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v34 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v89 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v49 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v51 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v53 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v116 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	}
}

/// `clif_f17_size`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6a94fab8df4e066(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	'b3: {
		v1 = k;
		v9 = i55c613add33b10e5(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
		v10 = (v9 as u32);
		if ((v10 == 4294967295u32)) {
			v22 = splat(1u32 as u32);
			break 'b3;
		} else {
			v16 = i9e5cd1ecd069b4b4(cx, fp.wrapping_add(2048), v1, a0, a1, a2, ((v9.wrapping_shr(32u64 as u32) as u32)), v10, 0u32, 1u32, a3);
			v18 = clt_r(v16, splat(1u32 as u32));
			v19 = bic_r(v1, v18);
			v20 = bsl_r(v19, v16, splat(1u32 as u32));
			v22 = v20;
			break 'b3;
		}
	}
	return v22;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id704273f0260c656(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ib689e3736b39a599(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

