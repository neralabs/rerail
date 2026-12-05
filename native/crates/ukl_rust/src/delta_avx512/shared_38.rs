//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i785b1feb67b93e34(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v25: R<1>;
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
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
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
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v198: R<1>;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v239: u64;
	let mut v240: bool;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v232: R<1>;
	let mut v252: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v256: bool;
	let mut v260: u32;
	let mut v261: bool;
	let mut v264: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v271: R<1>;
	let mut v279: bool;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v293: R<1>;
	let mut v295: u32;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v785: u32;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v343: bool;
	let mut v795: bool;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v335: R<1>;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v345: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v797: R<1>;
	let mut v961: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: bool;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v963: R<1>;
	let mut v377: u32;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v825: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v854: u32;
	let mut v855: u64;
	let mut v856: u32;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<2>;
	let mut v864: R<2>;
	let mut v971: u32;
	let mut v972: u32;
	let mut v973: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v416: bool;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v870: bool;
	let mut v981: R<1>;
	let mut v977: R<1>;
	let mut v979: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v836: u32;
	let mut v837: u32;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v948: u32;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1014: u32;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v426: u32;
	let mut v427: u32;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v989: u32;
	let mut v993: R<1>;
	let mut v995: R<2>;
	let mut v999: R<1>;
	let mut v1002: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v409: R<1>;
	let mut v445: bool;
	let mut v847: R<1>;
	let mut v885: R<1>;
	let mut v889: R<1>;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v898: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1024: bool;
	let mut v1142: u64;
	let mut v1143: u64;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v1007: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: bool;
	let mut v1026: R<1>;
	let mut v457: u32;
	let mut v458: u32;
	let mut v460: u32;
	let mut v465: u32;
	let mut v469: u32;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v449: bool;
	let mut v903: u32;
	let mut v904: u32;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v1040: u32;
	let mut v1041: u32;
	let mut v1042: bool;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: bool;
	let mut v476: bool;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v1045: R<1>;
	let mut v1047: R<1>;
	let mut v1050: R<1>;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1068: u32;
	let mut v1069: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<2>;
	let mut v1076: R<2>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v564: R<1>;
	let mut v565: u64;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v919: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v929: R<1>;
	let mut v930: R<2>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: bool;
	let mut v1082: bool;
	let mut v489: u32;
	let mut v490: u32;
	let mut v491: u32;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v934: u32;
	let mut v935: u32;
	let mut v937: R<1>;
	let mut v938: u32;
	let mut v941: R<2>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v1059: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: bool;
	let mut v1134: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v496: bool;
	let mut v554: R<1>;
	let mut v576: u64;
	let mut v577: bool;
	let mut v945: R<1>;
	let mut v1090: u32;
	let mut v1091: u32;
	let mut v1092: bool;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v581: R<1>;
	let mut v1099: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v550: R<1>;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: bool;
	let mut v520: u32;
	let mut v523: u32;
	let mut v590: bool;
	let mut v1107: u32;
	let mut v1111: R<1>;
	let mut v1113: R<2>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1122: R<2>;
	let mut v1125: R<1>;
	let mut v1126: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v1127: R<1>;
	let mut v1128: bool;
	let mut v527: bool;
	let mut v605: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v1131: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v614: R<1>;
	let mut v621: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v535: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v630: u32;
	let mut v631: u32;
	let mut v633: u32;
	let mut v638: u32;
	let mut v642: u32;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v662: u32;
	let mut v663: u32;
	let mut v664: u32;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v669: bool;
	let mut v776: R<1>;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v772: R<1>;
	let mut v679: u32;
	let mut v680: u32;
	let mut v682: R<1>;
	let mut v687: u32;
	let mut v688: u64;
	let mut v690: u32;
	let mut v695: u32;
	let mut v698: u32;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v709: R<1>;
	let mut v711: R<2>;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v722: R<1>;
	let mut v724: R<2>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v759: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v768: R<1>;
	v25 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(16u32) as u32), a28);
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
				v155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v154);
				v157 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v157);
				v160 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v160);
				v163 = (((v100.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v164 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v163);
				v166 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v166);
				v169 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v169);
				v171 = (((v103 as u64)) as *const u32).read_unaligned();
				v173 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v176 = (cx.fp as u64).wrapping_add(22528);
				v177 = v100.wrapping_add(56u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v178);
				v180 = v100.wrapping_add(60u64);
				v181 = (((v180 as u64)) as *const u32).read_unaligned();
				v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v181);
				v184 = (((v100.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v184);
				v186 = (cx.fp as u64).wrapping_add(24320);
				i3380e7ddd8b5b813(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v100, v179, v182, 5u32, v173, 2u32, v185);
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
									v214 = (words1(v194)[first(&v210) & 15] as u32);
									v215 = i68602cecf9639ebb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v210, v155, v164, v167, v214, v171, v173);
									v216 = (v215 != 4294967295u32);
									if v216 {
										v219 = id7af24ddf44d3330(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v210, v155, v164, v167, v214, v171);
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
						v200 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = cgt_r(v198, splat(0u32 as u32));
						v204 = v203;
						v205 = and_r(v149, v204);
						v206 = any(&v205);
						if v206 {
							v239 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v202 as u32), v198))), R([vdupq_n_u32(0); 1])))[first(&v205) & 15] as u64);
							v240 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v205, v111, 14u32, v239);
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
							v253 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v249, v86, v252);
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
													v304 = ceq_r(cne_r(v301, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
													v305 = and_r(v288, v304);
													v306 = bic_r(v288, v305);
													v307 = bic_r(v306, v248);
													v308 = any(&v307);
													if v308 {
														v311 = bsl_r(v307, splat(if true { u32::MAX } else { 0 }), v277);
														v312 = add_r(splat(5u32 as u32), v276);
														v316 = ld_u32((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v307, v312), 4);
														v317 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v307, v86, v316);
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
																v399 = ie455c75107f9554f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v390, v86, v398);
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
																	v457 = (words1(v442)[first(&v453) & 15] as u32);
																	v458 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v453, v155, v457);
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
																						v489 = (words1(v442)[first(&v485) & 15] as u32);
																						v490 = (words1(v473)[first(&v485) & 15] as u32);
																						v491 = if76b9a5a5321bbc6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v155, v164, v173, v489, v490);
																						if ((v491 == 0u32)) {
																							(v501, v502) = (v474, v475);
																							break 'b187;
																						} else {
																							v496 = i2a2460c34f1a4bb9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v155, v164, v173, v489, v490, v491);
																							if ((!v496)) {
																								(v501, v502) = (v474, v475);
																								break 'b187;
																							} else {
																								if v486 {
																									'b208: {
																										v512 = (((v100.wrapping_add((((5u32.wrapping_add(((v491.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v513 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v86, v512);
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
																	{ let a = [(v253.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v559); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
																v576 = (l64(cat_w(v448, R([vdupq_n_u32(0); 1])))[first(&v572) & 15] as u64);
																v577 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v572, v111, 15u32, v576);
																if ((!v577)) {
																	v581 = orr_r(v571, v572);
																	v271 = v581;
																	break 'b35;
																} else {
																	if v573 {
																		v584 = (((v180 as u64)) as *const u32).read_unaligned();
																		v585 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v572, v86, v584);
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
																						{ let i = words1(v605); stj_u32(v600, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																			(((v585.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v572)] as u32));
																			{ let i = words1(v420); stj_u32(v572, v447, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v617, v618, v619, v620) = (v572, splat(0u32 as u32), splat(0u32 as u32), v422);
																			'l222: loop {
																				'b230: {
																					v621 = any(&v617);
																					if v621 {
																						v625 = clt_r(v618, splat(v427 as u32));
																						v626 = and_r(v617, v625);
																						v627 = any(&v626);
																						if v627 {
																							v630 = (words1(v618)[first(&v626) & 15] as u32);
																							v631 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v626, v155, v630);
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
																												v662 = (words1(v618)[first(&v658) & 15] as u32);
																												v663 = (words1(v646)[first(&v658) & 15] as u32);
																												v664 = if76b9a5a5321bbc6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v155, v164, v173, v662, v663);
																												if ((v664 == 0u32)) {
																													(v674, v675) = (v647, v648);
																													break 'b243;
																												} else {
																													v669 = i2a2460c34f1a4bb9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v155, v164, v173, v662, v663, v664);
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
																																v688 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v86, v687);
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
																																{ let i = words1(v705); stj_u32(v704, splat(v680 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v709 = add_r(v682, splat(4u32 as u32));
																																v711 = add64(splat64(v585 as u64), cat_w(v709, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v709); stj_u32(v704, splat(v679.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v682, splat(8u32 as u32));
																																{ let i = words1(v714); stj_u32(v704, v701, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v682, splat(12u32 as u32));
																																{ let i = words1(v718); stj_u32(v704, v648, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v722 = add_r(v682, splat(16u32 as u32));
																																v724 = add64(splat64(v585 as u64), cat_w(v722, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v722); stj_u32(v704, add_r(v648, mul_r(splat(4u32 as u32), v701)), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																																				{ let i = words1(v759); stj_u32(v754, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																					(((v253.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v572)] as u32));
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
															v811 = id40ca609f373ad26(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v807, v86, v155, v158, v161, v164, v176, v167, v170, v793, v171, v173);
															v812 = cne_r(v811, splat(4294967295u32 as u32));
															v813 = v812;
															v814 = and_r(v807, v813);
															v815 = any(&v814);
															if v815 {
																v818 = ia6c0a9f0cfe37ce6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v814, v155, v164, v167, v793, v171);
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
																v836 = (words1(v811)[first(&v833) & 15] as u32);
																v837 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v833, v170, v836);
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
													v855 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v802, v86, v854);
													v856 = (words1(v797)[first(&v802) & 15] as u32);
													v857 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v802, v855, v856);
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
																	v878 = id40ca609f373ad26(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v874, v86, v155, v158, v161, v164, v176, v167, v170, v867, v171, v173);
																	v879 = ceq_r(v878, splat(4294967295u32 as u32));
																	v880 = v879;
																	v881 = bic_r(v874, v880);
																	v882 = any(&v881);
																	if v882 {
																		v885 = ia6c0a9f0cfe37ce6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v881, v155, v164, v167, v867, v171);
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
																		v903 = (words1(v878)[first(&v900) & 15] as u32);
																		v904 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v900, v170, v903);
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
																		{ let i = words1(v919); stj_u32(v913, v868, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v924 = cne_r(v868, splat(268435455u32 as u32));
																		v925 = and_r(v913, v924);
																		v926 = any(&v925);
																		if v926 {
																			v934 = (words1(v878)[first(&v925) & 15] as u32);
																			v935 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v925, v170, v934);
																			v937 = bsl_r(v925, add_r(v868, splat(v935 as u32)), v868);
																			v938 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v925, v170, v934);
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
													v971 = (words1(v959)[first(&v967) & 15] as u32);
													v972 = i68602cecf9639ebb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v967, v155, v164, v167, v971, v171, v173);
													v973 = (v972 == 4294967295u32);
													if v973 {
														v981 = splat(if v973 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v977 = id7af24ddf44d3330(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v967, v155, v164, v167, v971, v171);
														v979 = bsl_r(v967, ceq_r(v977, R([vdupq_n_u32(0); 1])), splat(if v973 { u32::MAX } else { 0 }));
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
														v995 = add64(splat64(v167 as u64), cat_w(v993, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v993); stj_u32(v985, orr_r(splat(1610612736u32 as u32), v960), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											(((v253.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v963)[last(&v272)] as u32));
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
																		v1040 = (words1(v1022)[first(&v1036) & 15] as u32);
																		v1041 = i68602cecf9639ebb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1036, v155, v164, v167, v1040, v171, v173);
																		v1042 = (v1041 == v1014);
																		if v1042 {
																			v1045 = id7af24ddf44d3330(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1036, v155, v164, v167, v1040, v171);
																			v1047 = bsl_r(v1036, ceq_r(v1045, R([vdupq_n_u32(0); 1])), splat(if v1042 { u32::MAX } else { 0 }));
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
																v1067 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1031, v86, v1066);
																v1068 = (words1(v1026)[first(&v1031) & 15] as u32);
																v1069 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1031, v1067, v1068);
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
																				v1090 = (words1(v1079)[first(&v1086) & 15] as u32);
																				v1091 = i68602cecf9639ebb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1086, v155, v164, v167, v1090, v171, v173);
																				v1092 = (v1091 != v1014);
																				if v1092 {
																					v1099 = splat(if v1092 { u32::MAX } else { 0 });
																					break 'b202;
																				} else {
																					v1096 = id7af24ddf44d3330(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1086, v155, v164, v167, v1090, v171);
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
																					v1113 = add64(splat64(v167 as u64), cat_w(v1111, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1111); stj_u32(v1103, orr_r(splat(1610612736u32 as u32), v1080), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78833929ffe65c23(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78a4b7b1c9f9d31c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v22: R<1>;
	let mut v43: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, splat(0u32 as u32), v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(v40, v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, mul_r(splat(4u32 as u32), v40));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 1]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v113 = bsl_r(v84, add_r(v40, splat(1u32 as u32)), v40);
										(v39, v40, v41, v42) = (v84, v113, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `wv_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78aac075b115c8ce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = i0727b201c1cb36d0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78c44df738dd0d72(cx: Cx) {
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
	i508c23dcbb7c0a0e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78d6ef8b53d1752d(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	id2eb7df492f29bb1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `po_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78f5701282e9fed3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v182: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v173: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v184: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v185: R<2>;
	let mut v133: bool;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v225: R<1>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	'b5: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = (l64(a0)[first(&v3) & 15] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = (l64(a1)[first(&v3) & 15] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a6)[first(&v3) & 15] as u64);
		v33 = eq64(a6, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = ia71e92bed91b8be6(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
				sta_u32(a6, v3, splat(3u32 as u32));
				v41 = ceq_r(a4, splat(0u32 as u32));
				v42 = and_r(v3, v41);
				v43 = any(&v42);
				if v43 {
					v49 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v42, a5, 65536u64);
					(v52, v53) = (v42, v49);
					break 'b6;
				} else {
					(v52, v53) = (v11, splat64(v14 as u64));
					break 'b6;
				}
			}
			v54 = bic_r(v3, v52);
			v55 = any(&v54);
			if v55 {
				(v59, v60, v61, v62, v63, v64, v65) = (v54, splat(0u32 as u32), splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v59);
						if v66 {
							v72 = clt_r(v60, v38);
							v75 = and_r(v72, clt_r(v60, splat(16u32 as u32)));
							v76 = and_r(v59, v75);
							v77 = any(&v76);
							if v77 {
								'b21: {
									v83 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v60.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
									v84 = and_r(v76, v83);
									v85 = bic_r(v76, v84);
									v86 = bic_r(v85, v52);
									v87 = any(&v86);
									if v87 {
										'b23: {
											v90 = fla((cx.fp as u64).wrapping_add(11776), 8);
											v91 = (words1(v60)[first(&v86) & 15] as u32);
											v92 = i62a2b9bd0fadc2d4(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a1, a2, v91, v90);
											v93 = fla((cx.fp as u64).wrapping_add(13056), 24);
											ia3844869ea5d2404(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a3, v91, v93);
											v95 = ceq_r(v92, splat(4u32 as u32));
											v97 = orr_r(v95, ceq_r(v92, splat(5u32 as u32)));
											v98 = v97;
											v99 = and_r(v86, v98);
											v100 = any(&v99);
											if v100 {
												v111 = ld64n((cx.fp as u64).wrapping_add(11776) as u64);
												v112 = fla((cx.fp as u64).wrapping_add(12288), 8);
												v113 = (words1(v60)[first(&v99) & 15] as u32);
												v114 = i119eb22b05a55e12(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v99, a0, a3, v113, v111, v112);
												v115 = bsl_r(v99, v114, v97);
												v118 = v115;
												break 'b23;
											} else {
												v118 = v97;
												break 'b23;
											}
										}
										'b33: {
											v119 = v118;
											v120 = and_r(v86, v119);
											v121 = bic_r(v86, v119);
											v122 = any(&v120);
											if v122 {
												v124 = fla((cx.fp as u64).wrapping_add(12288), 8);
												v125 = ld64n((cx.fp as u64).wrapping_add(12288) as u64);
												v126 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v120, v125, 65536u64);
												v127 = bsl_w(v120, v126, v61);
												v128 = bsl_r(v120, splat(1u32 as u32), v62);
												(v131, v132) = (v127, v128);
												break 'b33;
											} else {
												(v131, v132) = (v61, v62);
												break 'b33;
											}
										}
										'b41: {
											v133 = any(&v121);
											if v133 {
												'b44: {
													v135 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
													v137 = eq64(v135, splat64(0u64 as u64));
													v138 = and_r(v121, v137);
													v139 = bic_r(v121, v137);
													v140 = any(&v138);
													if v140 {
														v154 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v138, a5, 65536u64);
														v155 = bsl_w(v138, v154, v131);
														v156 = bsl_r(v138, splat(4u32 as u32), v132);
														(v159, v160) = (v155, v156);
														break 'b44;
													} else {
														(v159, v160) = (v131, v132);
														break 'b44;
													}
												}
												v161 = any(&v139);
												if v161 {
													v163 = fla((cx.fp as u64).wrapping_add(13072), 24);
													v164 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 24);
													v165 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v139, v164, 65536u64);
													v166 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
													v168 = bsl_w(v139, bsl_w(v139, { let w0 = l64(v165); let w1 = l64(v166); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v159);
													v169 = bsl_r(v139, splat(2u32 as u32), v160);
													(v143, v144) = (v168, v169);
													break 'b41;
												} else {
													(v143, v144) = (v159, v160);
													break 'b41;
												}
											} else {
												(v143, v144) = (v131, v132);
												break 'b41;
											}
										}
										v145 = ceq_r(v63, splat(4294967295u32 as u32));
										v148 = orr_r(v145, lt64(v143, v64));
										v149 = and_r(v86, v148);
										v150 = bsl_w(v149, v143, v64);
										v151 = bsl_r(v149, v144, v65);
										v152 = bsl_r(v149, v60, v63);
										(v103, v104, v105, v106, v107) = (v143, v144, v152, v150, v151);
										break 'b21;
									} else {
										(v103, v104, v105, v106, v107) = (v61, v62, v63, v64, v65);
										break 'b21;
									}
								}
								v108 = bic_r(v76, v52);
								v109 = any(&v108);
								if v109 {
									v173 = bsl_r(v108, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62, v63, v64, v65) = (v108, v173, v103, v104, v105, v106, v107);
									continue 'l9;
								} else {
									(v68, v69, v70) = (v106, v107, v105);
									break 'b14;
								}
							} else {
								(v68, v69, v70) = (v64, v65, v63);
								break 'b14;
							}
						} else {
							(v68, v69, v70) = (v64, v65, v63);
							break 'b14;
						}
					}
					if v55 {
						sta_u32(a6, v54, v69);
						(v179, v180, v181) = (v54, splat(0u32 as u32), v68);
						'l22: loop {
							'b32: {
								v182 = any(&v179);
								if v182 {
									v187 = clt_r(v180, v38);
									v190 = and_r(v187, clt_r(v180, splat(16u32 as u32)));
									v191 = and_r(v179, v190);
									v192 = any(&v191);
									if v192 {
										'b38: {
											v197 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v200 = orr_r(v197, ceq_r(v180, v70));
											v201 = and_r(v191, v200);
											v202 = bic_r(v191, v201);
											v203 = bic_r(v202, v52);
											v204 = any(&v203);
											if v204 {
												v207 = fla((cx.fp as u64).wrapping_add(11776), 24);
												v208 = (words1(v180)[first(&v203) & 15] as u32);
												ia3844869ea5d2404(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v203, a0, a3, v208, v207);
												v210 = fla((cx.fp as u64).wrapping_add(11784), 24);
												v211 = ld_u64(((cx.fp as u64).wrapping_add(11784)) as *const u8, iota(0), 24);
												v213 = lt64(splat64(1u64 as u64), v211);
												v214 = bic_r(v203, v213);
												v215 = bsl_w(v214, splat64(1u64 as u64), v211);
												v217 = bsl_w(v203, bsl_w(v203, { let w0 = l64(v181); let w1 = l64(v215); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v181);
												v220 = v217;
												break 'b38;
											} else {
												v220 = v181;
												break 'b38;
											}
										}
										v221 = bic_r(v191, v52);
										v222 = any(&v221);
										if v222 {
											v225 = bsl_r(v221, add_r(v180, splat(1u32 as u32)), v180);
											(v179, v180, v181) = (v221, v225, v220);
											continue 'l22;
										} else {
											v184 = v220;
											break 'b32;
										}
									} else {
										v184 = v181;
										break 'b32;
									}
								} else {
									v184 = v181;
									break 'b32;
								}
							}
							v185 = bsl_w(v54, v184, v53);
							v47 = v185;
							break 'b5;
						}
					} else {
						v47 = v53;
						break 'b5;
					}
				}
			} else {
				v47 = v53;
				break 'b5;
			}
		} else {
			v45 = ie0d27ae44be69368(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, a2, a3, a4, a5, v31);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i793f7625d79e2902(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
			v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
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
			v44 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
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

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a3b7707281ad26(cx: Cx) {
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
	i624747514f17d9b3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79f40be4f85b2722(cx: Cx) {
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
	i2632e405844a5d97(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a3f49b9df624ce5(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a82f8759dab2108(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7aa66382024be127(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v22: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(40u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = i2cbda99bcb87216a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = iaab388137433bcad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

