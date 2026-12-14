//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i27e31f0c0dd2bd92(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	ifda0216f638d56dc(cx, fp.wrapping_add(55808), v15, v84.wrapping_sub(v85));
	v88 = fla((fp as u64).wrapping_add(7936), 176);
	v89 = (l64(v88)[first(&v15) & 7] as u64);
	core::ptr::copy((v89 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	v91 = ic2c17aa8155b9af3(cx, fp.wrapping_add(55808), v15, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v95 = ib9bd12cf59c960a7(cx, fp.wrapping_add(55808), v15, v91);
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
				v139 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v134, v84, v138);
				v141 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v134, v84, v141);
				v144 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v134, v84, v144);
				v147 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v148 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v134, v84, v147);
				v150 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v151 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v134, v84, v150);
				v153 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v154 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v134, v84, v153);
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
					v176 = i678679e78a625769(cx, fp.wrapping_add(55808), v169, v139, v148, v151, v125, v173);
					v177 = i4c0efb99a3a39508(cx, fp.wrapping_add(55808), v169, v139, v148, v151, v125, v173, v175);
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
							v201 = i7ee742356a8b8fcc(cx, fp.wrapping_add(55808), v189, v139, v200, v173);
							v202 = and_r(v163, splat(268435455u32 as u32));
							v203 = add_r(v201, splat(8u32 as u32));
							v206 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v189, v203), 1);
							v207 = v99.wrapping_add(56u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v189, v84, v208);
							v210 = v99.wrapping_add(60u64);
							v211 = (((v210 as u64)) as *const u32).read_unaligned();
							v212 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v189, v84, v211);
							v214 = (((v99.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v215 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v189, v84, v214);
							v216 = (fp as u64).wrapping_add(23552);
							v217 = (fp as u64).wrapping_add(59392);
							id5cf771a2a6cc491(cx, fp.wrapping_add(55808), v189, v99, v209, v212, 5u32, v175, 2u32, v215, v216.wrapping_sub(v217));
							v220 = fla((fp as u64).wrapping_add(23552), 56);
							v221 = (l64(v220)[first(&v189) & 7] as u64);
							core::ptr::copy((v221 as u64) as *const u8, (v216 as u64) as *mut u8, 56);
							v224 = (((v216.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(splat(v175.wrapping_mul(8u32) as u32), v177);
							v228 = (((v148.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v231 = add_r(add_r(splat(v228 as u32), mul_r(splat(128u32 as u32), v226)), splat(8u32 as u32));
							v234 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v231), 1);
							v235 = cne_r(v234, splat(0u32 as u32));
							v236 = if513babfa8717c30(cx, fp.wrapping_add(55808), v189, v139, v201);
							v237 = v236;
							v238 = and_r(v189, v237);
							v239 = any(&v238);
							if v239 {
								v242 = fla((fp as u64).wrapping_add(27392), 24);
								v243 = i7834966ad940f95c(cx, fp.wrapping_add(55808), v238, splat64(v84 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v151 as u64), splat64(v154 as u64), v125, v173, v175, v242);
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
										v265 = ia4b24e6543ea0d0b(cx, fp.wrapping_add(55808), v248, splat64(v154 as u64), v243, v257, v259, v260, v261, v262, v263, v264);
										v266 = i0994c30b28b2882f(cx, fp.wrapping_add(55808), v248, v154, v243);
										v267 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
										v270 = add_r(v266, mul_r(splat(8u32 as u32), add_r(v267, splat(9u32 as u32))));
										v273 = ldg_u64_o((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v248, v270), 1);
										v274 = lo::<2, 4>(v273);
										v275 = i0994c30b28b2882f(cx, fp.wrapping_add(55808), v248, v154, v243);
										v276 = i0994c30b28b2882f(cx, fp.wrapping_add(55808), v248, v154, v243);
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
											v306 = i84933b8803f657d7(cx, fp.wrapping_add(55808), v295, v84, v305);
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
																			i390d7d7058b666fd(cx, fp.wrapping_add(55808), v347, v306, v312, splat(v339 as u32), v355);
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
																	i390d7d7058b666fd(cx, fp.wrapping_add(55808), v329, v306, v312, v342, v368);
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
																ice6ebb1954c3b36f(cx, fp.wrapping_add(57344), v329, v306, v312, splat(v373 as u32));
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
												v403 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v398, v84, v402);
												v404 = fla((fp as u64).wrapping_add(30720), 384);
												v405 = fla((fp as u64).wrapping_add(27404), 24);
												v406 = ld_u32(((fp as u64).wrapping_add(27404)) as *const u8, iota(0), 24);
												v410 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v406), splat(2u32 as u32))));
												v413 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v398, v410), 1);
												v414 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
												v415 = fla((fp as u64).wrapping_add(43008), 384);
												v416 = (fp as u64).wrapping_add(43008);
												v417 = (fp as u64).wrapping_add(87552);
												iffe28a3587727f15(cx, fp.wrapping_add(55808), v398, splat64(v84 as u64), v413, v154, v275, v414, v416.wrapping_sub(v417));
												cpyb((fp as u64).wrapping_add(30720), (fp as u64).wrapping_add(43008), &v398, 384);
												v421 = mul_r(splat(8u32 as u32), v284);
												v424 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(0u32 as u32))));
												v426 = add64(splat64(v403 as u64), cat_w(v424, R([vdupq_n_u32(0); 2])));
												v427 = ld_u32(((fp as u64).wrapping_add(27404)) as *const u8, iota(0), 24);
												stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v424, 1, v398, v427);
												v431 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v421, splat(1u32 as u32))));
												v433 = add64(splat64(v403 as u64), cat_w(v431, R([vdupq_n_u32(0); 2])));
												v434 = ib12153af08d061e4(cx, fp.wrapping_add(55808), v398, v404);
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
								v476 = ifaafedcbd5a19246(cx, fp.wrapping_add(55808), v253, v139, v201);
								v477 = v476;
								v478 = and_r(v253, v477);
								v479 = any(&v478);
								if v479 {
									v482 = i6c35149577a2936f(cx, fp.wrapping_add(55808), v478, v84, v139, v142, v145, v148, v216, v151, v154, v125, v173, v175);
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
											v539 = i84933b8803f657d7(cx, fp.wrapping_add(55808), v492, v84, v538);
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
																			i390d7d7058b666fd(cx, fp.wrapping_add(55808), v577, v539, v543, splat(v569 as u32), v585);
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
																	i390d7d7058b666fd(cx, fp.wrapping_add(55808), v561, v539, v543, v483, v572);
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
																ice6ebb1954c3b36f(cx, fp.wrapping_add(57344), v561, v539, v543, splat(v596 as u32));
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
									v617 = iffa1d7d609ed7688(cx, fp.wrapping_add(55808), v498, v139, v148, v151, v125, v173);
									v619 = cne_r(v617, splat(4294967295u32 as u32));
									v620 = and_r(v498, v619);
									v621 = any(&v620);
									if v621 {
										v624 = if115280395a8f4fe(cx, fp.wrapping_add(55808), v620, v84, v139, v142, v145, v148, v216, v151, v154, v125, v173, v175);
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
													v667 = i84933b8803f657d7(cx, fp.wrapping_add(55808), v658, v84, v666);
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
																	i622fa9e6e32ee41e(cx, fp.wrapping_add(75264), v697, v702, v139, v142, v145, v148, v704, v151, v707.wrapping_sub(v708));
																	v715 = i470d1f8bf1e0ff91(cx, fp.wrapping_add(75264), v697, v706, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v687))) as u32)));
																	i390d7d7058b666fd(cx, fp.wrapping_add(55808), v697, v701, v497, splat(v687 as u32), v715);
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
																v725 = ief71e7f4dc4e4c83(cx, fp.wrapping_add(55808), v692, v84, v139, v148, v216, v151, v125);
																i390d7d7058b666fd(cx, fp.wrapping_add(55808), v692, v724, v497, v206, v725);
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
														ice6ebb1954c3b36f(cx, fp.wrapping_add(57344), v690, v729, v497, v733);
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
													v744 = iffa1d7d609ed7688(cx, fp.wrapping_add(57856), v683, v139, v148, v151, v125, v173);
													v748 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v744), splat(4u32 as u32))));
													v751 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v683, v748), 1);
													v753 = add_r(splat(5u32 as u32), and_r(v751, splat(7)));
													v757 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v683, v753), 4);
													v758 = i84933b8803f657d7(cx, fp.wrapping_add(55808), v683, v84, v757);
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
																		i622fa9e6e32ee41e(cx, fp.wrapping_add(75264), v795, v800, v139, v142, v145, v148, v802, v151, v805.wrapping_sub(v806));
																		v813 = i470d1f8bf1e0ff91(cx, fp.wrapping_add(75264), v795, v804, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v775))) as u32)));
																		i390d7d7058b666fd(cx, fp.wrapping_add(55808), v795, v799, v676, splat(v775 as u32), v813);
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
															i390d7d7058b666fd(cx, fp.wrapping_add(55808), v778, v779, v676, v206, v644);
															v782 = lda_u64_o(add64(v779, splat64(600u64 as u64)), v778);
															sta_u32_o(add64(v779, add64(v782, mul64(splat64(4u64 as u64), cat_w(v676, R([vdupq_n_u32(0); 2]))))), v778, splat((-1i64 as i32) as u32));
															ice6ebb1954c3b36f(cx, fp.wrapping_add(57344), v778, v779, v676, splat((-1i64 as i32) as u32));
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
																		i622fa9e6e32ee41e(cx, fp.wrapping_add(75264), v845, v850, v139, v142, v145, v148, v852, v151, v855.wrapping_sub(v856));
																		v863 = i470d1f8bf1e0ff91(cx, fp.wrapping_add(75264), v845, v854, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v827))) as u32)));
																		i390d7d7058b666fd(cx, fp.wrapping_add(55808), v845, v849, v768, splat(v827 as u32), v863);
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
															i390d7d7058b666fd(cx, fp.wrapping_add(55808), v830, v831, v768, v206, v653);
															v834 = lda_u64_o(add64(v831, splat64(600u64 as u64)), v830);
															sta_u32_o(add64(v831, add64(v834, mul64(splat64(4u64 as u64), cat_w(v768, R([vdupq_n_u32(0); 2]))))), v830, splat((1i64 as i32) as u32));
															ice6ebb1954c3b36f(cx, fp.wrapping_add(57344), v830, v831, v768, splat((1i64 as i32) as u32));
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
											v890 = i572d74854ba9e0a4(cx, fp.wrapping_add(55808), v876, v139, v148, v151, v125, v173, v175);
											v891 = i15eb6ae4d683c463(cx, fp.wrapping_add(55808), v876, v84, v139, v142, v145, v148, v216, v151, v154, v125, v201, v890, v173, v175);
											v893 = and_r(v235, splat(if ((v224 != 0u32)) { u32::MAX } else { 0 }));
											v894 = v893;
											v895 = and_r(v876, v894);
											v896 = any(&v895);
											if v896 {
												v899 = fla((fp as u64).wrapping_add(28160), 128);
												v900 = i22afd26b10ee24c5(cx, fp.wrapping_add(55808), v895, splat64(v84 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v151 as u64), v125, v201, v899);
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
													v910 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v906, v84, v909);
													v911 = (fp as u64).wrapping_add(55808);
													core::ptr::copy((v84 as u64) as *const u8, (v911 as u64) as *mut u8, 176);
													v913 = mul_r(splat(8u32 as u32), v176);
													v916 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v913, splat(2u32 as u32))));
													v918 = add64(splat64(v148 as u64), cat_w(v916, R([vdupq_n_u32(0); 2])));
													v919 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v906, v916), 1);
													v920 = i863921721ea9f20c(cx, fp.wrapping_add(63488), v906, v911, v154, v891, v206, v919);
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
														v968 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(55808), v951, v84, v960, v920, sub_r(v966, splat(1u32 as u32)));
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
														v996 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v951, v84, v995);
														v997 = fla((fp as u64).wrapping_add(28160), 128);
														v999 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														i8a6b63f2539db57a(cx, fp.wrapping_add(55808), v951, splat64(v84 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v996 as u64), v177, v997, v206, splat(if false { u32::MAX } else { 0 }), orr_r(v999, add_r(v497, splat(1u32 as u32))));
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
											v1012 = i84933b8803f657d7(cx, fp.wrapping_add(55808), v957, v84, v1011);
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
															i622fa9e6e32ee41e(cx, fp.wrapping_add(75264), v1025, v1029, v139, v142, v145, v148, v1031, v151, v1034.wrapping_sub(v1035));
															v1042 = i470d1f8bf1e0ff91(cx, fp.wrapping_add(75264), v1025, v1033, v125, add_r(v201, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v1016))) as u32)));
															i390d7d7058b666fd(cx, fp.wrapping_add(55808), v1025, v1012, v497, splat(v1016 as u32), v1042);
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
														i390d7d7058b666fd(cx, fp.wrapping_add(55808), v1020, v1012, v497, v206, cat_w(sub_r(splat(4294967295u32 as u32), v1057), R([vdupq_n_u32(0); 2])));
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b166: {
													v1064 = lda_u64_o(add64(v1012, splat64(600u64 as u64)), v957);
													sta_u32_o(add64(v1012, add64(v1064, mul64(splat64(4u64 as u64), cat_w(v497, R([vdupq_n_u32(0); 2]))))), v957, v903);
													ice6ebb1954c3b36f(cx, fp.wrapping_add(57344), v957, v1012, v497, v903);
													v1072 = and_r(v957, v894);
													v1073 = any(&v1072);
													if v1073 {
														v1075 = (((v210 as u64)) as *const u32).read_unaligned();
														v1076 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v1072, v84, v1075);
														v1077 = fla((fp as u64).wrapping_add(28160), 128);
														v1078 = (fp as u64).wrapping_add(55808);
														core::ptr::copy((v84 as u64) as *const u8, (v1078 as u64) as *mut u8, 176);
														v1083 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v176), splat(2u32 as u32))));
														v1086 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v1072, v1083), 1);
														v1087 = i863921721ea9f20c(cx, fp.wrapping_add(63488), v1072, v1078, v154, v891, v206, v1086);
														v1088 = cne_r(v1087, splat(4294967295u32 as u32));
														v1089 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														i8a6b63f2539db57a(cx, fp.wrapping_add(55808), v1072, splat64(v84 as u64), splat64(v148 as u64), splat64(v216 as u64), splat64(v1076 as u64), v177, v1077, v206, v1088, orr_r(v1089, add_r(v497, splat(1u32 as u32))));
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
													v1102 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v1098, v84, v1101);
													v1103 = (((v207 as u64)) as *const u32).read_unaligned();
													v1104 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v1098, v84, v1103);
													v1106 = (((v1104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
													i85c709c43e848373(cx, fp.wrapping_add(55808), v1098, splat64(v1102 as u64), splat(v1106 as u32), v177, v1012, v497);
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

/// `consolidate_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i27f88724fe5903ef(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i4f9bc2d8d583aac2(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i28319362a379fe9a(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i65ea1272f07a7591(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rg_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2841f1550b8b4697(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v28: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v62 = fla((fp as u64).wrapping_add(0), 4);
		v63 = (fp as u64).wrapping_add(0);
		v64 = a2.wrapping_sub(v63);
		v65 = add64(v62, splat64(v64 as u64));
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v69 = add64(v66, splat64(a3.wrapping_sub(v67) as u64));
		v70 = fla((fp as u64).wrapping_add(0), 4);
		v71 = (fp as u64).wrapping_add(0);
		v73 = add64(v70, splat64(a4.wrapping_sub(v71) as u64));
		v17 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v19 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v17, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			(v30, v31, v32) = (v23, 0u32, a1);
			'l3: loop {
				'b9: {
					v33 = any(&v30);
					if v33 {
						v41 = clt_r(splat(v31 as u32), v19);
						v42 = and_r(v30, v41);
						v43 = any(&v42);
						if v43 {
							v49 = lda_u32(add64(a0, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v42);
							v54 = bsl_r(v42, add_r(v32, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v49)))), v32);
							v55 = bic_r(v42, v22);
							v56 = any(&v55);
							if v56 {
								v59 = v31.wrapping_add(1u32);
								(v30, v31, v32) = (v55, v59, v54);
								continue 'l3;
							} else {
								v35 = v54;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				{ let v = v35; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v64 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v23, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v64 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v37 = id9d4b6f138f86371(cx, fp.wrapping_add(2560), v23, a0, a1, v35, a3, a4);
				v38 = bsl_r(v23, v37, splat(if false { u32::MAX } else { 0 }));
				v28 = v38;
				break 'b4;
			}
		} else {
			v28 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v28;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2871634cf2b30818(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v15: i64;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: i64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: u64;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: u64;
	let mut v215: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v140: R<4>;
	let mut v145: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v160: R<4>;
	let mut v224: R<2>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = { let w0 = words2(a1); let w1 = words2(v26); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v28 = lda_u32(v25, v3);
		v30 = and_r(({ let w0 = words2(a1); let w1 = words2(v28); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(({ let w0 = words2(a1); let w1 = words2(v31); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
		v34 = add64(a0, splat64(248u64 as u64));
		v35 = fla((fp as u64).wrapping_add(12544), 32);
		v36 = (l64(v34)[first(&v3) & 7] as u64);
		v38 = eq64(v34, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = any(&v39);
		if v40 {
			v42 = (fp as u64).wrapping_add(12544);
			v43 = (fp as u64).wrapping_add(27136);
			i5ee483b3fb9ba3df(cx, fp.wrapping_add(22016), v3, v34, v33, v30, v42.wrapping_sub(v43));
			break 'b3;
		} else {
			v47 = (fp as u64).wrapping_add(12544);
			v48 = (fp as u64).wrapping_add(27136);
			i379e8c6fc520fae9(cx, fp.wrapping_add(22016), v3, v36, v33, v30, v47.wrapping_sub(v48));
			break 'b3;
		}
	}
	v53 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v54 = mul_r(v27, splat(128u32 as u32));
	v55 = add_r(v54, splat(128u32 as u32));
	v57 = clt_r(v53, v55);
	v58 = bic_r(v3, v57);
	v59 = bsl_r(v58, v55, v53);
	v61 = cge_r(v54, v59);
	v62 = and_r(v3, v61);
	v63 = bic_r(v3, v62);
	v64 = any(&v63);
	if v64 {
		'b8: {
			v66 = ia34a58cb5be64e26(cx, fp.wrapping_add(22016), v63, a0, v35, splat(0u32 as u32));
			v68 = ia34a58cb5be64e26(cx, fp.wrapping_add(22016), v63, a0, v35, sub_r(v53, splat(1u32 as u32)));
			v69 = ib19e06a71c683ebf(cx, fp.wrapping_add(22016), v63, v66, v68, v53);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = ia34a58cb5be64e26(cx, fp.wrapping_add(22016), v73, a0, v35, sub_r(v54, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v15 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = (!0u64);
		v85 = fla((fp as u64).wrapping_add(16384), 16);
		v86 = add64(v85, splat64(0u64 as u64));
		stj_u64(v63, splat64(v84 as u64), |j| (((fp as u64).wrapping_add(16384).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v88 = add64(v85, splat64(8u64 as u64));
		stj_u64(v63, splat64((9223372036854775807i64 as i64) as u64), |j| (((fp as u64).wrapping_add(16384).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v90 = ld_u64(((fp as u64).wrapping_add(16384).wrapping_add(0u64)) as *const u8, iota(0), 16);
		v91 = ld_u64(((fp as u64).wrapping_add(16384).wrapping_add(8u64)) as *const u8, iota(0), 16);
		v92 = fla((fp as u64).wrapping_add(17408), 16);
		v93 = add64(v92, splat64(0u64 as u64));
		stj_u64(v63, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v95 = add64(v92, splat64(8u64 as u64));
		stj_u64(v63, splat64(v70 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v97 = ld_u64(((fp as u64).wrapping_add(17408).wrapping_add(0u64)) as *const u8, iota(0), 16);
		v98 = ld_u64(((fp as u64).wrapping_add(17408).wrapping_add(8u64)) as *const u8, iota(0), 16);
		(v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v63, v54, splat64((9223372036854775807i64 as i64) as u64), splat64(v70 as u64), v83, splat(0u32 as u32), v90, v91, v97, v98);
		'l9: loop {
			'b14: {
				v110 = any(&v100);
				if v110 {
					v167 = clt_r(v101, v59);
					v168 = and_r(v100, v167);
					v169 = any(&v168);
					if v169 {
						v172 = ia34a58cb5be64e26(cx, fp.wrapping_add(22016), v168, a0, v35, v101);
						v174 = lt64s(v172, v102);
						v175 = bic_r(v168, v174);
						v177 = bsl_w(v168, bsl_w(v175, v102, v172), v102);
						v179 = lt64s(v103, v172);
						v180 = bic_r(v168, v179);
						v182 = bsl_w(v168, bsl_w(v180, v103, v172), v103);
						v183 = ceq_r(v101, splat(0u32 as u32));
						v186 = orr_r(v183, ne64(v172, v104));
						v187 = bic_r(v168, v186);
						v190 = bsl_r(v168, add_r(v105, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32))), v105);
						v191 = bsl_w(v168, v172, v104);
						v192 = (fp as u64).wrapping_add(19200);
						v193 = (fp as u64).wrapping_add(26624);
						i8a6d80acd418d6ca(cx, fp.wrapping_add(22016), v168, v172, v66, v101, v69, v192.wrapping_sub(v193));
						v196 = fla((fp as u64).wrapping_add(19200), 16);
						v197 = fla((fp as u64).wrapping_add(20224), 16);
						v198 = (fp as u64).wrapping_add(20224);
						v199 = (fp as u64).wrapping_add(23552);
						i8cedc3fd798f79df(cx, fp.wrapping_add(22016), v168, v85, v196, v198.wrapping_sub(v199));
						cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(20224), &v168, 16);
						v204 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v206 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v207 = bsl_w(v168, v204, v106);
						v208 = bsl_w(v168, v206, v107);
						v209 = fla((fp as u64).wrapping_add(20736), 16);
						v210 = (fp as u64).wrapping_add(20736);
						i723feb5461a690f3(cx, fp.wrapping_add(22016), v168, v92, v196, v210.wrapping_sub(v199));
						cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(20736), &v168, 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v217 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v218 = bsl_w(v168, v215, v108);
						v219 = bsl_w(v168, v217, v109);
						v220 = bic_r(v168, v62);
						v221 = any(&v220);
						if v221 {
							v224 = add_r(v101, splat(1u32 as u32));
							(v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v220, v224, v177, v182, v191, v190, v207, v208, v218, v219);
							continue 'l9;
						} else {
							(v112, v113, v114, v115, v116, v117, v118) = (v177, v182, v207, v208, v218, v219, v190);
							break 'b14;
						}
					} else {
						(v112, v113, v114, v115, v116, v117, v118) = (v102, v103, v106, v107, v108, v109, v105);
						break 'b14;
					}
				} else {
					(v112, v113, v114, v115, v116, v117, v118) = (v102, v103, v106, v107, v108, v109, v105);
					break 'b14;
				}
			}
			v119 = fla((fp as u64).wrapping_add(22016), 104);
			cpy(at((fp as u64).wrapping_add(22016), iota(0), 104), l64(v34), &v63, 104);
			v121 = fla((fp as u64).wrapping_add(22060), 104);
			v122 = ld_u32(((fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v124 = add_r(mul_r(splat(2u32 as u32), v33), v30);
			v125 = fla((fp as u64).wrapping_add(22108), 104);
			v126 = ld_u32(((fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v130 = add_r(v122, mul_r(add_r(mul_r(v124, v126), v27), splat(64u32 as u32)));
			v131 = lda_u64(v34, v63);
			sta_u64_o(add64(v131, cat_w(v130, R([vdupq_n_u32(0); 2]))), v63, v112);
			v135 = lda_u64(v34, v63);
			sta_u64_o(add64(v135, cat_w(add_r(v130, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v113);
			v140 = lda_u64(v34, v63);
			sta_u64_o(add64(v140, cat_w(add_r(v130, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v114);
			v145 = lda_u64(v34, v63);
			sta_u64_o(add64(v145, cat_w(add_r(v130, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v115);
			v150 = lda_u64(v34, v63);
			sta_u64_o(add64(v150, cat_w(add_r(v130, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v116);
			v155 = lda_u64(v34, v63);
			sta_u64_o(add64(v155, cat_w(add_r(v130, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v117);
			v160 = lda_u64(v34, v63);
			sta_u32_o(add64(v160, cat_w(add_r(v130, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v118);
			return ;
		}
	} else {
		return ;
	}
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i28874965491fa3f8(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i2d7fa3e3b0872482(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i288d90d19481f0ff(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u32;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v44: bool;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = (a4 as u32);
				v27 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v31 = cne_r(and_r(ne64(v27, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v32 = and_r(v3, v31);
				v33 = bic_r(v3, v31);
				v34 = any(&v32);
				if v34 {
					'b10: {
						v40 = bsl_r(v32, splat(a1 as u32), splat(0u32 as u32));
						if v34 {
							(v46, v47, v48, v49, v50, v51) = (v32, v40, splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v55 = lda_u32(add64(a0, cat_w(add_r(v47, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
									v59 = lda_u64(add64(a0, cat_w(add_r(v47, splat(144u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
									v60 = bsl_w(v46, v59, v48);
									v62 = and_r(clt_r(a2, v55), splat(1));
									v69 = cne_r(and_r(and_r(v62, and_r(ne64(v60, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v70 = and_r(v46, v69);
									v71 = bic_r(v46, v69);
									v72 = any(&v70);
									if v72 {
										v82 = lda_u32(add64(a0, cat_w(add_r(v47, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v85 = cne_r(and_r(v82, splat(64u32 as u32)), splat(0u32 as u32));
										v86 = bic_r(v70, v85);
										v87 = bsl_r(v86, v47, splat(v23 as u32));
										v89 = add_r(v87, (lo::<2, 4>(v60)));
										v93 = lda_u64(add64(a0, cat_w(add_r(v47, splat(152u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v97 = lda_u32(add64(a0, cat_w(add_r(v47, splat(160u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v99 = and_r(ne64(v93, splat64(0u64 as u64)), splat(1));
										v103 = and_r(and_r(v99, and_r(clt_r(a2, v97), splat(1))), splat(0xff));
										v105 = add_r(v47, (lo::<2, 4>(v93)));
										v108 = cne_r(v103, splat((0i64 as i32) as u32));
										v109 = bic_r(v70, v108);
										v111 = bsl_r(v70, bsl_r(v109, v89, v105), v47);
										v114 = v111;
										break 'b17;
									} else {
										v114 = v47;
										break 'b17;
									}
								}
								v115 = bsl_r(v71, v114, v49);
								v116 = bsl_r(v71, v55, v50);
								v117 = orr_r(v51, v71);
								v118 = bic_r(v46, v117);
								v119 = any(&v118);
								if v119 {
									(v46, v47, v48, v49, v50, v51) = (v118, v114, v60, v115, v116, v117);
									continue 'l9;
								} else {
									(v74, v75) = (v116, v115);
									break 'b10;
								}
							}
						} else {
							(v74, v75) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v34 {
						v123 = sub_r(a2, v74);
						v125 = i94c1a4be89c9d8db(cx, fp.wrapping_add(8704), v32, a0, add_r(v75, splat(40u32 as u32)), v123, a3);
						v126 = bsl_w(v32, v125, splat64(0u64 as u64));
						v43 = v126;
						break 'b8;
					} else {
						v43 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v43 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v44 = any(&v33);
			if v44 {
				v132 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v33);
				v133 = sub_r(a2, v132);
				v135 = i94c1a4be89c9d8db(cx, fp.wrapping_add(8704), v33, a0, splat(a1.wrapping_add(40u32) as u32), v133, a3);
				v136 = bsl_w(v33, v135, v43);
				v38 = v136;
				break 'b5;
			} else {
				v38 = v43;
				break 'b5;
			}
		} else {
			v36 = i39966120c55d48b7(cx, fp.wrapping_add(0), v3, v17, a1, a2, a3, a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

