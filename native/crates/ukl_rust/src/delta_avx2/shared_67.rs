//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5c496799697ea32(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v15: R<1>;
	let mut v58: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<2>;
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
	let mut v125: R<1>;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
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
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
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
	let mut v220: R<2>;
	let mut v221: u64;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v228: u32;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v313: bool;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v502: u32;
	let mut v504: u32;
	let mut v506: u32;
	let mut v507: u32;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v538: R<1>;
	let mut v539: R<2>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v323: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v402: u32;
	let mut v403: u64;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<2>;
	let mut v416: u64;
	let mut v417: u64;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v426: R<2>;
	let mut v427: R<1>;
	let mut v431: R<1>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v438: R<1>;
	let mut v444: R<1>;
	let mut v450: R<1>;
	let mut v456: R<1>;
	let mut v462: R<1>;
	let mut v468: R<1>;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v547: R<1>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v474: R<1>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v548: R<1>;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v633: R<1>;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v334: R<1>;
	let mut v554: R<2>;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<2>;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v340: bool;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v556: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v662: R<1>;
	let mut v666: R<1>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v686: R<1>;
	let mut v687: u32;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v386: u32;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v566: R<1>;
	let mut v688: bool;
	let mut v673: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v880: u32;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v351: u32;
	let mut v352: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v342: R<1>;
	let mut v570: bool;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v744: R<1>;
	let mut v748: R<1>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v757: R<1>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v899: R<2>;
	let mut v900: R<1>;
	let mut v361: u32;
	let mut v364: R<2>;
	let mut v368: R<2>;
	let mut v366: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v609: u32;
	let mut v701: R<2>;
	let mut v702: u64;
	let mut v704: u64;
	let mut v706: R<2>;
	let mut v707: u64;
	let mut v708: u64;
	let mut v715: R<2>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v774: R<1>;
	let mut v775: u32;
	let mut v768: R<1>;
	let mut v903: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v581: u32;
	let mut v582: R<1>;
	let mut v585: R<2>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v572: R<2>;
	let mut v721: u32;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v776: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v909: u32;
	let mut v910: u64;
	let mut v911: u64;
	let mut v913: R<1>;
	let mut v916: R<1>;
	let mut v918: R<2>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v930: R<1>;
	let mut v936: R<1>;
	let mut v942: R<1>;
	let mut v948: R<1>;
	let mut v950: R<2>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: bool;
	let mut v956: R<1>;
	let mut v373: i32;
	let mut v591: u32;
	let mut v596: i32;
	let mut v729: R<2>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v735: R<2>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v826: R<1>;
	let mut v827: u32;
	let mut v960: R<1>;
	let mut v963: R<1>;
	let mut v966: R<1>;
	let mut v968: R<2>;
	let mut v969: R<1>;
	let mut v972: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v375: R<2>;
	let mut v384: R<1>;
	let mut v598: R<2>;
	let mut v607: R<1>;
	let mut v799: R<2>;
	let mut v800: u64;
	let mut v802: u64;
	let mut v804: R<2>;
	let mut v805: u64;
	let mut v806: u64;
	let mut v813: R<2>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v782: R<2>;
	let mut v791: R<1>;
	let mut v828: bool;
	let mut v824: R<1>;
	let mut v977: R<1>;
	let mut v979: R<2>;
	let mut v984: R<1>;
	let mut v990: R<1>;
	let mut v1007: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<2>;
	let mut v1015: R<1>;
	let mut v1016: u32;
	let mut v819: u32;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v995: u32;
	let mut v996: u64;
	let mut v997: R<2>;
	let mut v999: R<1>;
	let mut v1017: bool;
	let mut v849: R<2>;
	let mut v850: u64;
	let mut v852: u64;
	let mut v854: R<2>;
	let mut v855: u64;
	let mut v856: u64;
	let mut v863: R<2>;
	let mut v865: R<1>;
	let mut v866: bool;
	let mut v830: R<1>;
	let mut v831: R<2>;
	let mut v834: R<2>;
	let mut v1005: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v869: u32;
	let mut v1029: u64;
	let mut v1031: u64;
	let mut v1033: R<2>;
	let mut v1034: u64;
	let mut v1035: u64;
	let mut v1042: R<2>;
	let mut v1044: R<1>;
	let mut v1045: bool;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v1048: u32;
	let mut v1054: R<1>;
	let mut v1057: R<1>;
	let mut v1064: R<2>;
	let mut v1072: R<1>;
	let mut v1073: bool;
	let mut v1075: u32;
	let mut v1076: u64;
	let mut v1077: R<2>;
	let mut v1078: u64;
	let mut v1083: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(55808), v15, v84.wrapping_sub(v85));
	v88 = fla((fp as u64).wrapping_add(7936), 176);
	v89 = (l64(v88)[first(&v15) & 7] as u64);
	core::ptr::copy((v89 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	v91 = i1589d6829c219f01(cx, fp.wrapping_add(55808), v15, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v95 = i31c96e1c255d59d3(cx, fp.wrapping_add(55808), v15, v91);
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
				v139 = i3da52405010071fc(cx, fp.wrapping_add(55808), v134, v84, v138);
				v141 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = i3da52405010071fc(cx, fp.wrapping_add(55808), v134, v84, v141);
				v144 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = i3da52405010071fc(cx, fp.wrapping_add(55808), v134, v84, v144);
				v147 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v148 = i3da52405010071fc(cx, fp.wrapping_add(55808), v134, v84, v147);
				v150 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v151 = i3da52405010071fc(cx, fp.wrapping_add(55808), v134, v84, v150);
				v153 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v154 = i3da52405010071fc(cx, fp.wrapping_add(55808), v134, v84, v153);
				v155 = v151.wrapping_add(324u64);
				v156 = (((v155 as u64)) as *const u32).read_unaligned();
				v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v125), splat(3u32 as u32))));
				v163 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v134, v160), 1);
				v166 = cne_r(R([{ let r = 0usize; vshlq_u32(v163.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v167 = and_r(v134, v166);
				v168 = orr_r(v133, v167);
				v169 = bic_r(v134, v168);
				v170 = any(&v169);
				if v170 {
					v173 = (((v102 as u64)) as *const u32).read_unaligned();
					v175 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = i1e0a36bc7699a9aa(cx, fp.wrapping_add(55808), v169, v139, v148, v151, v125, v173);
					v177 = i56c308da97715012(cx, fp.wrapping_add(55808), v169, v139, v148, v151, v125, v173, v175);
					v178 = cne_r(v177, splat(4294967295u32 as u32));
					v180 = and_r(v178, cne_r(v177, splat(4294967294u32 as u32)));
					v182 = and_r(v180, cne_r(v177, splat(4294967293u32 as u32)));
					v186 = ceq_r(and_r(v182, cne_r(v177, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v187 = and_r(v169, v186);
					v188 = orr_r(v168, v187);
					v189 = bic_r(v169, v188);
					v190 = any(&v189);
					if v190 {
						'b18: {
							v193 = (((v155 as u64)) as *const u32).read_unaligned();
							v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v193 as u32), v125), splat(0u32 as u32))));
							v200 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v189, v197), 1);
							v201 = i628f59762b6af472(cx, fp.wrapping_add(55808), v189, v139, v200, v173);
							v202 = and_r(v163, splat(268435455u32 as u32));
							v203 = add_r(v201, splat(8u32 as u32));
							v206 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v189, v203), 1);
							v207 = v99.wrapping_add(56u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = i3da52405010071fc(cx, fp.wrapping_add(55808), v189, v84, v208);
							v210 = v99.wrapping_add(60u64);
							v211 = (((v210 as u64)) as *const u32).read_unaligned();
							v212 = i3da52405010071fc(cx, fp.wrapping_add(55808), v189, v84, v211);
							v214 = (((v99.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v215 = i3da52405010071fc(cx, fp.wrapping_add(55808), v189, v84, v214);
							v216 = (fp as u64).wrapping_add(23552);
							v217 = (fp as u64).wrapping_add(59392);
							i457f0031d8d30ec0(cx, fp.wrapping_add(55808), v189, v99, v209, v212, 5u32, v175, 2u32, v215, v216.wrapping_sub(v217));
							v220 = fla((fp as u64).wrapping_add(23552), 56);
							v221 = (l64(v220)[first(&v189) & 7] as u64);
							core::ptr::copy((v221 as u64) as *const u8, (v216 as u64) as *mut u8, 56);
							v224 = (((v216.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(splat(v175.wrapping_mul(8u32) as u32), v177);
							v228 = (((v148.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v231 = add_r(add_r(splat(v228 as u32), mul_r(splat(128u32 as u32), v226)), splat(8u32 as u32));
							v234 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v231), 1);
							v235 = cne_r(v234, splat(0u32 as u32));
							v236 = ie96f70585dc76d8a(cx, fp.wrapping_add(55808), v189, v139, v201);
							v237 = v236;
							v238 = and_r(v189, v237);
							v239 = any(&v238);
							if v239 {
								v242 = fla((fp as u64).wrapping_add(27392), 24);
								v243 = i40eb73da19420cfd(cx, fp.wrapping_add(55808), v238, splat64(v84 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v151 as u64), splat64(v154 as u64), v125, v173, v175, v242);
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
										v265 = i95b57c255cf3fa96(cx, fp.wrapping_add(55808), v248, splat64(v154 as u64), v243, v257, v259, v260, v261, v262, v263, v264);
										v266 = i26e04a302bdbed28(cx, fp.wrapping_add(55808), v248, v154, v243);
										v267 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
										v270 = add_r(v266, mul_r(splat(8u32 as u32), add_r(v267, splat(9u32 as u32))));
										v273 = ldg_u64_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v248, v270), 1);
										v274 = lo::<1, 2>(v273);
										v275 = i26e04a302bdbed28(cx, fp.wrapping_add(55808), v248, v154, v243);
										v276 = i26e04a302bdbed28(cx, fp.wrapping_add(55808), v248, v154, v243);
										v277 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
										v280 = add_r(v276, mul_r(splat(8u32 as u32), add_r(v277, splat(10u32 as u32))));
										v283 = ldg_u64_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v248, v280), 1);
										v284 = lo::<1, 2>(v283);
										v285 = cne_r(v274, splat(268435455u32 as u32));
										v286 = v285;
										v287 = and_r(v248, v286);
										v288 = cne_r(ld_u8(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
										v289 = v288;
										v290 = bic_r(v287, v289);
										v291 = cne_r(ld_u8(((fp as u64).wrapping_add(28672)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
										v294 = and_r(v285, orr_r(v288, v291));
										v295 = and_r(v248, v294);
										v296 = any(&v295);
										if v296 {
											v299 = fla((fp as u64).wrapping_add(27408), 24);
											v300 = ld_u32(((fp as u64).wrapping_add(27408)) as *const u8, iota(0), 24);
											v301 = add_r(splat(5u32 as u32), v300);
											v305 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v301.0[r], v295.0[r]) }]);
											v306 = i6c2029adf23c09f0(cx, fp.wrapping_add(55808), v295, v84, v305);
											if v296 {
												(v310, v311, v312) = (v295, 0u32, v274);
												'l28: loop {
													'b42: {
														v313 = (v311 == 0u32);
														if v313 {
															v317 = cne_r(ld_u8(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
															v318 = and_r(v317, splat(1));
															v323 = v318;
															break 'b42;
														} else {
															v320 = cne_r(ld_u8(((fp as u64).wrapping_add(28672)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
															v321 = and_r(v320, splat(1));
															v323 = v321;
															break 'b42;
														}
													}
													'b56: {
														v326 = ceq_r(cne_r(v323, R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1]));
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
																			id27ae349c07e5457(cx, fp.wrapping_add(55808), v347, v306, v312, splat(v339 as u32), v355);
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
																	id27ae349c07e5457(cx, fp.wrapping_add(55808), v329, v306, v312, v342, v368);
																	if v313 {
																		v373 = (-1i64 as i32);
																		break 'b131;
																	} else {
																		v373 = (1i64 as i32);
																		break 'b131;
																	}
																}
																v375 = lda_u64(add64(v306, splat64(600u64 as u64)), v329);
																sta_u32(add64(v306, add64(v375, mul64(splat64(4u64 as u64), cat_w(v312, R([vdupq_n_u32(0); 1]))))), v329, splat(v373 as u32));
																i948b97ef9e5f788d(cx, fp.wrapping_add(57344), v329, v306, v312, splat(v373 as u32));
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
											v394 = cne_r(ld_u8(((fp as u64).wrapping_add(28928)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
											v397 = and_r(v394, cne_r(v284, splat(268435455u32 as u32)));
											v398 = and_r(v248, v397);
											v399 = any(&v398);
											if v399 {
												v402 = (((v207 as u64)) as *const u32).read_unaligned();
												v403 = i3da52405010071fc(cx, fp.wrapping_add(55808), v398, v84, v402);
												v404 = fla((fp as u64).wrapping_add(30720), 384);
												v405 = fla((fp as u64).wrapping_add(27404), 24);
												v406 = ld_u32(((fp as u64).wrapping_add(27404)) as *const u8, iota(0), 24);
												v410 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v406), splat(2u32 as u32))));
												v413 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v398, v410), 1);
												v414 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
												v415 = fla((fp as u64).wrapping_add(43008), 384);
												v416 = (fp as u64).wrapping_add(43008);
												v417 = (fp as u64).wrapping_add(87552);
												i9e3fb10fc7d5cfd4(cx, fp.wrapping_add(55808), v398, splat64(v84 as u64), v413, v154, v275, v414, v416.wrapping_sub(v417));
												cpyb((fp as u64).wrapping_add(30720), (fp as u64).wrapping_add(43008), &v398, 384);
												v421 = mul_r(splat(8u32 as u32), v284);
												v424 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(0u32 as u32))));
												v426 = add64(splat64(v403 as u64), cat_w(v424, R([vdupq_n_u32(0); 1])));
												v427 = ld_u32(((fp as u64).wrapping_add(27404)) as *const u8, iota(0), 24);
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v424, 1, v398, v427);
												v431 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(1u32 as u32))));
												v433 = add64(splat64(v403 as u64), cat_w(v431, R([vdupq_n_u32(0); 1])));
												v434 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(55808), v398, v404);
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
								v476 = i73febd2a303ef46e(cx, fp.wrapping_add(55808), v253, v139, v201);
								v477 = v476;
								v478 = and_r(v253, v477);
								v479 = any(&v478);
								if v479 {
									v482 = i3fb3f43b177343fb(cx, fp.wrapping_add(55808), v478, v84, v139, v142, v145, v148, v216, v151, v154, v125, v173, v175);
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
											v522 = cat_w(v521, R([vdupq_n_u32(0); 1]));
											v525 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v515, splat(2u32 as u32))));
											v528 = ldg_u32_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v492, v525), 1);
											v533 = add64(v514, orr_r(v522, shl64(cat_w(v528, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)));
											v534 = add_r(splat(5u32 as u32), v177);
											v538 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v534.0[r], v492.0[r]) }]);
											v539 = i6c2029adf23c09f0(cx, fp.wrapping_add(55808), v492, v84, v538);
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
																			id27ae349c07e5457(cx, fp.wrapping_add(55808), v577, v539, v543, splat(v569 as u32), v585);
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
																	id27ae349c07e5457(cx, fp.wrapping_add(55808), v561, v539, v543, v483, v572);
																	if v545 {
																		v596 = (-1i64 as i32);
																		break 'b132;
																	} else {
																		v596 = (1i64 as i32);
																		break 'b132;
																	}
																}
																v598 = lda_u64(add64(v539, splat64(600u64 as u64)), v561);
																sta_u32(add64(v539, add64(v598, mul64(splat64(4u64 as u64), cat_w(v543, R([vdupq_n_u32(0); 1]))))), v561, splat(v596 as u32));
																i948b97ef9e5f788d(cx, fp.wrapping_add(57344), v561, v539, v543, splat(v596 as u32));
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
									v617 = id96d42b3ec16b207(cx, fp.wrapping_add(55808), v498, v139, v148, v151, v125, v173);
									v619 = cne_r(v617, splat(4294967295u32 as u32));
									v620 = and_r(v498, v619);
									v621 = any(&v620);
									if v621 {
										v624 = i664386320bd3e872(cx, fp.wrapping_add(55808), v620, v84, v139, v142, v145, v148, v216, v151, v154, v125, v173, v175);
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
												v644 = cat_w(v643, R([vdupq_n_u32(0); 1]));
												v647 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v637, splat(1u32 as u32))));
												v650 = ldg_u32_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v629, v647), 1);
												v653 = add64(v644, sx64(v650));
												v654 = cne_r(v497, splat(268435455u32 as u32));
												v657 = and_r(v654, cne_r(v497, splat(268435454u32 as u32)));
												v658 = and_r(v629, v657);
												v659 = any(&v658);
												if v659 {
													v662 = add_r(splat(5u32 as u32), v177);
													v666 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v662.0[r], v658.0[r]) }]);
													v667 = i6c2029adf23c09f0(cx, fp.wrapping_add(55808), v658, v84, v666);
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
																	i034482c08bcce23d(cx, fp.wrapping_add(75264), v697, v702, v139, v142, v145, v148, v704, v151, v707.wrapping_sub(v708));
																	v715 = i6086090d394f9930(cx, fp.wrapping_add(75264), v697, v706, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v687))) as u32)));
																	id27ae349c07e5457(cx, fp.wrapping_add(55808), v697, v701, v497, splat(v687 as u32), v715);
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
																v725 = i461fb5abb2d83784(cx, fp.wrapping_add(55808), v692, v84, v139, v148, v216, v151, v125);
																id27ae349c07e5457(cx, fp.wrapping_add(55808), v692, v724, v497, v206, v725);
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
														sta_u32_o(add64(v729, add64(v735, mul64(splat64(4u64 as u64), cat_w(v497, R([vdupq_n_u32(0); 1]))))), v690, v733);
														i948b97ef9e5f788d(cx, fp.wrapping_add(57344), v690, v729, v497, v733);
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
													v744 = id96d42b3ec16b207(cx, fp.wrapping_add(57856), v683, v139, v148, v151, v125, v173);
													v748 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v744), splat(4u32 as u32))));
													v751 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v683, v748), 1);
													v753 = add_r(splat(5u32 as u32), and_r(v751, splat(7)));
													v757 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v753.0[r], v683.0[r]) }]);
													v758 = i6c2029adf23c09f0(cx, fp.wrapping_add(55808), v683, v84, v757);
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
																		i034482c08bcce23d(cx, fp.wrapping_add(75264), v795, v800, v139, v142, v145, v148, v802, v151, v805.wrapping_sub(v806));
																		v813 = i6086090d394f9930(cx, fp.wrapping_add(75264), v795, v804, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v775))) as u32)));
																		id27ae349c07e5457(cx, fp.wrapping_add(55808), v795, v799, v676, splat(v775 as u32), v813);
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
															id27ae349c07e5457(cx, fp.wrapping_add(55808), v778, v779, v676, v206, v644);
															v782 = lda_u64_o(add64(v779, splat64(600u64 as u64)), v778);
															sta_u32_o(add64(v779, add64(v782, mul64(splat64(4u64 as u64), cat_w(v676, R([vdupq_n_u32(0); 1]))))), v778, splat((-1i64 as i32) as u32));
															i948b97ef9e5f788d(cx, fp.wrapping_add(57344), v778, v779, v676, splat((-1i64 as i32) as u32));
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
																		i034482c08bcce23d(cx, fp.wrapping_add(75264), v845, v850, v139, v142, v145, v148, v852, v151, v855.wrapping_sub(v856));
																		v863 = i6086090d394f9930(cx, fp.wrapping_add(75264), v845, v854, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v827))) as u32)));
																		id27ae349c07e5457(cx, fp.wrapping_add(55808), v845, v849, v768, splat(v827 as u32), v863);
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
															id27ae349c07e5457(cx, fp.wrapping_add(55808), v830, v831, v768, v206, v653);
															v834 = lda_u64_o(add64(v831, splat64(600u64 as u64)), v830);
															sta_u32_o(add64(v831, add64(v834, mul64(splat64(4u64 as u64), cat_w(v768, R([vdupq_n_u32(0); 1]))))), v830, splat((1i64 as i32) as u32));
															i948b97ef9e5f788d(cx, fp.wrapping_add(57344), v830, v831, v768, splat((1i64 as i32) as u32));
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
											v890 = i93d4d20bceb9fc92(cx, fp.wrapping_add(55808), v876, v139, v148, v151, v125, v173, v175);
											v891 = i9261b1f4aad586ed(cx, fp.wrapping_add(55808), v876, v84, v139, v142, v145, v148, v216, v151, v154, v125, v201, v890, v173, v175);
											v893 = and_r(v235, splat(if ((v224 != 0u32)) { u32::MAX } else { 0 }));
											v894 = v893;
											v895 = and_r(v876, v894);
											v896 = any(&v895);
											if v896 {
												v899 = fla((fp as u64).wrapping_add(28160), 128);
												v900 = i8d12a7aa4bd83d6f(cx, fp.wrapping_add(55808), v895, splat64(v84 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v151 as u64), v125, v201, v899);
												break 'b100;
											} else {
												break 'b100;
											}
										}
										'b130: {
											v903 = v889;
											v905 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v903.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v906 = and_r(v876, v905);
											v907 = any(&v906);
											if v907 {
												'b138: {
													v909 = (((v207 as u64)) as *const u32).read_unaligned();
													v910 = i3da52405010071fc(cx, fp.wrapping_add(55808), v906, v84, v909);
													v911 = (fp as u64).wrapping_add(55808);
													core::ptr::copy((v84 as u64) as *const u8, (v911 as u64) as *mut u8, 176);
													v913 = mul_r(splat(8u32 as u32), v176);
													v916 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v913, splat(2u32 as u32))));
													v918 = add64(splat64(v148 as u64), cat_w(v916, R([vdupq_n_u32(0); 1])));
													v919 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v906, v916), 1);
													v920 = i392ca9ffc67f56bc(cx, fp.wrapping_add(63488), v906, v911, v154, v891, v206, v919);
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
													v950 = add64(splat64(v910 as u64), cat_w(v948, R([vdupq_n_u32(0); 1])));
													v951 = and_r(v906, v894);
													v952 = bic_r(v906, v894);
													v953 = any(&v951);
													if v953 {
														v960 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v951, v916), 1);
														v963 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v913, splat(1u32 as u32))));
														v966 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v951, v963), 1);
														v968 = i39a77b21ccc7692f(cx, fp.wrapping_add(55808), v951, v84, v960, v920, sub_r(v966, splat(1u32 as u32)));
														v969 = lo::<1, 2>(v968);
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
													v979 = add64(splat64(v910 as u64), cat_w(v977, R([vdupq_n_u32(0); 1])));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v977, 1, v906, bsl_r(v952, splat(0u32 as u32), splat(1u32 as u32)));
													v984 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(6u32 as u32))));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v984, 1, v906, splat(0u32 as u32));
													v990 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v921, splat(7u32 as u32))));
													stg_u32_o((0u64.wrapping_add((v910 as u64))) as *mut u8, v990, 1, v906, splat(0u32 as u32));
													if v953 {
														v995 = (((v210 as u64)) as *const u32).read_unaligned();
														v996 = i3da52405010071fc(cx, fp.wrapping_add(55808), v951, v84, v995);
														v997 = fla((fp as u64).wrapping_add(28160), 128);
														v999 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]));
														iaba69ae2c2668034(cx, fp.wrapping_add(55808), v951, splat64(v84 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v996 as u64), v177, v997, v206, splat(if false { u32::MAX } else { 0 }), orr_r(v999, add_r(v497, splat(1u32 as u32))));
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
											v1011 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v99 as u64))) as *const u32, v1007.0[r], v957.0[r]) }]);
											v1012 = i6c2029adf23c09f0(cx, fp.wrapping_add(55808), v957, v84, v1011);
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
															i034482c08bcce23d(cx, fp.wrapping_add(75264), v1025, v1029, v139, v142, v145, v148, v1031, v151, v1034.wrapping_sub(v1035));
															v1042 = i6086090d394f9930(cx, fp.wrapping_add(75264), v1025, v1033, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v1016))) as u32)));
															id27ae349c07e5457(cx, fp.wrapping_add(55808), v1025, v1012, v497, splat(v1016 as u32), v1042);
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
														id27ae349c07e5457(cx, fp.wrapping_add(55808), v1020, v1012, v497, v206, cat_w(sub_r(splat(4294967295u32 as u32), v1057), R([vdupq_n_u32(0); 1])));
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b166: {
													v1064 = lda_u64_o(add64(v1012, splat64(600u64 as u64)), v957);
													sta_u32_o(add64(v1012, add64(v1064, mul64(splat64(4u64 as u64), cat_w(v497, R([vdupq_n_u32(0); 1]))))), v957, v903);
													i948b97ef9e5f788d(cx, fp.wrapping_add(57344), v957, v1012, v497, v903);
													v1072 = and_r(v957, v894);
													v1073 = any(&v1072);
													if v1073 {
														v1075 = (((v210 as u64)) as *const u32).read_unaligned();
														v1076 = i3da52405010071fc(cx, fp.wrapping_add(55808), v1072, v84, v1075);
														v1077 = fla((fp as u64).wrapping_add(28160), 128);
														v1078 = (fp as u64).wrapping_add(55808);
														core::ptr::copy((v84 as u64) as *const u8, (v1078 as u64) as *mut u8, 176);
														v1083 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v176), splat(2u32 as u32))));
														v1086 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v1072, v1083), 1);
														v1087 = i392ca9ffc67f56bc(cx, fp.wrapping_add(63488), v1072, v1078, v154, v891, v206, v1086);
														v1088 = cne_r(v1087, splat(4294967295u32 as u32));
														v1089 = R([{ let r = 0usize; vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
														iaba69ae2c2668034(cx, fp.wrapping_add(55808), v1072, splat64(v84 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v1076 as u64), v177, v1077, v206, v1088, orr_r(v1089, add_r(v497, splat(1u32 as u32))));
														break 'b166;
													} else {
														break 'b166;
													}
												}
												v1097 = and_r(v893, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v903.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
												v1098 = and_r(v957, v1097);
												v1099 = any(&v1098);
												if v1099 {
													v1101 = (((v210 as u64)) as *const u32).read_unaligned();
													v1102 = i3da52405010071fc(cx, fp.wrapping_add(55808), v1098, v84, v1101);
													v1103 = (((v207 as u64)) as *const u32).read_unaligned();
													v1104 = i3da52405010071fc(cx, fp.wrapping_add(55808), v1098, v84, v1103);
													v1106 = (((v1104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
													id47d9061ca918a15(cx, fp.wrapping_add(55808), v1098, splat64(v1102 as u64), splat(v1106 as u32), v177, v1012, v497);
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

/// `intern_made_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5ce0b3b9b0b7926(cx: Cx) {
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
	i568e9f2240c1698a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5ebd5884a38c4f0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v13: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: u64;
	let mut v321: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v319: u64;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v275: u32;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v286: u32;
	let mut v294: u32;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<1>;
	let mut v308: u64;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v314: R<1>;
	let mut v316: R<1>;
	v13 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v13);
	v42 = lda_u32_o(add64(v40, splat64(0u64 as u64)), v13);
	v43 = lda_u64(a1, v13);
	v45 = lda_u32_o(add64(v43, splat64(0u64 as u64)), v13);
	v46 = lda_u64(a1, v13);
	v48 = lda_u32_o(add64(v46, splat64(4u64 as u64)), v13);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v13, 0u32);
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(splat(v52 as u32), v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((fp as u64).wrapping_add(14080), 4);
					v104 = ((v52 as u64)).wrapping_mul(4u64);
					v321 = v104.wrapping_shl(5u64 as u32);
					v105 = add64(v102, splat64(v321 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v98, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					if v99 {
						v119 = v52.wrapping_add(1u32);
						(v51, v52) = (v98, v119);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v55 = (fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((fp as u64).wrapping_add(14080), 4);
		v319 = (fp as u64).wrapping_add(14080);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8_o(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words1(v42)[first(&v13) & 7] as u32);
		v79 = (words1(v77)[first(&v13) & 7] as u32);
		v80 = (words1(v48)[first(&v13) & 7] as u32);
		v81 = i0a90f832cbf0be5c(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v319, v78, v79, v80);
		v82 = (words1(v45)[first(&v13) & 7] as u32);
		v83 = i58638357969022c7(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words1(v49)[first(&v13) & 7] as u32);
		v85 = i58638357969022c7(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v122 = add64(a0, splat64(208u64 as u64));
				v123 = lda_u32(v122, v93);
				v125 = cne_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v93, v125);
				v127 = any(&v126);
				if v127 {
					'b16: {
						v130 = lda_u32(v122, v126);
						v131 = fla((fp as u64).wrapping_add(20480), 80);
						v132 = (l64(a0)[first(&v126) & 7] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							v146 = (fp as u64).wrapping_add(20480);
							v147 = (fp as u64).wrapping_add(32256);
							i84ce7911960dc407(cx, fp.wrapping_add(23552), v126, a0, v130, v146.wrapping_sub(v147));
							break 'b16;
						} else {
							v151 = (fp as u64).wrapping_add(20480);
							v152 = (fp as u64).wrapping_add(32256);
							ib98c7d81f1ec0611(cx, fp.wrapping_add(23552), v126, v132, v130, v151.wrapping_sub(v152));
							break 'b16;
						}
					}
					v157 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v158 = lda_u32(v122, v126);
					v159 = lda_u32(v122, v126);
					v160 = i1a9b9e697edaab4d(cx, fp.wrapping_add(23552), v126, a0, v159);
					v162 = lda_u64_o(add64(v160, splat64(336u64 as u64)), v126);
					v163 = lo::<1, 2>(v162);
					v164 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v126, v157);
					v168 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v168, 1, v126, v158);
					v172 = add_r(v81, splat(144u32 as u32));
					v174 = add64(splat64(a2 as u64), cat_w(v172, R([vdupq_n_u32(0); 1])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v172, 1, v126, cat_w(v163, R([vdupq_n_u32(0); 1])));
					v177 = add_r(v81, splat(4u32 as u32));
					v179 = add64(splat64(a2 as u64), cat_w(v177, R([vdupq_n_u32(0); 1])));
					v180 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v177), 1);
					{ let i = words1(v177); stj_u32(v126, orr_r(v180, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 20);
				v140 = (l64(a0)[first(&v93) & 7] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					v184 = (fp as u64).wrapping_add(17920);
					v185 = (fp as u64).wrapping_add(33280);
					if99bbad6d82e66d7(cx, fp.wrapping_add(23552), v93, a0, v184.wrapping_sub(v185));
					break 'b19;
				} else {
					v189 = (fp as u64).wrapping_add(17920);
					v190 = (fp as u64).wrapping_add(33280);
					i8be99e67e4606fc5(cx, fp.wrapping_add(23552), v93, v140, v189.wrapping_sub(v190));
					break 'b19;
				}
			}
			'b22: {
				v194 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 20);
				v195 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 20)) as *const u32).read_unaligned();
				v196 = i9af4b6f6658f8496(cx, fp.wrapping_add(23552), v93, a2, a5, 1u32, v81, v195, true);
				v197 = ceq_r(v196, R([vdupq_n_u32(0); 1]));
				v198 = v197;
				v199 = bic_r(v93, v198);
				v200 = any(&v199);
				if v200 {
					v202 = i9af4b6f6658f8496(cx, fp.wrapping_add(23552), v199, a2, a5, 1u32, v83, 0u32, false);
					v204 = bsl_r(v199, ceq_r(v202, R([vdupq_n_u32(0); 1])), v197);
					v207 = v204;
					break 'b22;
				} else {
					v207 = v197;
					break 'b22;
				}
			}
			'b25: {
				v208 = v207;
				v209 = bic_r(v93, v208);
				v210 = any(&v209);
				if v210 {
					v212 = i9af4b6f6658f8496(cx, fp.wrapping_add(23552), v209, a2, a5, 1u32, v85, 0u32, false);
					v214 = bsl_r(v209, ceq_r(v212, R([vdupq_n_u32(0); 1])), v207);
					v217 = v214;
					break 'b25;
				} else {
					v217 = v207;
					break 'b25;
				}
			}
			v218 = v217;
			v219 = and_r(v93, v218);
			v220 = orr_r(v92, v219);
			v221 = bic_r(v93, v220);
			v222 = any(&v221);
			if v222 {
				'b30: {
					v224 = lda_u64(v39, v221);
					v226 = lda_u32_o(add64(v224, splat64(12u64 as u64)), v221);
					v227 = cne_r(v226, splat(0u32 as u32));
					v228 = ceq_r(v227, R([vdupq_n_u32(0); 1]));
					v229 = v228;
					v230 = and_r(v221, v229);
					v231 = any(&v230);
					if v231 {
						v234 = (words1(v48)[first(&v230) & 7] as u32);
						v235 = idc4c85365a0cc4f1(cx, fp.wrapping_add(23552), v230, a2, a5, 1u32, v81, v234);
						v237 = bsl_r(v230, ceq_r(v235, R([vdupq_n_u32(0); 1])), v228);
						v240 = v237;
						break 'b30;
					} else {
						v240 = v228;
						break 'b30;
					}
				}
				'b33: {
					v241 = v240;
					v242 = bic_r(v221, v241);
					v243 = any(&v242);
					if v243 {
						v245 = (words1(v49)[first(&v242) & 7] as u32);
						v246 = idc4c85365a0cc4f1(cx, fp.wrapping_add(23552), v242, a2, a5, 1u32, v85, v245);
						v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 1])), v240);
						v251 = v248;
						break 'b33;
					} else {
						v251 = v240;
						break 'b33;
					}
				}
				v252 = v251;
				v253 = and_r(v221, v252);
				v254 = orr_r(v220, v253);
				v255 = bic_r(v221, v254);
				v256 = any(&v255);
				if v256 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v264 = a2.wrapping_add(336u64);
						(((v264 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 1])))[last(&v255)] as u64));
						v267 = a2.wrapping_add(344u64);
						(((v267 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 1])))[last(&v255)] as u64));
						v270 = a2.wrapping_add(352u64);
						(((v270 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 1])))[last(&v255)] as u64));
						if v256 {
							v275 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v275 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v256 {
									v286 = v275.wrapping_add(4u32);
									if v256 {
										if ((v286 < 432u32)) {
											v275 = v286;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v280 = v227;
						v281 = and_r(v255, v280);
						v282 = any(&v281);
						if v282 {
							v294 = (words1(v48)[first(&v281) & 7] as u32);
							v295 = ic77147f840341f72(cx, fp.wrapping_add(23552), v281, a0, a2, v294, a5);
							v297 = ceq_r(v295, splat(4294967295u32 as u32));
							v298 = and_r(v281, v297);
							v299 = orr_r(v254, v298);
							v300 = bic_r(v281, v299);
							v301 = any(&v300);
							if v301 {
								v308 = a2.wrapping_add(392u64);
								(((v308 as u64)) as *mut u64).write_unaligned((l64(cat_w(v295, R([vdupq_n_u32(0); 1])))[last(&v300)] as u64));
								v304 = v299;
								break 'b48;
							} else {
								v304 = v299;
								break 'b48;
							}
						} else {
							v304 = v254;
							break 'b48;
						}
					}
					v305 = bic_r(v255, v304);
					v306 = any(&v305);
					if v306 {
						v314 = lda_u32_o(add64(a3, splat64(32u64 as u64)), v305);
						v316 = ie356d700214043d6(cx, fp.wrapping_add(23552), v305, a5, a4, cat_w(v314, R([vdupq_n_u32(0); 1])));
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

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5eef850cb9110a3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i8f28ccaff749e154(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic60c4dae52776258(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v0);
			v22 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
			v27 = lda_u32_o(add64(v20, mul64(cat_w(add_r(v22, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v0);
			v28 = i1a9b9e697edaab4d(cx, fp.wrapping_add(16896), v0, a0, v27);
			v30 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(8704), v0, v28, and_r(a3, splat(268435455u32 as u32)), a4);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i84c0f9f47288a317(cx, fp.wrapping_add(0), v0, v9, v13, a2, a3, a4);
			v34 = v32;
			break 'b3;
		}
	}
	return v34;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic62d3aad6241c8a8(cx: Cx) {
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
	i6d6cf57a5d32ea8f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic63e9a5cec6e08e3(cx: Cx) {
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
	id71188bb09b75d3d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6506a52d181adee(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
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
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `phase_dscan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic663302e2c1c9360(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u64) {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v30: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v100: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: u32;
	v2 = k;
	v13 = 0u64;
	v16 = lda_u64(a0, v2);
	v18 = lda_u32_o(add64(v16, splat64(0u64 as u64)), v2);
	v21 = R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v18, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
	(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(v13 as u64), splat64(v13 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v38 = clt_r(splat(v24 as u32), v21);
				v39 = and_r(v23, v38);
				v40 = any(&v39);
				if v40 {
					'b11: {
						v43 = add_r(splat(v24 as u32), a2);
						v45 = clt_r(v43, v21);
						v46 = and_r(v39, v45);
						v47 = bic_r(v39, v45);
						v48 = any(&v46);
						if v48 {
							v51 = lda_u64(a1, v46);
							v53 = lda_u32(add64(a1, splat64(12u64 as u64)), v46);
							v58 = lda_u64(add64(v51, cat_w(add_r(v53, mul_r(splat(8u32 as u32), v43)), R([vdupq_n_u32(0); 1]))), v46);
							v61 = v58;
							break 'b11;
						} else {
							v61 = splat64(v13 as u64);
							break 'b11;
						}
					}
					'b14: {
						v62 = bsl_w(v47, splat64(0u64 as u64), v61);
						v63 = fla((fp as u64).wrapping_add(7936), 16);
						v64 = (fp as u64).wrapping_add(7936);
						v65 = (fp as u64).wrapping_add(12288);
						ia51da58c4fe87654(cx, fp.wrapping_add(9216), v39, v62, a2, a3, a4, v64.wrapping_sub(v65));
						v69 = ld_u64(((fp as u64).wrapping_add(7936).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v71 = ld_u64(((fp as u64).wrapping_add(7936).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v72 = bsl_w(v39, v69, v25);
						v73 = bsl_w(v39, v71, v26);
						if v48 {
							v75 = lda_u64(a1, v46);
							v77 = lda_u32(add64(a1, splat64(12u64 as u64)), v46);
							v81 = add64(v75, cat_w(add_r(v77, mul_r(splat(8u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
							sta_u64(v81, v46, add64(v27, v72));
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v87 = bsl_w(v39, add64(v27, v73), v27);
					if v40 {
						v89 = v24.wrapping_add(a3);
						(v23, v24, v25, v26, v27) = (v39, v89, v72, v73, v87);
						continue 'l1;
					} else {
						v30 = v87;
						break 'b6;
					}
				} else {
					v30 = v27;
					break 'b6;
				}
			} else {
				v30 = v27;
				break 'b6;
			}
		}
		v32 = cne_r(a2, splat(0u32 as u32));
		v33 = and_r(v2, v32);
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v92 = lda_u64(a1, v34);
			v94 = lda_u32(add64(a1, splat64(12u64 as u64)), v34);
			sta_u64_o(add64(v92, cat_w(add_r(v94, mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v34, v30);
			v100 = lda_u64(a0, v34);
			sta_u64_o(add64(v100, splat64(40u64 as u64)), v34, v30);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic68fc8fcad2d51ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v0 = k;
	v9 = i5adf1c4b97a4d534(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v16 = clt_r(v9, splat(v14 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(v14 as u32), v9);
	v19 = i5adf1c4b97a4d534(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v20 = ibefeb5bb0cc90dd5(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
	v22 = add_r(v19, (lo::<1, 2>(v20)));
	v24 = clt_r(v22, v18);
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, v18);
	v27 = (((v13 as u64)) as *const u32).read_unaligned();
	v29 = clt_r(v26, splat(v27 as u32));
	v30 = bic_r(v0, v29);
	return bsl_r(v30, splat(v27 as u32), v26);
}

/// `wave_head_window`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6929ad96a5200b4(cx: Cx) {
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
	i317d8114f8ef2667(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `drop_parts_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic69a6e773de0c82e(cx: Cx) {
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
	i4589045751d98961(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

