//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ba835bf673d8c39(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v25: R<2>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u64;
	let mut v188: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v198: R<2>;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v239: u64;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v232: R<2>;
	let mut v252: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v256: bool;
	let mut v260: u32;
	let mut v261: bool;
	let mut v264: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v271: R<2>;
	let mut v279: bool;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v293: R<2>;
	let mut v295: u32;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v785: u32;
	let mut v786: R<4>;
	let mut v788: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v317: R<4>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v343: bool;
	let mut v795: bool;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v335: R<2>;
	let mut v351: u32;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v345: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: bool;
	let mut v797: R<2>;
	let mut v961: bool;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: bool;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: bool;
	let mut v963: R<2>;
	let mut v377: u32;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v818: R<2>;
	let mut v822: R<2>;
	let mut v825: R<2>;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v854: u32;
	let mut v855: u64;
	let mut v856: u32;
	let mut v857: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<4>;
	let mut v864: R<4>;
	let mut v971: u32;
	let mut v972: u32;
	let mut v973: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v416: bool;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v870: bool;
	let mut v981: R<2>;
	let mut v977: R<2>;
	let mut v979: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v836: u32;
	let mut v837: u32;
	let mut v839: R<2>;
	let mut v842: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: bool;
	let mut v948: u32;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v986: bool;
	let mut v1014: u32;
	let mut v1015: R<4>;
	let mut v1017: R<4>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: u32;
	let mut v426: u32;
	let mut v427: u32;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v989: u32;
	let mut v993: R<2>;
	let mut v995: R<4>;
	let mut v999: R<2>;
	let mut v1002: R<2>;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v409: R<2>;
	let mut v445: bool;
	let mut v847: R<2>;
	let mut v885: R<2>;
	let mut v889: R<2>;
	let mut v892: R<2>;
	let mut v895: R<2>;
	let mut v898: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1024: bool;
	let mut v1142: u64;
	let mut v1143: u64;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: bool;
	let mut v1007: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: bool;
	let mut v1026: R<2>;
	let mut v457: u32;
	let mut v458: u32;
	let mut v460: u32;
	let mut v465: u32;
	let mut v469: u32;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v449: bool;
	let mut v903: u32;
	let mut v904: u32;
	let mut v906: R<2>;
	let mut v909: R<2>;
	let mut v1040: u32;
	let mut v1041: u32;
	let mut v1042: bool;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: bool;
	let mut v476: bool;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: bool;
	let mut v1045: R<2>;
	let mut v1047: R<2>;
	let mut v1050: R<2>;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1068: u32;
	let mut v1069: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<4>;
	let mut v1076: R<4>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v564: R<2>;
	let mut v565: u64;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v919: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v929: R<2>;
	let mut v930: R<4>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: bool;
	let mut v1082: bool;
	let mut v489: u32;
	let mut v490: u32;
	let mut v491: u32;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v934: u32;
	let mut v935: u32;
	let mut v937: R<2>;
	let mut v938: u32;
	let mut v941: R<4>;
	let mut v931: R<2>;
	let mut v932: bool;
	let mut v1059: R<2>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: bool;
	let mut v1134: u32;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v496: bool;
	let mut v554: R<2>;
	let mut v576: u64;
	let mut v577: bool;
	let mut v945: R<2>;
	let mut v1090: u32;
	let mut v1091: u32;
	let mut v1092: bool;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v581: R<2>;
	let mut v1099: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v550: R<2>;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1104: bool;
	let mut v520: u32;
	let mut v523: u32;
	let mut v590: bool;
	let mut v1107: u32;
	let mut v1111: R<2>;
	let mut v1113: R<4>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1120: R<2>;
	let mut v1122: R<4>;
	let mut v1125: R<2>;
	let mut v1126: R<4>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v1127: R<2>;
	let mut v1128: bool;
	let mut v527: bool;
	let mut v605: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v1131: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v614: R<2>;
	let mut v621: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v535: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v630: u32;
	let mut v631: u32;
	let mut v633: u32;
	let mut v638: u32;
	let mut v642: u32;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v662: u32;
	let mut v663: u32;
	let mut v664: u32;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v669: bool;
	let mut v776: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v772: R<2>;
	let mut v679: u32;
	let mut v680: u32;
	let mut v682: R<2>;
	let mut v687: u32;
	let mut v688: u64;
	let mut v690: u32;
	let mut v695: u32;
	let mut v698: u32;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v709: R<2>;
	let mut v711: R<4>;
	let mut v714: R<2>;
	let mut v718: R<2>;
	let mut v722: R<2>;
	let mut v724: R<4>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: bool;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v759: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v748: R<2>;
	let mut v750: R<2>;
	let mut v768: R<2>;
	v25 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v25, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v25, v131);
		v133 = bic_r(v25, v132);
		v134 = any(&v133);
		if v134 {
			v146 = cne_r(v114, splat(0u32 as u32));
			v147 = and_r(v133, v146);
			v148 = orr_r(v132, v147);
			v149 = bic_r(v133, v148);
			v150 = any(&v149);
			if v150 {
				v154 = (((v100.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v155 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v154);
				v157 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v158 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v157);
				v160 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v161 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v160);
				v163 = (((v100.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v164 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v163);
				v166 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v167 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v166);
				v169 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v169);
				v171 = (((v103 as u64)) as *const u32).read_unaligned();
				v173 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v176 = (cx.fp as u64).wrapping_add(22528);
				v177 = v100.wrapping_add(56u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v178);
				v180 = v100.wrapping_add(60u64);
				v181 = (((v180 as u64)) as *const u32).read_unaligned();
				v182 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v181);
				v184 = (((v100.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v185 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v184);
				v186 = (cx.fp as u64).wrapping_add(24320);
				i98d1419ae23831b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v100, v179, v182, 5u32, v173, 2u32, v185);
				v188 = (cx.fp as u64).wrapping_add(35840);
				core::ptr::copy((v188 as u64) as *const u8, (v186 as u64) as *mut u8, 56);
				core::ptr::copy((v186 as u64) as *const u8, (v176 as u64) as *mut u8, 56);
				(v193, v194, v195) = (v149, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v196 = any(&v193);
						if v196 {
							v209 = clt_r(v194, splat(v175 as u32));
							v210 = and_r(v193, v209);
							v211 = any(&v210);
							if v211 {
								'b23: {
									v214 = (words2(v194)[first(&v210) & 7] as u32);
									v215 = i8bd31c2973f87b95(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v210, v155, v164, v167, v214, v171, v173);
									v216 = (v215 != 4294967295u32);
									if v216 {
										v219 = ibf4b971d53e659de(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v210, v155, v164, v167, v214, v171);
										v220 = bsl_r(v210, v219, splat(if v216 { u32::MAX } else { 0 }));
										v223 = v220;
										break 'b23;
									} else {
										v223 = splat(if v216 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v224 = v223;
								v225 = and_r(v210, v224);
								v227 = bsl_r(v225, add_r(v195, splat(1u32 as u32)), v195);
								v228 = bic_r(v210, v148);
								v229 = any(&v228);
								if v229 {
									v232 = bsl_r(v228, add_r(v194, splat(1u32 as u32)), v194);
									(v193, v194, v195) = (v228, v232, v227);
									continue 'l13;
								} else {
									v198 = v227;
									break 'b18;
								}
							} else {
								v198 = v195;
								break 'b18;
							}
						} else {
							v198 = v195;
							break 'b18;
						}
					}
					'b24: {
						v199 = (((v177 as u64)) as *const u32).read_unaligned();
						v200 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = cgt_r(v198, splat(0u32 as u32));
						v204 = v203;
						v205 = and_r(v149, v204);
						v206 = any(&v205);
						if v206 {
							v239 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v202 as u32), v198))), R([vdupq_n_u32(0); 2])))[first(&v205) & 7] as u64);
							v240 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v205, v111, 14u32, v239);
							v242 = bsl_r(v205, splat(if ((!v240)) { u32::MAX } else { 0 }), v203);
							v245 = v242;
							break 'b24;
						} else {
							v245 = v203;
							break 'b24;
						}
					}
					v246 = v245;
					v247 = and_r(v149, v246);
					v248 = orr_r(v148, v247);
					v249 = bic_r(v149, v248);
					v250 = any(&v249);
					if v250 {
						'b31: {
							v252 = (((v177 as u64)) as *const u32).read_unaligned();
							v253 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v249, v86, v252);
							v255 = (((v253.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v256 = (v255 != 0u32);
							if v256 {
								v260 = (((v253.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v261 = (v260 == 0u32);
								v264 = v261;
								break 'b31;
							} else {
								v264 = v256;
								break 'b31;
							}
						}
						'b35: {
							v265 = splat(if v264 { u32::MAX } else { 0 });
							v266 = and_r(v249, v265);
							v267 = any(&v266);
							if v267 {
								(v275, v276, v277, v278) = (v266, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v279 = any(&v275);
										if v279 {
											v287 = clt_r(v276, splat(8u32 as u32));
											v288 = and_r(v275, v287);
											v289 = any(&v288);
											if v289 {
												'b51: {
													v293 = add_r(splat(v173.wrapping_mul(8u32) as u32), v276);
													v295 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v298 = add_r(add_r(splat(v295 as u32), mul_r(splat(128u32 as u32), v293)), splat(8u32 as u32));
													v301 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v288, v298), 1);
													v304 = ceq_r(cne_r(v301, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
													v305 = and_r(v288, v304);
													v306 = bic_r(v288, v305);
													v307 = bic_r(v306, v248);
													v308 = any(&v307);
													if v308 {
														v311 = bsl_r(v307, splat(if true { u32::MAX } else { 0 }), v277);
														v312 = add_r(splat(5u32 as u32), v276);
														v316 = ld_u32((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v307, v312), 4);
														v317 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v307, v86, v316);
														v319 = lda_u32(add64(v317, splat64(328u64 as u64)), v307);
														v321 = ceq_r(v319, splat(810440018u32 as u32));
														v322 = and_r(v307, v321);
														v324 = lda_u32(add64(v317, splat64(332u64 as u64)), v322);
														v326 = bsl_r(v322, add_r(v278, v324), v278);
														(v329, v330) = (v311, v326);
														break 'b51;
													} else {
														(v329, v330) = (v277, v278);
														break 'b51;
													}
												}
												v331 = bic_r(v288, v248);
												v332 = any(&v331);
												if v332 {
													v335 = bsl_r(v331, add_r(v276, splat(1u32 as u32)), v276);
													(v275, v276, v277, v278) = (v331, v335, v329, v330);
													continue 'l34;
												} else {
													(v281, v282) = (v330, v329);
													break 'b42;
												}
											} else {
												(v281, v282) = (v278, v277);
												break 'b42;
											}
										} else {
											(v281, v282) = (v278, v277);
											break 'b42;
										}
									}
									v283 = bic_r(v266, v248);
									v284 = any(&v283);
									if v284 {
										(v340, v341, v342) = (v283, splat(0u32 as u32), v281);
										'l52: loop {
											'b65: {
												v343 = any(&v340);
												if v343 {
													v351 = (((v164.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v353 = clt_r(v341, splat(v351 as u32));
													v354 = and_r(v340, v353);
													v355 = any(&v354);
													if v355 {
														'b82: {
															v358 = mul_r(splat(8u32 as u32), v341);
															v361 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(4u32 as u32))));
															v364 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v354, v361), 1);
															v365 = cne_r(v364, splat(4294967295u32 as u32));
															v366 = v365;
															v367 = and_r(v354, v366);
															v370 = and_r(v365, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v364.0[r], vdupq_n_s32(-3)))), splat(v173 as u32)));
															v371 = v370;
															v372 = and_r(v354, v371);
															v373 = any(&v372);
															if v373 {
																v377 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v380 = add_r(add_r(splat(v377 as u32), mul_r(splat(128u32 as u32), v364)), splat(8u32 as u32));
																v383 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v372, v380), 1);
																v385 = bsl_r(v372, cne_r(v383, splat(0u32 as u32)), v370);
																v388 = v385;
																break 'b82;
															} else {
																v388 = v370;
																break 'b82;
															}
														}
														'b104: {
															v389 = v388;
															v390 = and_r(v354, v389);
															v391 = any(&v390);
															if v391 {
																v395 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(2u32 as u32))));
																v398 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v390, v395), 1);
																v399 = ic5c2572f3c15404b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v390, v86, v398);
																v401 = bsl_r(v390, add_r(v342, v399), v342);
																v404 = v401;
																break 'b104;
															} else {
																v404 = v342;
																break 'b104;
															}
														}
														v405 = bic_r(v354, v248);
														v406 = any(&v405);
														if v406 {
															v409 = bsl_r(v405, add_r(v341, splat(1u32 as u32)), v341);
															(v340, v341, v342) = (v405, v409, v404);
															continue 'l52;
														} else {
															v345 = v404;
															break 'b65;
														}
													} else {
														v345 = v342;
														break 'b65;
													}
												} else {
													v345 = v342;
													break 'b65;
												}
											}
											v346 = v282;
											v347 = and_r(v283, v346);
											v348 = any(&v347);
											if v348 {
												(v414, v415) = (v347, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v416 = any(&v414);
														if v416 {
															v431 = clt_r(v415, mul_r(splat(2u32 as u32), v345));
															v432 = and_r(v414, v431);
															v433 = any(&v432);
															if v433 {
																v437 = bsl_r(v432, mul_r(v415, splat(2u32 as u32)), v415);
																v438 = bic_r(v432, v248);
																(v414, v415) = (v438, v437);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v418 = bic_r(v347, v248);
													v420 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v415));
													v421 = add_r(v420, splat(4u32 as u32));
													v422 = add_r(v421, splat(160u32 as u32));
													v424 = (((base_on(&v418, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v426 = (((base_on(&v418, (v155.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v427 = v424.wrapping_add(v426);
													(v441, v442, v443, v444) = (v418, splat(0u32 as u32), splat(0u32 as u32), v422);
													'l119: loop {
														'b139: {
															v445 = any(&v441);
															if v445 {
																v452 = clt_r(v442, splat(v427 as u32));
																v453 = and_r(v441, v452);
																v454 = any(&v453);
																if v454 {
																	v457 = (words2(v442)[first(&v453) & 7] as u32);
																	v458 = ib17655f8dc0064e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v453, v155, v457);
																	v460 = (((v155.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v465 = (((v155.wrapping_add(((v460.wrapping_add(4u32.wrapping_mul(v458)) as u64))) as u64)) as *const u32).read_unaligned();
																	v469 = (((v155.wrapping_add(((v465.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v472, v473, v474, v475) = (v453, splat(1u32 as u32), v443, v444);
																	'l145: loop {
																		'b164: {
																			v476 = any(&v472);
																			if v476 {
																				v484 = clt_r(v473, splat(v469 as u32));
																				v485 = and_r(v472, v484);
																				v486 = any(&v485);
																				if v486 {
																					'b187: {
																						v489 = (words2(v442)[first(&v485) & 7] as u32);
																						v490 = (words2(v473)[first(&v485) & 7] as u32);
																						v491 = id507bba03b538481(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v155, v164, v173, v489, v490);
																						if ((v491 == 0u32)) {
																							(v501, v502) = (v474, v475);
																							break 'b187;
																						} else {
																							v496 = ibddd4909f02604b6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v155, v164, v173, v489, v490, v491);
																							if ((!v496)) {
																								(v501, v502) = (v474, v475);
																								break 'b187;
																							} else {
																								if v486 {
																									'b208: {
																										v512 = (((v100.wrapping_add((((5u32.wrapping_add(((v491.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v513 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v86, v512);
																										v515 = (((v513.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v515 == 810440018u32)) {
																											v520 = (((v513.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v523 = v520;
																											break 'b208;
																										} else {
																											v523 = 0u32;
																											break 'b208;
																										}
																									}
																									(v525, v526) = (v485, splat(16u32 as u32));
																									'l212: loop {
																										'b225: {
																											v527 = any(&v525);
																											if v527 {
																												v539 = clt_r(v526, splat(2u32.wrapping_mul(v523) as u32));
																												v540 = and_r(v525, v539);
																												v541 = any(&v540);
																												if v541 {
																													v545 = bsl_r(v540, mul_r(v526, splat(2u32 as u32)), v526);
																													v546 = bic_r(v540, v248);
																													(v525, v526) = (v546, v545);
																													continue 'l212;
																												} else {
																													break 'b225;
																												}
																											} else {
																												break 'b225;
																											}
																										}
																										v529 = bic_r(v485, v248);
																										v531 = bsl_r(v529, add_r(v474, splat(1u32 as u32)), v474);
																										v535 = bsl_r(v529, add_r(v475, mul_r(splat(4u32 as u32), add_r(v526, splat(v523 as u32)))), v475);
																										(v501, v502) = (v531, v535);
																										break 'b187;
																									}
																								} else {
																									(v501, v502) = (v474, v475);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v503 = bic_r(v485, v248);
																					v504 = any(&v503);
																					if v504 {
																						v550 = bsl_r(v503, add_r(v473, splat(1u32 as u32)), v473);
																						(v472, v473, v474, v475) = (v503, v550, v501, v502);
																						continue 'l145;
																					} else {
																						(v478, v479) = (v501, v502);
																						break 'b164;
																					}
																				} else {
																					(v478, v479) = (v474, v475);
																					break 'b164;
																				}
																			} else {
																				(v478, v479) = (v474, v475);
																				break 'b164;
																			}
																		}
																		v480 = bic_r(v453, v248);
																		v481 = any(&v480);
																		if v481 {
																			v554 = bsl_r(v480, add_r(v442, splat(1u32 as u32)), v442);
																			(v441, v442, v443, v444) = (v480, v554, v478, v479);
																			continue 'l119;
																		} else {
																			(v447, v448) = (v478, v479);
																			break 'b139;
																		}
																	}
																} else {
																	(v447, v448) = (v443, v444);
																	break 'b139;
																}
															} else {
																(v447, v448) = (v443, v444);
																break 'b139;
															}
														}
														v449 = any(&v418);
														if v449 {
															'b165: {
																v558 = cgt_r(v447, splat(8u32 as u32));
																v559 = and_r(v418, v558);
																v560 = any(&v559);
																if v560 {
																	{ let a = [(v253.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v559); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v565 = v111.wrapping_add(360u64);
																	(((v565 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v568 = orr_r(v248, v559);
																	v571 = v568;
																	break 'b165;
																} else {
																	v571 = v248;
																	break 'b165;
																}
															}
															v572 = bic_r(v418, v571);
															v573 = any(&v572);
															if v573 {
																v576 = (l64(cat_w(v448, R([vdupq_n_u32(0); 2])))[first(&v572) & 7] as u64);
																v577 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v572, v111, 15u32, v576);
																if ((!v577)) {
																	v581 = orr_r(v571, v572);
																	v271 = v581;
																	break 'b35;
																} else {
																	if v573 {
																		v584 = (((v180 as u64)) as *const u32).read_unaligned();
																		v585 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v572, v86, v584);
																		(v588, v589) = (v572, splat(0u32 as u32));
																		'l205: loop {
																			'b215: {
																				v590 = any(&v588);
																				if v590 {
																					v599 = clt_r(v589, v415);
																					v600 = and_r(v588, v599);
																					v601 = any(&v600);
																					if v601 {
																						v605 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v589));
																						{ let i = words2(v605); stj_u32(v600, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v609 = bic_r(v600, v571);
																						v610 = any(&v609);
																						if v610 {
																							v614 = bsl_r(v609, add_r(v589, splat(1u32 as u32)), v589);
																							(v588, v589) = (v609, v614);
																							continue 'l205;
																						} else {
																							break 'b215;
																						}
																					} else {
																						break 'b215;
																					}
																				} else {
																					break 'b215;
																				}
																			}
																			(((v585.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v572)] as u32));
																			{ let i = words2(v420); stj_u32(v572, v447, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v617, v618, v619, v620) = (v572, splat(0u32 as u32), splat(0u32 as u32), v422);
																			'l222: loop {
																				'b230: {
																					v621 = any(&v617);
																					if v621 {
																						v625 = clt_r(v618, splat(v427 as u32));
																						v626 = and_r(v617, v625);
																						v627 = any(&v626);
																						if v627 {
																							v630 = (words2(v618)[first(&v626) & 7] as u32);
																							v631 = ib17655f8dc0064e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v626, v155, v630);
																							v633 = (((v155.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v638 = (((v155.wrapping_add(((v633.wrapping_add(4u32.wrapping_mul(v631)) as u64))) as u64)) as *const u32).read_unaligned();
																							v642 = (((v155.wrapping_add(((v638.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v645, v646, v647, v648) = (v626, splat(1u32 as u32), v619, v620);
																							'l231: loop {
																								'b238: {
																									v649 = any(&v645);
																									if v649 {
																										v657 = clt_r(v646, splat(v642 as u32));
																										v658 = and_r(v645, v657);
																										v659 = any(&v658);
																										if v659 {
																											'b243: {
																												v662 = (words2(v618)[first(&v658) & 7] as u32);
																												v663 = (words2(v646)[first(&v658) & 7] as u32);
																												v664 = id507bba03b538481(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v155, v164, v173, v662, v663);
																												if ((v664 == 0u32)) {
																													(v674, v675) = (v647, v648);
																													break 'b243;
																												} else {
																													v669 = ibddd4909f02604b6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v155, v164, v173, v662, v663, v664);
																													if ((!v669)) {
																														(v674, v675) = (v647, v648);
																														break 'b243;
																													} else {
																														if v659 {
																															'b252: {
																																v679 = v664.wrapping_sub(1u32);
																																v680 = (v679 & 255u32);
																																v682 = add_r(v421, mul_r(splat(20u32 as u32), v647));
																																v687 = (((v100.wrapping_add((((5u32.wrapping_add(v680) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v688 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v86, v687);
																																v690 = (((v688.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v690 == 810440018u32)) {
																																	v695 = (((v688.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v698 = v695;
																																	break 'b252;
																																} else {
																																	v698 = 0u32;
																																	break 'b252;
																																}
																															}
																															(v700, v701) = (v658, splat(16u32 as u32));
																															'l253: loop {
																																'b258: {
																																	v702 = any(&v700);
																																	if v702 {
																																		v731 = clt_r(v701, splat(2u32.wrapping_mul(v698) as u32));
																																		v732 = and_r(v700, v731);
																																		v733 = any(&v732);
																																		if v733 {
																																			v737 = bsl_r(v732, mul_r(v701, splat(2u32 as u32)), v701);
																																			v738 = bic_r(v732, v571);
																																			(v700, v701) = (v738, v737);
																																			continue 'l253;
																																		} else {
																																			break 'b258;
																																		}
																																	} else {
																																		break 'b258;
																																	}
																																}
																																v704 = bic_r(v658, v571);
																																v705 = add_r(v682, splat(0u32 as u32));
																																{ let i = words2(v705); stj_u32(v704, splat(v680 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v709 = add_r(v682, splat(4u32 as u32));
																																v711 = add64(splat64(v585 as u64), cat_w(v709, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v709); stj_u32(v704, splat(v679.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v682, splat(8u32 as u32));
																																{ let i = words2(v714); stj_u32(v704, v701, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v682, splat(12u32 as u32));
																																{ let i = words2(v718); stj_u32(v704, v648, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v722 = add_r(v682, splat(16u32 as u32));
																																v724 = add64(splat64(v585 as u64), cat_w(v722, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v722); stj_u32(v704, add_r(v648, mul_r(splat(4u32 as u32), v701)), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v741, v742) = (v704, splat(0u32 as u32));
																																'l259: loop {
																																	'b264: {
																																		v743 = any(&v741);
																																		if v743 {
																																			v753 = clt_r(v742, v701);
																																			v754 = and_r(v741, v753);
																																			v755 = any(&v754);
																																			if v755 {
																																				v759 = add_r(v648, mul_r(splat(4u32 as u32), v742));
																																				{ let i = words2(v759); stj_u32(v754, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v763 = bic_r(v754, v571);
																																				v764 = any(&v763);
																																				if v764 {
																																					v768 = bsl_r(v763, add_r(v742, splat(1u32 as u32)), v742);
																																					(v741, v742) = (v763, v768);
																																					continue 'l259;
																																				} else {
																																					break 'b264;
																																				}
																																			} else {
																																				break 'b264;
																																			}
																																		} else {
																																			break 'b264;
																																		}
																																	}
																																	v748 = bsl_r(v704, add_r(v648, mul_r(splat(4u32 as u32), add_r(v701, splat(v698 as u32)))), v648);
																																	v750 = bsl_r(v704, add_r(v647, splat(1u32 as u32)), v647);
																																	(v674, v675) = (v750, v748);
																																	break 'b243;
																																}
																															}
																														} else {
																															(v674, v675) = (v647, v648);
																															break 'b243;
																														}
																													}
																												}
																											}
																											v676 = bic_r(v658, v571);
																											v677 = any(&v676);
																											if v677 {
																												v772 = bsl_r(v676, add_r(v646, splat(1u32 as u32)), v646);
																												(v645, v646, v647, v648) = (v676, v772, v674, v675);
																												continue 'l231;
																											} else {
																												(v651, v652) = (v674, v675);
																												break 'b238;
																											}
																										} else {
																											(v651, v652) = (v647, v648);
																											break 'b238;
																										}
																									} else {
																										(v651, v652) = (v647, v648);
																										break 'b238;
																									}
																								}
																								v653 = bic_r(v626, v571);
																								v654 = any(&v653);
																								if v654 {
																									v776 = bsl_r(v653, add_r(v618, splat(1u32 as u32)), v618);
																									(v617, v618, v619, v620) = (v653, v776, v651, v652);
																									continue 'l222;
																								} else {
																									break 'b230;
																								}
																							}
																						} else {
																							break 'b230;
																						}
																					} else {
																						break 'b230;
																					}
																				}
																				if v573 {
																					(((v253.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v572)] as u32));
																					v271 = v571;
																					break 'b35;
																				} else {
																					v271 = v571;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v271 = v571;
																		break 'b35;
																	}
																}
															} else {
																v271 = v571;
																break 'b35;
															}
														} else {
															v271 = v248;
															break 'b35;
														}
													}
												}
											} else {
												v271 = v248;
												break 'b35;
											}
										}
									} else {
										v271 = v248;
										break 'b35;
									}
								}
							} else {
								v271 = v248;
								break 'b35;
							}
						}
						v272 = bic_r(v249, v271);
						v273 = any(&v272);
						if v273 {
							'b50: {
								if v273 {
									(v785, v786) = (0u32, splat64(0u64 as u64));
									'l49: loop {
										(v792, v793, v794) = (v272, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v795 = any(&v792);
												if v795 {
													v806 = clt_r(v793, splat(v175 as u32));
													v807 = and_r(v792, v806);
													v808 = any(&v807);
													if v808 {
														'b84: {
															v811 = ia880e2a7737c2c2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v807, v86, v155, v158, v161, v164, v176, v167, v170, v793, v171, v173);
															v812 = cne_r(v811, splat(4294967295u32 as u32));
															v813 = v812;
															v814 = and_r(v807, v813);
															v815 = any(&v814);
															if v815 {
																v818 = iae66f68cae8b6e15(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v814, v155, v164, v167, v793, v171);
																v822 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v818), splat(4u32 as u32))));
																v825 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v814, v822), 1);
																v828 = bsl_r(v814, ceq_r(and_r(v825, splat(7)), splat(v785 as u32)), v812);
																v831 = v828;
																break 'b84;
															} else {
																v831 = v812;
																break 'b84;
															}
														}
														'b108: {
															v832 = v831;
															v833 = and_r(v807, v832);
															v834 = any(&v833);
															if v834 {
																v836 = (words2(v811)[first(&v833) & 7] as u32);
																v837 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v833, v170, v836);
																v839 = bsl_r(v833, add_r(v794, splat(v837 as u32)), v794);
																v842 = v839;
																break 'b108;
															} else {
																v842 = v794;
																break 'b108;
															}
														}
														v843 = bic_r(v807, v271);
														v844 = any(&v843);
														if v844 {
															v847 = bsl_r(v843, add_r(v793, splat(1u32 as u32)), v793);
															(v792, v793, v794) = (v843, v847, v842);
															continue 'l53;
														} else {
															v797 = v842;
															break 'b68;
														}
													} else {
														v797 = v794;
														break 'b68;
													}
												} else {
													v797 = v794;
													break 'b68;
												}
											}
											'b86: {
												v799 = ceq_r(v797, splat(0u32 as u32));
												v800 = and_r(v272, v799);
												v801 = bic_r(v272, v800);
												v802 = bic_r(v801, v271);
												v803 = any(&v802);
												if v803 {
													v854 = (((v100.wrapping_add((((5u32.wrapping_add(v785) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v855 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v802, v86, v854);
													v856 = (words2(v797)[first(&v802) & 7] as u32);
													v857 = i01f9ffabd75820e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v802, v855, v856);
													v859 = ceq_r(v857, splat(4294967295u32 as u32));
													v860 = bic_r(v802, v859);
													v861 = bsl_r(v860, v857, splat(268435455u32 as u32));
													(v866, v867, v868, v869) = (v802, splat(0u32 as u32), v861, v786);
													'l85: loop {
														v870 = any(&v866);
														if v870 {
															v873 = clt_r(v867, splat(v175 as u32));
															v874 = and_r(v866, v873);
															v875 = any(&v874);
															if v875 {
																'b132: {
																	v878 = ia880e2a7737c2c2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v874, v86, v155, v158, v161, v164, v176, v167, v170, v867, v171, v173);
																	v879 = ceq_r(v878, splat(4294967295u32 as u32));
																	v880 = v879;
																	v881 = bic_r(v874, v880);
																	v882 = any(&v881);
																	if v882 {
																		v885 = iae66f68cae8b6e15(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v881, v155, v164, v167, v867, v171);
																		v889 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v885), splat(4u32 as u32))));
																		v892 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v881, v889), 1);
																		v895 = bsl_r(v881, cne_r(and_r(v892, splat(7)), splat(v785 as u32)), v879);
																		v898 = v895;
																		break 'b132;
																	} else {
																		v898 = v879;
																		break 'b132;
																	}
																}
																'b148: {
																	v899 = v898;
																	v900 = bic_r(v874, v899);
																	v901 = any(&v900);
																	if v901 {
																		v903 = (words2(v878)[first(&v900) & 7] as u32);
																		v904 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v900, v170, v903);
																		v906 = bsl_r(v900, splat(if ((v904 == 0u32)) { u32::MAX } else { 0 }), v898);
																		v909 = v906;
																		break 'b148;
																	} else {
																		v909 = v898;
																		break 'b148;
																	}
																}
																'b168: {
																	v910 = v909;
																	v911 = and_r(v874, v910);
																	v912 = bic_r(v874, v911);
																	v913 = bic_r(v912, v271);
																	v914 = any(&v913);
																	if v914 {
																		v919 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v878), splat(3u32 as u32))));
																		{ let i = words2(v919); stj_u32(v913, v868, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v924 = cne_r(v868, splat(268435455u32 as u32));
																		v925 = and_r(v913, v924);
																		v926 = any(&v925);
																		if v926 {
																			v934 = (words2(v878)[first(&v925) & 7] as u32);
																			v935 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v925, v170, v934);
																			v937 = bsl_r(v925, add_r(v868, splat(v935 as u32)), v868);
																			v938 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v925, v170, v934);
																			v941 = bsl_w(v925, add64(v869, splat64(((v938 as u64)) as u64)), v869);
																			(v929, v930) = (v937, v941);
																			break 'b168;
																		} else {
																			(v929, v930) = (v868, v869);
																			break 'b168;
																		}
																	} else {
																		(v929, v930) = (v868, v869);
																		break 'b168;
																	}
																}
																v931 = bic_r(v874, v271);
																v932 = any(&v931);
																if v932 {
																	v945 = bsl_r(v931, add_r(v867, splat(1u32 as u32)), v867);
																	(v866, v867, v868, v869) = (v931, v945, v929, v930);
																	continue 'l85;
																} else {
																	v864 = v930;
																	break 'b86;
																}
															} else {
																v864 = v869;
																break 'b86;
															}
														} else {
															v864 = v869;
															break 'b86;
														}
													}
												} else {
													v864 = v786;
													break 'b86;
												}
											}
											if v273 {
												v948 = v785.wrapping_add(1u32);
												if v273 {
													if ((v948 < 8u32)) {
														(v785, v786) = (v948, v864);
														continue 'l49;
													} else {
														v788 = v864;
														break 'b50;
													}
												} else {
													v788 = v864;
													break 'b50;
												}
											} else {
												v788 = v864;
												break 'b50;
											}
										}
									}
								} else {
									v788 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v273 {
								(v958, v959, v960) = (v272, splat(0u32 as u32), splat(v202 as u32));
								'l62: loop {
									'b81: {
										v961 = any(&v958);
										if v961 {
											v966 = clt_r(v959, splat(v175 as u32));
											v967 = and_r(v958, v966);
											v968 = any(&v967);
											if v968 {
												'b101: {
													v971 = (words2(v959)[first(&v967) & 7] as u32);
													v972 = i8bd31c2973f87b95(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v967, v155, v164, v167, v971, v171, v173);
													v973 = (v972 == 4294967295u32);
													if v973 {
														v981 = splat(if v973 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v977 = ibf4b971d53e659de(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v967, v155, v164, v167, v971, v171);
														v979 = bsl_r(v967, ceq_r(v977, R([vdupq_n_u32(0); 2])), splat(if v973 { u32::MAX } else { 0 }));
														v981 = v979;
														break 'b101;
													}
												}
												'b126: {
													v982 = v981;
													v983 = and_r(v967, v982);
													v984 = bic_r(v967, v983);
													v985 = bic_r(v984, v271);
													v986 = any(&v985);
													if v986 {
														v989 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v993 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v989 as u32), v959), splat(3u32 as u32))));
														v995 = add64(splat64(v167 as u64), cat_w(v993, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v993); stj_u32(v985, orr_r(splat(1610612736u32 as u32), v960), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v999 = bsl_r(v985, add_r(v960, splat(1u32 as u32)), v960);
														v1002 = v999;
														break 'b126;
													} else {
														v1002 = v960;
														break 'b126;
													}
												}
												v1003 = bic_r(v967, v271);
												v1004 = any(&v1003);
												if v1004 {
													v1007 = bsl_r(v1003, add_r(v959, splat(1u32 as u32)), v959);
													(v958, v959, v960) = (v1003, v1007, v1002);
													continue 'l62;
												} else {
													v963 = v1002;
													break 'b81;
												}
											} else {
												v963 = v960;
												break 'b81;
											}
										} else {
											v963 = v960;
											break 'b81;
										}
									}
									if v273 {
										'b116: {
											(((v253.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v963)[last(&v272)] as u32));
											if v273 {
												(v1014, v1015) = (0u32, v788);
												'l115: loop {
													(v1021, v1022, v1023) = (v272, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1024 = any(&v1021);
															if v1024 {
																v1035 = clt_r(v1022, splat(v175 as u32));
																v1036 = and_r(v1021, v1035);
																v1037 = any(&v1036);
																if v1037 {
																	'b159: {
																		v1040 = (words2(v1022)[first(&v1036) & 7] as u32);
																		v1041 = i8bd31c2973f87b95(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1036, v155, v164, v167, v1040, v171, v173);
																		v1042 = (v1041 == v1014);
																		if v1042 {
																			v1045 = ibf4b971d53e659de(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1036, v155, v164, v167, v1040, v171);
																			v1047 = bsl_r(v1036, ceq_r(v1045, R([vdupq_n_u32(0); 2])), splat(if v1042 { u32::MAX } else { 0 }));
																			v1050 = v1047;
																			break 'b159;
																		} else {
																			v1050 = splat(if v1042 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1051 = v1050;
																	v1052 = and_r(v1036, v1051);
																	v1054 = bsl_r(v1052, add_r(v1023, splat(1u32 as u32)), v1023);
																	v1055 = bic_r(v1036, v271);
																	v1056 = any(&v1055);
																	if v1056 {
																		v1059 = bsl_r(v1055, add_r(v1022, splat(1u32 as u32)), v1022);
																		(v1021, v1022, v1023) = (v1055, v1059, v1054);
																		continue 'l127;
																	} else {
																		v1026 = v1054;
																		break 'b144;
																	}
																} else {
																	v1026 = v1023;
																	break 'b144;
																}
															} else {
																v1026 = v1023;
																break 'b144;
															}
														}
														'b161: {
															v1028 = ceq_r(v1026, splat(0u32 as u32));
															v1029 = and_r(v272, v1028);
															v1030 = bic_r(v272, v1029);
															v1031 = bic_r(v1030, v271);
															v1032 = any(&v1031);
															if v1032 {
																v1066 = (((v100.wrapping_add((((5u32.wrapping_add(v1014) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1067 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1031, v86, v1066);
																v1068 = (words2(v1026)[first(&v1031) & 7] as u32);
																v1069 = i01f9ffabd75820e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1031, v1067, v1068);
																v1071 = ceq_r(v1069, splat(4294967295u32 as u32));
																v1072 = bic_r(v1031, v1071);
																v1073 = bsl_r(v1072, v1069, splat(268435455u32 as u32));
																(v1078, v1079, v1080, v1081) = (v1031, splat(0u32 as u32), v1073, v1015);
																'l160: loop {
																	v1082 = any(&v1078);
																	if v1082 {
																		v1085 = clt_r(v1079, splat(v175 as u32));
																		v1086 = and_r(v1078, v1085);
																		v1087 = any(&v1086);
																		if v1087 {
																			'b202: {
																				v1090 = (words2(v1079)[first(&v1086) & 7] as u32);
																				v1091 = i8bd31c2973f87b95(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1086, v155, v164, v167, v1090, v171, v173);
																				v1092 = (v1091 != v1014);
																				if v1092 {
																					v1099 = splat(if v1092 { u32::MAX } else { 0 });
																					break 'b202;
																				} else {
																					v1096 = ibf4b971d53e659de(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1086, v155, v164, v167, v1090, v171);
																					v1097 = bsl_r(v1086, v1096, splat(if v1092 { u32::MAX } else { 0 }));
																					v1099 = v1097;
																					break 'b202;
																				}
																			}
																			'b211: {
																				v1100 = v1099;
																				v1101 = and_r(v1086, v1100);
																				v1102 = bic_r(v1086, v1101);
																				v1103 = bic_r(v1102, v271);
																				v1104 = any(&v1103);
																				if v1104 {
																					v1107 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1107 as u32), v1079), splat(3u32 as u32))));
																					v1113 = add64(splat64(v167 as u64), cat_w(v1111, R([vdupq_n_u32(0); 2])));
																					{ let i = words2(v1111); stj_u32(v1103, orr_r(splat(1610612736u32 as u32), v1080), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1117 = cne_r(v1080, splat(268435455u32 as u32));
																					v1118 = and_r(v1103, v1117);
																					v1120 = bsl_r(v1118, add_r(v1080, splat(1u32 as u32)), v1080);
																					v1122 = bsl_w(v1118, add64(v1081, splat64(1u64 as u64)), v1081);
																					(v1125, v1126) = (v1120, v1122);
																					break 'b211;
																				} else {
																					(v1125, v1126) = (v1080, v1081);
																					break 'b211;
																				}
																			}
																			v1127 = bic_r(v1086, v271);
																			v1128 = any(&v1127);
																			if v1128 {
																				v1131 = bsl_r(v1127, add_r(v1079, splat(1u32 as u32)), v1079);
																				(v1078, v1079, v1080, v1081) = (v1127, v1131, v1125, v1126);
																				continue 'l160;
																			} else {
																				v1076 = v1126;
																				break 'b161;
																			}
																		} else {
																			v1076 = v1081;
																			break 'b161;
																		}
																	} else {
																		v1076 = v1081;
																		break 'b161;
																	}
																}
															} else {
																v1076 = v1015;
																break 'b161;
															}
														}
														if v273 {
															v1134 = v1014.wrapping_add(1u32);
															if v273 {
																if ((v1134 < 8u32)) {
																	(v1014, v1015) = (v1134, v1076);
																	continue 'l115;
																} else {
																	v1017 = v1076;
																	break 'b116;
																}
															} else {
																v1017 = v1076;
																break 'b116;
															}
														} else {
															v1017 = v1076;
															break 'b116;
														}
													}
												}
											} else {
												v1017 = v788;
												break 'b116;
											}
										}
										if v273 {
											v1142 = v253.wrapping_add(344u64);
											v1143 = (((v1142 as u64)) as *const u64).read_unaligned();
											(((v1142 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1143 as u64), v1017))[last(&v272)] as u64));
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
		} else {
			return ;
		}
	}
}

/// `ch_sj`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1bd099cff931d372(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v12 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
				v13 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v12, a1);
				v14 = fla((cx.fp as u64).wrapping_add(14080), 80);
				if v9 {
					idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
					v21 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				} else {
					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v5, v13);
					v25 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				}
			}
			v28 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v14, a1, splat(3u32 as u32));
			v18 = v28;
			break 'b5;
		} else {
			v16 = id3896f58612c2134(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1c24dea3932b8a5a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v176: u64;
	let mut v178: u64;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: R<2>;
	v9 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v9, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v9, v98);
		v100 = bic_r(v9, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v113 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v67, v70, true);
				v115 = fla((cx.fp as u64).wrapping_add(58880), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v100, 216);
				v118 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v120);
				v122 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v123 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v124 = fla((cx.fp as u64).wrapping_add(35840), 64);
				ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v121, v123);
				v126 = fla((cx.fp as u64).wrapping_add(41984), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v100, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v100, 64);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v129);
				v131 = fla((cx.fp as u64).wrapping_add(20144), 216);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(20144)) as *const u8, iota(0), 216);
				v134 = lda_u32(add64(v132, splat64(340u64 as u64)), v100);
				v136 = cne_r(v134, splat(0u32 as u32));
				v137 = and_r(v100, v136);
				v138 = any(&v137);
				if v138 {
					v141 = fla((cx.fp as u64).wrapping_add(38912), 64);
					cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v137, 64);
					v143 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v143, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v137); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v148 = fla((cx.fp as u64).wrapping_add(38912), 64);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
				v150 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v152 = lda_u32(add64(v150, splat64(8u64 as u64)), v100);
				v155 = ceq_r(cne_r(v152, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v156 = and_r(v100, v155);
				v157 = any(&v156);
				if v157 {
					i98487c136122bd27(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v156, v112, v130);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v163 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v164 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v163);
				id5508f2ab8bde2e4(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v112, v118, v130, v164);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
				v167 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v169 = lda_u32(add64(v167, splat64(8u64 as u64)), v100);
				v172 = ceq_r(cne_r(v169, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v173 = and_r(v100, v172);
				v174 = any(&v173);
				if v174 {
					v176 = v78.wrapping_add(372u64);
					v178 = (((v130.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v176 as u64)) as *mut u32).write_unaligned(((v178 as u32)));
					break 'b19;
				} else {
					break 'b19;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
			v184 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
			v186 = lda_u32(add64(v184, splat64(8u64 as u64)), v100);
			v188 = cne_r(v186, splat(0u32 as u32));
			v189 = and_r(v100, v188);
			v190 = any(&v189);
			if v190 {
				v192 = v78.wrapping_add(360u64);
				v193 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v195 = lda_u32(add64(v193, splat64(8u64 as u64)), v189);
				(((v192 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v195))[last(&v189)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1c72718da1add55c(cx: Cx) {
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
	ia870e21b7e47f794(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of2`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ccd86b5f1680346(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>, a4: u32, a5: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v1 = k;
	v9 = fla((cx.fp as u64).wrapping_add(6912), 368);
	v10 = (cx.fp as u64).wrapping_add(18688);
	if4feecd3ad48b354(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64).wrapping_add(60416);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 368);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 368), [(v10 as u64); 8], &v1, 368);
	v15 = fla((cx.fp as u64).wrapping_add(7216), 368);
	{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7192), 368);
	v18 = (a2 as u64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7176), 368);
	{ let i = words2(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(7184), 368);
	{ let i = words2(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(30720), 368);
	cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `px_hash_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d51e0e8ab020846(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v38: R<2>;
	'b4: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v22 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
			(v28, v29) = (0u32, v22);
			'l3: loop {
				'b7: {
					v33 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v28 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v34 = and_r(v1, v33);
					v35 = any(&v34);
					if v35 {
						v40 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, splat(v28 as u32));
						v41 = v40;
						v45 = bsl_r(v34, mul_r(eor_r(v29, (lo::<2, 4>(v41))), splat(2246822519u32 as u32)), v29);
						v50 = bsl_r(v34, mul_r(eor_r(v45, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v29);
						v53 = v50;
						break 'b7;
					} else {
						v53 = v29;
						break 'b7;
					}
				}
				'b12: {
					v54 = any(&v1);
					if v54 {
						v56 = v28.wrapping_add(1u32);
						if v54 {
							if ((v56 < 16u32)) {
								(v28, v29) = (v56, v53);
								continue 'l3;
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
				v38 = eor_r(v53, R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v26 = v38;
				break 'b4;
			}
		} else {
			v24 = id1d7a36ba575a5ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d7a854a5021857d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `plan_order_order_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1dabef0a2e973958(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			'b13: {
				v117 = (((v71.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v118 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v117);
				v120 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v120);
				v123 = (((v118.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
				v125 = (((v74.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
				if ((v125 != 0u64)) {
					v130 = 336u32.wrapping_add(1704u32.wrapping_mul(v123));
					v132 = add_r(splat(v130 as u32), mul_r(splat(4u32 as u32), v85));
					v135 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v104, v132), 1);
					v138 = v135;
					break 'b13;
				} else {
					v138 = v85;
					break 'b13;
				}
			}
			v139 = (cx.fp as u64).wrapping_add(20992);
			i02452c25c78a7478(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v74);
			v141 = (cx.fp as u64).wrapping_add(44032);
			core::ptr::copy((v141 as u64) as *const u8, (v139 as u64) as *mut u8, 216);
			v144 = (((v71.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v145 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v144);
			v147 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v148 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v147);
			v150 = (((v74.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			i1884685bce912c54(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v139, v118, v121, v145, v148, v138, v150);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1db9f79a118c6d7e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i8f481e04425c9c26(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i545d14f3520a054f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `refs_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1dc869f0801877be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v109 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			ib74764584c787d04(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 30u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1de39a716b3f5b8a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v37: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	v1 = k;
	v17 = R([vdupq_n_u32(0); 2]);
	v21 = 0u32;
	v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v24 = v23.wrapping_sub(1u32);
	v25 = idb7b1faccea68cd9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, splat(v24 as u32));
	(v28, v29, v30, v31, v32) = (v1, splat(0u32 as u32), v26, splat(v21 as u32), v17);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(v29, splat(v24 as u32));
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
						v52 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = ic1519620d7cb4f37(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v58, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v81 = bsl_r(v77, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31, v32) = (v77, v81, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1de9806a5791966d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: R<2>, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a7 as u32), |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a8 as u32), |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a9 as u32), |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a10 as u32), |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a11 as u32), |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e75d27e0d045fd0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e7a98b7dc7c4176(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v149: u32;
	let mut v150: R<4>;
	let mut v152: u32;
	let mut v153: R<4>;
	let mut v155: u32;
	let mut v156: R<4>;
	let mut v158: u32;
	let mut v159: R<4>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v61, v114);
							if v116 {
								v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
								v149 = (((v142.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v150 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v149 as u32));
								v152 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v153 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v152 as u32));
								v155 = (((v142.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v156 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v155 as u32));
								v158 = (((v142.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v159 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v158 as u32));
								v161 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v162 = (l64(v150)[first(&v115) & 7] as u64);
								v163 = (l64(v153)[first(&v115) & 7] as u64);
								v164 = (l64(v156)[first(&v115) & 7] as u64);
								v165 = (l64(v159)[first(&v115) & 7] as u64);
								v166 = ie2d7bd2ee3094f9a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v162, v163, v164, v165, v161);
								v169 = v166;
								break 'b25;
							} else {
								v169 = v44;
								break 'b25;
							}
						}
						v171 = (words2(bsl_r(v137, splat(0u32 as u32), splat(v169 as u32)))[first(&v61) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v171);
						if v62 {
							v174 = v85.wrapping_add(1u32);
							if v62 {
								if ((v174 < v47)) {
									v85 = v174;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_fn_swap`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e901415946aaa27(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v10 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32));
	v13 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	return cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `wv_hole`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1f5afcc7115222ad(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	v1 = k;
	v9 = (l64(a0)[first(&v1) & 7] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, splat(0u32 as u32));
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(v26, v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					v38 = add64(a0, cat_w(add_r(v21, mul_r(splat(4u32 as u32), v26)), R([vdupq_n_u32(0); 2])));
					v40 = ceq_r(v26, splat(0u32 as u32));
					v41 = bic_r(v31, v40);
					sta_u32(v38, v31, bsl_r(v41, splat(0u32 as u32), splat(4294967295u32 as u32)));
					if v32 {
						v47 = bsl_r(v31, add_r(v26, splat(1u32 as u32)), v26);
						(v25, v26) = (v31, v47);
						continue 'l3;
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
	} else {
		i72e40f38d66bdade(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
		return ;
	}
}

