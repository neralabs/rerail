//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a32e8a68507b54d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v165: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v257: bool;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v318: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: u32;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v375: bool;
	let mut v303: R<1>;
	let mut v347: u32;
	let mut v348: u32;
	let mut v349: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v418: bool;
	let mut v312: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v396: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v370: R<1>;
	let mut v406: R<1>;
	let mut v453: u32;
	let mut v454: u32;
	let mut v455: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v477: bool;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v625: bool;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v598: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v642: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v661: R<1>;
	let mut v662: R<2>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<2>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v692: u32;
	let mut v693: u32;
	let mut v694: bool;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v1092: u64;
	let mut v1094: u32;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v577: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v722: bool;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v1102: u64;
	let mut v583: u32;
	let mut v584: u32;
	let mut v585: u32;
	let mut v586: bool;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v594: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v1050: R<1>;
	let mut v591: R<1>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v770: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v780: R<1>;
	let mut v782: R<2>;
	let mut v783: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v800: bool;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v802: R<1>;
	let mut v1046: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v803: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v816: R<2>;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v855: R<1>;
	let mut v859: R<1>;
	let mut v861: R<1>;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v891: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v892: bool;
	let mut v969: bool;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v900: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v911: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1001: R<1>;
	let mut v1004: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v917: u32;
	let mut v918: u32;
	let mut v919: u32;
	let mut v920: bool;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v1013: R<1>;
	let mut v1014: u32;
	let mut v1015: u32;
	let mut v1016: bool;
	let mut v1017: R<1>;
	let mut v1020: R<1>;
	let mut v1037: R<1>;
	let mut v1039: R<2>;
	let mut v1040: R<1>;
	let mut v925: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v936: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1024: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: bool;
	let mut v937: bool;
	let mut v1034: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v945: R<1>;
	let mut v947: R<1>;
	let mut v953: R<1>;
	let mut v954: bool;
	let mut v957: R<1>;
	let mut v959: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			'b13: {
				v152 = fla(cx.fp as u64 + 19968, 208);
				v153 = fla(cx.fp as u64 + 26624, 208);
				v155 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
				v156 = bic_r(v140, v155);
				v157 = any(&v156);
				if v157 {
					i8c07052169919586(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
					v161 = fla(cx.fp as u64 + 59904, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 59904), &v140, 208);
					break 'b13;
				} else {
					ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v110);
					v165 = (cx.fp as u64 + 59904);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v165 as u64); 8], &v140, 208);
					break 'b13;
				}
			}
			cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v140, 208);
			v170 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v170);
			v172 = iddb39ac71a517c88(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
			v174 = (((v171.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
			v176 = (((v171.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
			v178 = (((v171.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v179 = v171.wrapping_add(504u64);
			v180 = (((v179 as u64)) as *const u32).read_unaligned();
			(v182, v183, v184) = (v140, splat(0u32 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v185 = any(&v182);
					if v185 {
						v188 = clt_r(v183, v172);
						v189 = and_r(v182, v188);
						v190 = any(&v189);
						if v190 {
							'b26: {
								v194 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v183));
								v197 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v189, v194), 1);
								v198 = add_r(v194, splat(4u32 as u32));
								v201 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v189, v198), 1);
								v202 = add_r(v194, splat(12u32 as u32));
								v205 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v189, v202), 1);
								v206 = ceq_r(v205, splat(0u32 as u32));
								v209 = and_r(v206, cgt_r(v201, splat(0u32 as u32)));
								v210 = and_r(v189, v209);
								v211 = any(&v210);
								if v211 {
									'b30: {
										v215 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v197));
										v218 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v210, v215), 1);
										v219 = add_r(v218, splat(20u32 as u32));
										v222 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v210, v219), 1);
										v223 = cne_r(v222, splat(0u32 as u32));
										v224 = v223;
										v225 = and_r(v210, v224);
										v226 = any(&v225);
										if v226 {
											v242 = (words1(v218)[first(&v225)] as u32);
											v243 = i2a0c3f557608b1c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v225, v171, v242);
											v244 = bsl_r(v225, splat(if v243 { u32::MAX } else { 0 }), v223);
											v247 = v244;
											break 'b30;
										} else {
											v247 = v223;
											break 'b30;
										}
									}
									v248 = bsl_r(v210, v247, splat(if false { u32::MAX } else { 0 }));
									v229 = v248;
									break 'b26;
								} else {
									v229 = splat(if false { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							v230 = add_r(v194, splat(8u32 as u32));
							v232 = add64(splat64(v171 as u64), cat_w(v230, R([vdupq_n_u32(0); 1])));
							v233 = v229;
							v234 = and_r(v189, v233);
							v235 = bic_r(v189, v233);
							v237 = bsl_r(v235, splat(0u32 as u32), bsl_r(v234, splat(1u32 as u32), v184));
							{ let i = words1(v230); stj_u32(v189, v237, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v239 = bic_r(v189, v139);
							v240 = any(&v239);
							if v240 {
								v251 = bsl_r(v239, add_r(v183, splat(1u32 as u32)), v183);
								(v182, v183, v184) = (v239, v251, v237);
								continue 'l14;
							} else {
								(v254, v255, v256) = (v140, splat(0u32 as u32), splat(v58 as u32));
								break 'b19;
							}
						} else {
							(v254, v255, v256) = (v140, splat(0u32 as u32), splat(v58 as u32));
							break 'b19;
						}
					} else {
						(v254, v255, v256) = (v140, splat(0u32 as u32), splat(v58 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b29: {
						v257 = any(&v254);
						if v257 {
							v260 = clt_r(v255, v172);
							v261 = and_r(v254, v260);
							v262 = any(&v261);
							if v262 {
								'b37: {
									v266 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v255));
									v267 = add_r(v266, splat(8u32 as u32));
									v269 = add64(splat64(v171 as u64), cat_w(v267, R([vdupq_n_u32(0); 1])));
									v270 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v261, v267), 1);
									v272 = cne_r(and_r(v270, splat(1u32 as u32)), splat(0u32 as u32));
									v273 = v272;
									v274 = and_r(v261, v273);
									v275 = any(&v274);
									if v275 {
										v280 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v274, v266), 1);
										v282 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v280));
										v285 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v274, v282), 1);
										v286 = add_r(v285, splat(8u32 as u32));
										v289 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v274, v286), 1);
										v290 = bsl_r(v274, v289, v256);
										v291 = (words1(v172)[first(&v274)] as u32);
										v292 = (words1(v290)[first(&v274)] as u32);
										v293 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v274, v171, v291, v178, v292, v292);
										v294 = bsl_r(v274, splat(if v293 { u32::MAX } else { 0 }), v272);
										(v297, v298) = (v294, v290);
										break 'b37;
									} else {
										(v297, v298) = (v272, v256);
										break 'b37;
									}
								}
								'b47: {
									v299 = v297;
									v300 = and_r(v261, v299);
									v301 = any(&v300);
									if v301 {
										v303 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v300, v267), 1);
										{ let i = words1(v267); stj_u32(v300, orr_r(v303, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v308 = bic_r(v261, v139);
								v309 = any(&v308);
								if v309 {
									v312 = bsl_r(v308, add_r(v255, splat(1u32 as u32)), v255);
									(v254, v255, v256) = (v308, v312, v298);
									continue 'l19;
								} else {
									(v315, v316, v317) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b29;
								}
							} else {
								(v315, v316, v317) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b29;
							}
						} else {
							(v315, v316, v317) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b29;
						}
					}
					'l29: loop {
						'b40: {
							v318 = any(&v315);
							if v318 {
								v321 = clt_r(v316, v172);
								v322 = and_r(v315, v321);
								v323 = any(&v322);
								if v323 {
									'b48: {
										v327 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v316));
										v328 = add_r(v327, splat(12u32 as u32));
										v331 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v322, v328), 1);
										v332 = ceq_r(v331, splat(0u32 as u32));
										v333 = v332;
										v334 = and_r(v322, v333);
										v335 = add_r(v327, splat(4u32 as u32));
										v338 = ld_u32(base_on(&v334, 0u64.wrapping_add((v171 as u64))), ix_on(v334, v335), 1);
										v341 = bsl_r(v322, and_r(v332, cgt_r(v338, splat(0u32 as u32))), v317);
										v342 = v341;
										v343 = and_r(v322, v342);
										v344 = any(&v343);
										if v344 {
											v347 = (words1(v172)[first(&v343)] as u32);
											v348 = (words1(v316)[first(&v343)] as u32);
											v349 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v343, v171, v347, v178, v348);
											v350 = bsl_r(v343, splat(if v349 { u32::MAX } else { 0 }), v341);
											v353 = v350;
											break 'b48;
										} else {
											v353 = v341;
											break 'b48;
										}
									}
									'b60: {
										v354 = v353;
										v355 = and_r(v322, v354);
										v356 = any(&v355);
										if v356 {
											v358 = add_r(v327, splat(8u32 as u32));
											v360 = add64(splat64(v171 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
											v361 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v355, v358), 1);
											{ let i = words1(v358); stj_u32(v355, orr_r(v361, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b60;
										} else {
											break 'b60;
										}
									}
									v366 = bic_r(v322, v139);
									v367 = any(&v366);
									if v367 {
										v370 = bsl_r(v366, add_r(v316, splat(1u32 as u32)), v316);
										(v315, v316, v317) = (v366, v370, v341);
										continue 'l29;
									} else {
										(v373, v374) = (v140, splat(0u32 as u32));
										break 'b40;
									}
								} else {
									(v373, v374) = (v140, splat(0u32 as u32));
									break 'b40;
								}
							} else {
								(v373, v374) = (v140, splat(0u32 as u32));
								break 'b40;
							}
						}
						'l40: loop {
							'b51: {
								v375 = any(&v373);
								if v375 {
									v378 = clt_r(v374, v172);
									v379 = and_r(v373, v378);
									v380 = any(&v379);
									if v380 {
										'b61: {
											v384 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v374));
											v385 = add_r(v384, splat(8u32 as u32));
											v388 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v379, v385), 1);
											v391 = cne_r(and_r(v388, splat(8u32 as u32)), splat(0u32 as u32));
											v392 = and_r(v379, v391);
											v393 = any(&v392);
											if v393 {
												v396 = add_r(v384, splat(12u32 as u32));
												{ let i = words1(v396); stj_u32(v392, splat(9u32 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b61;
											} else {
												break 'b61;
											}
										}
										v402 = bic_r(v379, v139);
										v403 = any(&v402);
										if v403 {
											v406 = bsl_r(v402, add_r(v374, splat(1u32 as u32)), v374);
											(v373, v374) = (v402, v406);
											continue 'l40;
										} else {
											(v409, v410, v411, v412, v413, v414, v415, v416, v417) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b51;
										}
									} else {
										(v409, v410, v411, v412, v413, v414, v415, v416, v417) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b51;
									}
								} else {
									(v409, v410, v411, v412, v413, v414, v415, v416, v417) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									break 'b51;
								}
							}
							'l51: loop {
								'b64: {
									v418 = any(&v409);
									if v418 {
										v427 = clt_r(v410, v172);
										v428 = and_r(v409, v427);
										v429 = any(&v428);
										if v429 {
											'b74: {
												v433 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v410));
												v436 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v428, v433), 1);
												v437 = add_r(v433, splat(4u32 as u32));
												v440 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v428, v437), 1);
												v441 = add_r(v433, splat(12u32 as u32));
												v444 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v428, v441), 1);
												v446 = cne_r(v444, splat(0u32 as u32));
												v447 = and_r(v428, v446);
												v448 = bic_r(v428, v447);
												v449 = bic_r(v448, v139);
												v450 = any(&v449);
												if v450 {
													v453 = (words1(v172)[first(&v449)] as u32);
													v454 = (words1(v410)[first(&v449)] as u32);
													v455 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v449, v171, v453, v178, v454);
													(v468, v469, v470, v471, v472, v473, v474, v475, v476) = (v449, splat(0u32 as u32), v411, v412, v413, v414, v415, v416, v417);
													'l73: loop {
														v477 = any(&v468);
														if v477 {
															v480 = clt_r(v469, v440);
															v481 = and_r(v468, v480);
															v482 = any(&v481);
															if v482 {
																'b93: {
																	v487 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), add_r(v436, v469)));
																	v490 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v481, v487), 1);
																	v491 = add_r(v490, splat(20u32 as u32));
																	v494 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v481, v491), 1);
																	v496 = ceq_r(v494, splat(0u32 as u32));
																	v497 = and_r(v481, v496);
																	v498 = bsl_r(v497, splat(0u32 as u32), v470);
																	v499 = bic_r(v481, v497);
																	v501 = ceq_r(v494, splat(2u32 as u32));
																	v502 = and_r(v499, v501);
																	v503 = bsl_r(v502, splat(3u32 as u32), v498);
																	v504 = orr_r(v497, v502);
																	v505 = bic_r(v499, v504);
																	v506 = add_r(v490, splat(16u32 as u32));
																	v509 = ld_u32(base_on(&v505, 0u64.wrapping_add((v171 as u64))), ix_on(v505, v506), 1);
																	v511 = ceq_r(v509, splat(4294967295u32 as u32));
																	v512 = and_r(v505, v511);
																	v513 = bic_r(v505, v511);
																	v515 = bsl_r(v513, splat(2u32 as u32), bsl_r(v512, splat(1u32 as u32), v471));
																	v516 = bsl_r(v505, v515, v503);
																	if v455 {
																		v520 = bsl_r(v481, ceq_r(v516, splat(3u32 as u32)), splat(if v455 { u32::MAX } else { 0 }));
																		v523 = v520;
																		break 'b93;
																	} else {
																		v523 = splat(if v455 { u32::MAX } else { 0 });
																		break 'b93;
																	}
																}
																'b104: {
																	v524 = v523;
																	v525 = and_r(v481, v524);
																	v526 = bic_r(v481, v525);
																	v527 = bic_r(v526, v139);
																	v528 = any(&v527);
																	if v528 {
																		'b111: {
																			v531 = ceq_r(v516, splat(0u32 as u32));
																			v532 = and_r(v527, v531);
																			v533 = bic_r(v527, v531);
																			v535 = bsl_r(v532, add_r(v472, splat(1u32 as u32)), v472);
																			v537 = ceq_r(v516, splat(1u32 as u32));
																			v538 = and_r(v533, v537);
																			v539 = bic_r(v533, v537);
																			v541 = bsl_r(v538, add_r(v473, splat(1u32 as u32)), v473);
																			v542 = ceq_r(v516, splat(2u32 as u32));
																			v543 = v542;
																			v544 = and_r(v539, v543);
																			v545 = bic_r(v539, v543);
																			v547 = bsl_r(v544, add_r(v474, splat(1u32 as u32)), v474);
																			v549 = bsl_r(v545, add_r(v475, splat(1u32 as u32)), v475);
																			v550 = and_r(v527, v543);
																			v551 = any(&v550);
																			if v551 {
																				'b118: {
																					v563 = add_r(add_r(v490, splat(48u32 as u32)), splat(4u32 as u32));
																					v566 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v550, v563), 1);
																					v567 = add_r(v490, splat(8u32 as u32));
																					v570 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v550, v567), 1);
																					v571 = ceq_r(v566, v570);
																					v572 = v571;
																					v573 = bic_r(v550, v572);
																					v574 = any(&v573);
																					if v574 {
																						v583 = (words1(v172)[first(&v573)] as u32);
																						v584 = (words1(v566)[first(&v573)] as u32);
																						v585 = (words1(v570)[first(&v573)] as u32);
																						v586 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v573, v171, v583, v178, v584, v585);
																						v587 = bsl_r(v573, splat(if v586 { u32::MAX } else { 0 }), v571);
																						v590 = v587;
																						break 'b118;
																					} else {
																						v590 = v571;
																						break 'b118;
																					}
																				}
																				v591 = bsl_r(v550, v590, v542);
																				v577 = v591;
																				break 'b111;
																			} else {
																				v577 = v542;
																				break 'b111;
																			}
																		}
																		v578 = v577;
																		v579 = and_r(v527, v578);
																		v581 = bsl_r(v579, add_r(v476, splat(1u32 as u32)), v476);
																		(v554, v555, v556, v557, v558) = (v535, v541, v547, v549, v581);
																		break 'b104;
																	} else {
																		(v554, v555, v556, v557, v558) = (v472, v473, v474, v475, v476);
																		break 'b104;
																	}
																}
																v559 = bic_r(v481, v139);
																v560 = any(&v559);
																if v560 {
																	v594 = bsl_r(v559, add_r(v469, splat(1u32 as u32)), v469);
																	(v468, v469, v470, v471, v472, v473, v474, v475, v476) = (v559, v594, v516, v515, v554, v555, v556, v557, v558);
																	continue 'l73;
																} else {
																	(v458, v459, v460, v461, v462, v463, v464) = (v516, v515, v554, v555, v556, v557, v558);
																	break 'b74;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464) = (v470, v471, v472, v473, v474, v475, v476);
																break 'b74;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464) = (v470, v471, v472, v473, v474, v475, v476);
															break 'b74;
														}
													}
												} else {
													(v458, v459, v460, v461, v462, v463, v464) = (v411, v412, v413, v414, v415, v416, v417);
													break 'b74;
												}
											}
											v465 = bic_r(v428, v139);
											v466 = any(&v465);
											if v466 {
												v598 = bsl_r(v465, add_r(v410, splat(1u32 as u32)), v410);
												(v409, v410, v411, v412, v413, v414, v415, v416, v417) = (v465, v598, v458, v459, v460, v461, v462, v463, v464);
												continue 'l51;
											} else {
												(v420, v421, v422, v423, v424) = (v460, v461, v462, v464, v463);
												break 'b64;
											}
										} else {
											(v420, v421, v422, v423, v424) = (v413, v414, v415, v417, v416);
											break 'b64;
										}
									} else {
										(v420, v421, v422, v423, v424) = (v413, v414, v415, v417, v416);
										break 'b64;
									}
								}
								if v141 {
									v602 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v420));
									v604 = add_r(v602, mul_r(splat(4u32 as u32), v421));
									v606 = add_r(v604, mul_r(splat(4u32 as u32), v422));
									(v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (v140, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v423, splat(0u32 as u32), splat(0u32 as u32));
									'l75: loop {
										'b86: {
											v625 = any(&v609);
											if v625 {
												v636 = clt_r(v610, v172);
												v637 = and_r(v609, v636);
												v638 = any(&v637);
												if v638 {
													'b94: {
														v642 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v610));
														v645 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v637, v642), 1);
														v646 = add_r(v642, splat(4u32 as u32));
														v649 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v637, v646), 1);
														v650 = add_r(v642, splat(12u32 as u32));
														v653 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v637, v650), 1);
														v655 = cne_r(v653, splat(0u32 as u32));
														v656 = and_r(v637, v655);
														v657 = any(&v656);
														if v657 {
															v661 = bsl_r(v656, add_r(v611, splat(1u32 as u32)), v611);
															v662 = fla(cx.fp as u64 + 20144, 208);
															v663 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v664 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v656, v93, v663, v610, 0u32);
															v665 = lo::<1, 2>(v664);
															v666 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v667 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v656, v93, v666, v610, 1u32);
															v668 = lo::<1, 2>(v667);
															v669 = ceq_r(v612, splat(0u32 as u32));
															v671 = orr_r(v669, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v665.0[r]), vreinterpretq_s32_u32(v613.0[r])))));
															v672 = ceq_r(v665, v613);
															v676 = orr_r(v671, and_r(v672, clt_r(v668, v614)));
															v677 = and_r(v656, v676);
															v678 = bsl_r(v677, v665, v613);
															v679 = bsl_r(v677, v668, v614);
															v680 = bsl_r(v677, v653, v612);
															(v683, v684, v685, v686, v687) = (v656, v661, v680, v678, v679);
															break 'b94;
														} else {
															(v683, v684, v685, v686, v687) = (v60, v611, v612, v613, v614);
															break 'b94;
														}
													}
													'b106: {
														v688 = bic_r(v637, v683);
														v689 = bic_r(v688, v139);
														v690 = any(&v689);
														if v690 {
															v692 = (words1(v172)[first(&v689)] as u32);
															v693 = (words1(v610)[first(&v689)] as u32);
															v694 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v689, v171, v692, v178, v693);
															(v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721) = (v689, splat(0u32 as u32), v615, v616, v617, v618, v619, v620, v621, v622, v623, v624);
															'l105: loop {
																v722 = any(&v710);
																if v722 {
																	v725 = clt_r(v711, v649);
																	v726 = and_r(v710, v725);
																	v727 = any(&v726);
																	if v727 {
																		'b123: {
																			v730 = add_r(v645, v711);
																			v732 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v730));
																			v735 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v726, v732), 1);
																			v736 = add_r(v735, splat(24u32 as u32));
																			v739 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v726, v736), 1);
																			v740 = add_r(v735, splat(48u32 as u32));
																			v741 = add_r(v735, splat(20u32 as u32));
																			v744 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v726, v741), 1);
																			v746 = ceq_r(v744, splat(0u32 as u32));
																			v747 = and_r(v726, v746);
																			v748 = bsl_r(v747, splat(0u32 as u32), v712);
																			v749 = bic_r(v726, v747);
																			v751 = ceq_r(v744, splat(2u32 as u32));
																			v752 = and_r(v749, v751);
																			v753 = bsl_r(v752, splat(3u32 as u32), v748);
																			v754 = orr_r(v747, v752);
																			v755 = bic_r(v749, v754);
																			v756 = add_r(v735, splat(16u32 as u32));
																			v759 = ld_u32(base_on(&v755, 0u64.wrapping_add((v171 as u64))), ix_on(v755, v756), 1);
																			v761 = ceq_r(v759, splat(4294967295u32 as u32));
																			v762 = and_r(v755, v761);
																			v763 = bic_r(v755, v761);
																			v765 = bsl_r(v763, splat(2u32 as u32), bsl_r(v762, splat(1u32 as u32), v713));
																			v766 = bsl_r(v755, v765, v753);
																			if v694 {
																				v770 = bsl_r(v726, ceq_r(v766, splat(3u32 as u32)), splat(if v694 { u32::MAX } else { 0 }));
																				v773 = v770;
																				break 'b123;
																			} else {
																				v773 = splat(if v694 { u32::MAX } else { 0 });
																				break 'b123;
																			}
																		}
																		'b127: {
																			v774 = v773;
																			v775 = and_r(v726, v774);
																			v776 = bic_r(v726, v775);
																			v777 = bic_r(v776, v139);
																			v778 = any(&v777);
																			if v778 {
																				v780 = add_r(v735, splat(8u32 as u32));
																				v782 = add64(splat64(v171 as u64), cat_w(v780, R([vdupq_n_u32(0); 1])));
																				v783 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v777, v780), 1);
																				(v797, v798, v799) = (v777, splat(0u32 as u32), splat(4294967295u32 as u32));
																				'l126: loop {
																					'b134: {
																						v800 = any(&v797);
																						if v800 {
																							v828 = clt_r(v798, splat(8u32 as u32));
																							v831 = and_r(v828, ceq_r(v799, splat(4294967295u32 as u32)));
																							v832 = and_r(v797, v831);
																							v833 = any(&v832);
																							if v833 {
																								v836 = cne_r(v783, splat(0u32 as u32));
																								v837 = v836;
																								v838 = and_r(v832, v837);
																								v841 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v798)));
																								v844 = ld_u32(base_on(&v838, 0u64.wrapping_add((v171 as u64))), ix_on(v838, v841), 1);
																								v847 = and_r(v836, ceq_r(v844, v783));
																								v848 = and_r(v832, v847);
																								v849 = bsl_r(v848, v798, v799);
																								v850 = bic_r(v832, v139);
																								v851 = any(&v850);
																								if v851 {
																									v855 = bsl_r(v850, add_r(v798, splat(1u32 as u32)), v798);
																									(v797, v798, v799) = (v850, v855, v849);
																									continue 'l126;
																								} else {
																									v802 = v849;
																									break 'b134;
																								}
																							} else {
																								v802 = v799;
																								break 'b134;
																							}
																						} else {
																							v802 = v799;
																							break 'b134;
																						}
																					}
																					'b139: {
																						v803 = add_r(v735, splat(44u32 as u32));
																						{ let i = words1(v803); stj_u32(v777, v802, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v807 = ceq_r(v802, splat(4294967295u32 as u32));
																						v808 = ceq_r(v766, splat(0u32 as u32));
																						v810 = and_r(v807, v808);
																						v811 = and_r(v777, v810);
																						v813 = bsl_r(v811, add_r(v714, splat(1u32 as u32)), v714);
																						v814 = add_r(v735, splat(28u32 as u32));
																						v816 = add64(splat64(v171 as u64), cat_w(v814, R([vdupq_n_u32(0); 1])));
																						v817 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v777, v814), 1);
																						v819 = cgt_r(v817, v715);
																						v820 = and_r(v777, v819);
																						v821 = ld_u32(base_on(&v820, 0u64.wrapping_add((v171 as u64))), ix_on(v820, v814), 1);
																						v822 = bsl_r(v820, v821, v715);
																						v823 = v808;
																						v824 = and_r(v777, v823);
																						v825 = bic_r(v777, v823);
																						v826 = any(&v824);
																						if v826 {
																							v859 = bsl_r(v824, add_r(v716, splat(1u32 as u32)), v716);
																							v861 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v716));
																							{ let i = words1(v861); stj_u32(v824, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v867 = v859;
																							break 'b139;
																						} else {
																							v867 = v716;
																							break 'b139;
																						}
																					}
																					'b144: {
																						v868 = any(&v825);
																						if v868 {
																							'b145: {
																								v871 = ceq_r(v766, splat(1u32 as u32));
																								v872 = and_r(v825, v871);
																								v873 = bic_r(v825, v871);
																								v874 = any(&v872);
																								if v874 {
																									v883 = bsl_r(v872, add_r(v717, splat(1u32 as u32)), v717);
																									v885 = add_r(v602, mul_r(splat(4u32 as u32), v717));
																									{ let i = words1(v885); stj_u32(v872, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v891 = v883;
																									break 'b145;
																								} else {
																									v891 = v717;
																									break 'b145;
																								}
																							}
																							v892 = any(&v873);
																							if v892 {
																								'b158: {
																									v894 = ceq_r(v766, splat(2u32 as u32));
																									v895 = v894;
																									v896 = and_r(v873, v895);
																									v897 = any(&v896);
																									if v897 {
																										'b163: {
																											v900 = add_r(v740, splat(4u32 as u32));
																											v903 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v896, v900), 1);
																											v904 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v896, v780), 1);
																											v905 = ceq_r(v903, v904);
																											v906 = v905;
																											v907 = bic_r(v896, v906);
																											v908 = any(&v907);
																											if v908 {
																												v917 = (words1(v172)[first(&v907)] as u32);
																												v918 = (words1(v903)[first(&v907)] as u32);
																												v919 = (words1(v904)[first(&v907)] as u32);
																												v920 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v907, v171, v917, v178, v918, v919);
																												v921 = bsl_r(v907, splat(if v920 { u32::MAX } else { 0 }), v905);
																												v924 = v921;
																												break 'b163;
																											} else {
																												v924 = v905;
																												break 'b163;
																											}
																										}
																										v925 = bsl_r(v896, v924, v894);
																										v911 = v925;
																										break 'b158;
																									} else {
																										v911 = v894;
																										break 'b158;
																									}
																								}
																								'b167: {
																									v912 = v911;
																									v913 = and_r(v873, v912);
																									v914 = bic_r(v873, v912);
																									v915 = any(&v913);
																									if v915 {
																										v928 = bsl_r(v913, add_r(v718, splat(1u32 as u32)), v718);
																										v930 = add_r(v604, mul_r(splat(4u32 as u32), v718));
																										{ let i = words1(v930); stj_u32(v913, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v936 = v928;
																										break 'b167;
																									} else {
																										v936 = v718;
																										break 'b167;
																									}
																								}
																								v937 = any(&v914);
																								if v937 {
																									'b174: {
																										v939 = and_r(v914, v895);
																										v940 = bic_r(v914, v895);
																										v941 = any(&v939);
																										if v941 {
																											v945 = bsl_r(v939, add_r(v719, splat(1u32 as u32)), v719);
																											v947 = add_r(v604, mul_r(splat(4u32 as u32), v719));
																											{ let i = words1(v947); stj_u32(v939, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v953 = v945;
																											break 'b174;
																										} else {
																											v953 = v719;
																											break 'b174;
																										}
																									}
																									v954 = any(&v940);
																									if v954 {
																										v957 = bsl_r(v940, add_r(v720, splat(1u32 as u32)), v720);
																										v959 = add_r(v606, mul_r(splat(4u32 as u32), v720));
																										{ let i = words1(v959); stj_u32(v940, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v877, v878, v879, v880) = (v891, v936, v953, v957);
																										break 'b144;
																									} else {
																										(v877, v878, v879, v880) = (v891, v936, v953, v720);
																										break 'b144;
																									}
																								} else {
																									(v877, v878, v879, v880) = (v891, v936, v719, v720);
																									break 'b144;
																								}
																							} else {
																								(v877, v878, v879, v880) = (v891, v718, v719, v720);
																								break 'b144;
																							}
																						} else {
																							(v877, v878, v879, v880) = (v717, v718, v719, v720);
																							break 'b144;
																						}
																					}
																					(v965, v966, v967, v968) = (v777, splat(0u32 as u32), v740, v721);
																					'l146: loop {
																						'b155: {
																							v969 = any(&v965);
																							if v969 {
																								v975 = clt_r(v966, v739);
																								v976 = and_r(v965, v975);
																								v977 = any(&v976);
																								if v977 {
																									'b166: {
																										v982 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v967), 1);
																										v983 = add_r(v967, splat(4u32 as u32));
																										v986 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v983), 1);
																										v987 = add_r(v967, splat(8u32 as u32));
																										v990 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v987), 1);
																										v991 = add_r(v967, splat(12u32 as u32));
																										v994 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v991), 1);
																										v995 = add_r(v967, splat(28u32 as u32));
																										v998 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v995), 1);
																										v999 = cne_r(v982, splat(5u32 as u32));
																										v1001 = and_r(v999, cne_r(v982, splat(7u32 as u32)));
																										v1004 = and_r(v1001, ceq_r(and_r(v994, splat(255u32 as u32)), splat(255u32 as u32)));
																										v1006 = and_r(v1004, cne_r(v998, splat(0u32 as u32)));
																										v1007 = v1006;
																										v1008 = and_r(v976, v1007);
																										v1009 = any(&v1008);
																										if v1009 {
																											v1013 = orr_r(v990, R(core::array::from_fn(|r| vshlq_u32(v998.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																											v1014 = (words1(v986)[first(&v1008)] as u32);
																											v1015 = (words1(v1013)[first(&v1008)] as u32);
																											v1016 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1008, v171, v174, v176, v1014, v1015);
																											v1017 = bsl_r(v1008, splat(if v1016 { u32::MAX } else { 0 }), v1006);
																											v1020 = v1017;
																											break 'b166;
																										} else {
																											v1020 = v1006;
																											break 'b166;
																										}
																									}
																									v1021 = v1020;
																									v1022 = and_r(v976, v1021);
																									v1024 = bsl_r(v1022, add_r(v968, splat(1u32 as u32)), v968);
																									v1029 = bsl_r(v976, add_r(v967, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v990)))), v967);
																									v1030 = bic_r(v976, v139);
																									v1031 = any(&v1030);
																									if v1031 {
																										v1034 = bsl_r(v1030, add_r(v966, splat(1u32 as u32)), v966);
																										(v965, v966, v967, v968) = (v1030, v1034, v1029, v1024);
																										continue 'l146;
																									} else {
																										(v971, v972) = (v1029, v1024);
																										break 'b155;
																									}
																								} else {
																									(v971, v972) = (v967, v968);
																									break 'b155;
																								}
																							} else {
																								(v971, v972) = (v967, v968);
																								break 'b155;
																							}
																						}
																						if v694 {
																							v1037 = add_r(v971, splat(12u32 as u32));
																							v1039 = add64(splat64(v171 as u64), cat_w(v1037, R([vdupq_n_u32(0); 1])));
																							v1040 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v777, v1037), 1);
																							{ let i = words1(v1037); stj_u32(v777, orr_r(v1040, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v786, v787, v788, v789, v790, v791, v792, v793) = (v813, v822, v867, v877, v878, v879, v880, v972);
																							break 'b127;
																						} else {
																							(v786, v787, v788, v789, v790, v791, v792, v793) = (v813, v822, v867, v877, v878, v879, v880, v972);
																							break 'b127;
																						}
																					}
																				}
																			} else {
																				(v786, v787, v788, v789, v790, v791, v792, v793) = (v714, v715, v716, v717, v718, v719, v720, v721);
																				break 'b127;
																			}
																		}
																		v794 = bic_r(v726, v139);
																		v795 = any(&v794);
																		if v795 {
																			v1046 = bsl_r(v794, add_r(v711, splat(1u32 as u32)), v711);
																			(v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721) = (v794, v1046, v766, v765, v786, v787, v788, v789, v790, v791, v792, v793);
																			continue 'l105;
																		} else {
																			(v697, v698, v699, v700, v701, v702, v703, v704, v705, v706) = (v766, v765, v786, v787, v788, v789, v790, v791, v792, v793);
																			break 'b106;
																		}
																	} else {
																		(v697, v698, v699, v700, v701, v702, v703, v704, v705, v706) = (v712, v713, v714, v715, v716, v717, v718, v719, v720, v721);
																		break 'b106;
																	}
																} else {
																	(v697, v698, v699, v700, v701, v702, v703, v704, v705, v706) = (v712, v713, v714, v715, v716, v717, v718, v719, v720, v721);
																	break 'b106;
																}
															}
														} else {
															(v697, v698, v699, v700, v701, v702, v703, v704, v705, v706) = (v615, v616, v617, v618, v619, v620, v621, v622, v623, v624);
															break 'b106;
														}
													}
													v707 = bic_r(v637, v139);
													v708 = any(&v707);
													if v708 {
														v1050 = bsl_r(v707, add_r(v610, splat(1u32 as u32)), v610);
														(v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (v707, v1050, v684, v685, v686, v687, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706);
														continue 'l75;
													} else {
														(v627, v628, v629, v630, v631, v632, v633) = (v706, v684, v700, v699, v685, v686, v687);
														break 'b86;
													}
												} else {
													(v627, v628, v629, v630, v631, v632, v633) = (v624, v611, v618, v617, v612, v613, v614);
													break 'b86;
												}
											} else {
												(v627, v628, v629, v630, v631, v632, v633) = (v624, v611, v618, v617, v612, v613, v614);
												break 'b86;
											}
										}
										if v141 {
											'b101: {
												(((v171.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v627)[last(&v140)] as u32));
												(((v171.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v628)[last(&v140)] as u32));
												(((v171.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v629)[last(&v140)] as u32));
												(((v171.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v140)] as u32));
												(((v179 as u64)) as *mut u32).write_unaligned(v180);
												(((v171.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v140)] as u32));
												(((v171.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v602)[last(&v140)] as u32));
												(((v171.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v140)] as u32));
												(((v171.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v604)[last(&v140)] as u32));
												(((v171.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v424)[last(&v140)] as u32));
												(((v171.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v606)[last(&v140)] as u32));
												(((v171.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v630)[last(&v140)] as u32));
												(((v171.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v423)[last(&v140)] as u32));
												v1079 = cne_r(v631, splat(0u32 as u32));
												v1080 = and_r(v140, v1079);
												v1081 = any(&v1080);
												if v1081 {
													(((v171.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v631)[last(&v1080)] as u32));
													(((v171.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v632)[last(&v1080)] as i32));
													(((v171.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v633)[last(&v1080)] as u32));
													break 'b101;
												} else {
													break 'b101;
												}
											}
											v1092 = v118.wrapping_add(408u64);
											v1094 = (((v171.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
											(((v1092 as u64)) as *mut u32).write_unaligned(v1094.wrapping_sub(320u32));
											v1098 = cne_r(v628, splat(0u32 as u32));
											v1099 = and_r(v140, v1098);
											v1100 = any(&v1099);
											if v1100 {
												v1102 = v118.wrapping_add(360u64);
												(((v1102 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v631))[last(&v1099)] as u32));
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
	}
}

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a42af67d5394dd5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v79: R<1>;
	let mut v86: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v103: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v23 = (l64(a3)[first(&v2)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v31 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
			v32 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v31, 64u32);
			v34 = ceq_r(v32, splat(4294967295u32 as u32));
			v35 = and_r(v2, v34);
			v36 = bic_r(v2, v35);
			v37 = any(&v36);
			if v37 {
				v43 = fla(cx.fp as u64 + 2304, 4);
				{ let i = words1(iota(0)); stj_u32(v36, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = v36;
				'l6: loop {
					'b11: {
						v48 = any(&v47);
						if v48 {
							v63 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
							v65 = clt_r(v63, splat(v31 as u32));
							v66 = and_r(v47, v65);
							v67 = any(&v66);
							if v67 {
								v70 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
								v71 = add_r(v32, v70);
								{ let i = words1(v71); stj_u64(v66, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v75 = bic_r(v66, v35);
								v76 = any(&v75);
								if v76 {
									v79 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
									{ let i = words1(iota(0)); stj_u32(v75, add_r(v79, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v47 = v75;
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b16: {
						v50 = add_r(v32, splat(0u32 as u32));
						{ let i = words1(v50); stj_u32(v36, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v54 = add_r(v32, splat(208u32 as u32));
						{ let i = words1(v54); stj_u32(v36, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v60 = add64(add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
						v61 = (a5 == 4294967295u32);
						if v61 {
							v86 = 0u32;
							break 'b16;
						} else {
							v86 = a5;
							break 'b16;
						}
					}
					'b19: {
						{ let i = words1(v32); stj_u16(v36, splat(((v86 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v89 = add_r(v32, splat(32u32 as u32));
						v91 = add64(splat64(a0 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
						if v61 {
							v95 = 0u32;
							break 'b19;
						} else {
							v95 = 1u32;
							break 'b19;
						}
					}
					{ let i = words1(v89); stj_u32(v36, splat(v95 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v97 = add_r(v32, splat(40u32 as u32));
					v98 = add_r(v32, splat(256u32 as u32));
					v99 = i4c72cdd3d56186bc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a6);
					i689d2ba68c9be5fa(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v97, v98, a3, a4, v99);
					zrob((cx.fp as u64 + 2304), &v36, 4);
					{ let i = words1(iota(0)); stj_u32(v36, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v103 = add_r(v32, splat(72u32 as u32));
					i689d2ba68c9be5fa(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v103, add_r(v98, splat(a4.wrapping_mul(776u32) as u32)), v43, 1u32, 6u32);
					v107 = bsl_r(v36, v32, splat(4294967295u32 as u32));
					v41 = v107;
					break 'b5;
				}
			} else {
				v41 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v39 = ibe9e59d305d95bfe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, a1, a2, v23, a4, a5, a6);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a4317e12ac9d68c(cx: Cx) {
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
	i54ef2a03c712933c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a4883a4a3857ca0(cx: Cx) {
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
	i382011145fb59c51(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_add_shared`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a4fa1c6fd5ae66b(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v11: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v41: R<1>;
	let mut v43: u64;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v118: R<2>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<2>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<2>;
	let mut v98: i64;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	v11 = k;
	v27 = a1;
	v28 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<1, 2>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i0c65ac2b37d720bb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<1, 2>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words1(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<1, 2>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `semi_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a6d935c41b8e7f5(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: bool, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u32;
	let mut v63: i32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v79: u32;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v103: R<1>;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v140: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (l64(a0)[first(&v0)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = (l64(a4)[first(&v0)] as u64);
		v25 = eq64(a4, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b8: {
				v30 = (cx.fp as u64 + 6656);
				v31 = (cx.fp as u64 + 9984);
				core::ptr::write_bytes((v31 as u64) as *mut u8, 0, 8);
				v33 = (((a1 as u64)) as *const u64).read_unaligned();
				(((v31 as u64)) as *mut u32).write_unaligned(((v33 as u32)));
				v36 = (cx.fp as u64 + 9988);
				v38 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
				v41 = (cx.fp as u64 + 10240);
				{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v41 as u64) as *mut u8, 8); }
				v43 = (cx.fp as u64 + 6912);
				{ let f = [(v41 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v43 as u64) as *mut u8, 8); }
				{ let f = [(v43 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
				v46 = (cx.fp as u64 + 7168);
				core::ptr::write_bytes((v31 as u64) as *mut u8, 0, 8);
				v49 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v31 as u64)) as *mut u32).write_unaligned(((v49 as u32)));
				v53 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v36 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
				{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v41 as u64) as *mut u8, 8); }
				v57 = (cx.fp as u64 + 7424);
				{ let f = [(v41 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v57 as u64) as *mut u8, 8); }
				{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v46 as u64) as *mut u8, 8); }
				v61 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v63 = (((v61 != 0u32)) as i32);
				v64 = (((v30 as u64)) as *const u32).read_unaligned();
				v65 = idc8379d0c001cb8b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v64 as u32), a3);
				v66 = (cx.fp as u64 + 6660);
				v67 = (((v66 as u64)) as *const u32).read_unaligned();
				v68 = idc8379d0c001cb8b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v67 as u32), a3);
				v71 = and_r(v65, ceq_r(v68, R([vdupq_n_u32(0); 1])));
				v72 = and_r(v0, v71);
				v73 = any(&v72);
				if v73 {
					'b9: {
						v79 = (((v30 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v72, splat(v79 as u32));
						v81 = (!a2);
						if v81 {
							v103 = splat(if v81 { u32::MAX } else { 0 });
							break 'b9;
						} else {
							v90 = (((v46 as u64)) as *const u32).read_unaligned();
							v92 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v93 = (((v30 as u64)) as *const u32).read_unaligned();
							v95 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v96 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v72, a0, splat(v93 as u32), a3, splat(v95 as u32));
							v97 = ie1641a4a690cfff2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v72, a0, v90, v92, v96);
							v101 = bsl_r(v72, cne_r(and_r(cne_r(v97, splat(4294967295u32 as u32)), splat(1)), splat(v63 as u32)), splat(if v81 { u32::MAX } else { 0 }));
							v103 = v101;
							break 'b9;
						}
					}
					v104 = v103;
					v105 = bic_r(v72, v104);
					v106 = bsl_r(v105, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
					(v84, v85) = (v72, v106);
					break 'b8;
				} else {
					(v84, v85) = (v6, splat(v16 as u32));
					break 'b8;
				}
			}
			v86 = bic_r(v0, v84);
			v87 = any(&v86);
			if v87 {
				'b16: {
					v108 = ceq_r(v65, R([vdupq_n_u32(0); 1]));
					v110 = and_r(v68, v108);
					v111 = and_r(v86, v110);
					v112 = any(&v111);
					if v112 {
						'b17: {
							v115 = (((v66 as u64)) as *const u32).read_unaligned();
							sta_u32(a4, v111, splat(v115 as u32));
							v117 = (!a2);
							if v117 {
								v140 = splat(if v117 { u32::MAX } else { 0 });
								break 'b17;
							} else {
								v126 = (cx.fp as u64 + 7172);
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								v129 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v130 = (((v66 as u64)) as *const u32).read_unaligned();
								v132 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v133 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v111, a0, splat(v130 as u32), a3, splat(v132 as u32));
								v134 = ie1641a4a690cfff2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v111, a0, v127, v129, v133);
								v138 = bsl_r(v111, cne_r(and_r(cne_r(v134, splat(4294967295u32 as u32)), splat(1)), splat(v63 as u32)), splat(if v117 { u32::MAX } else { 0 }));
								v140 = v138;
								break 'b17;
							}
						}
						v141 = v140;
						v142 = bic_r(v111, v141);
						v144 = bsl_r(v111, bsl_r(v142, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v85);
						v145 = orr_r(v84, v111);
						(v120, v121) = (v145, v144);
						break 'b16;
					} else {
						(v120, v121) = (v84, v85);
						break 'b16;
					}
				}
				v122 = bic_r(v86, v120);
				v123 = any(&v122);
				if v123 {
					v149 = orr_r(v108, splat(if ((!a2)) { u32::MAX } else { 0 }));
					v150 = and_r(v122, v149);
					v151 = bsl_r(v150, splat((0i64 as i32) as u32), v121);
					v152 = orr_r(v120, v150);
					v153 = bic_r(v122, v152);
					v154 = any(&v153);
					if v154 {
						v157 = (((v66 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v153, splat(v157 as u32));
						v159 = (((v66 as u64)) as *const u32).read_unaligned();
						v161 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v162 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v153, a0, splat(v159 as u32), a3, splat(v161 as u32));
						v163 = (((v46 as u64)) as *const u32).read_unaligned();
						v164 = a1.wrapping_add(44u64);
						v165 = (((v164 as u64)) as *const u32).read_unaligned();
						v166 = ie1641a4a690cfff2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v153, a0, v163, v165, v162);
						v168 = and_r(cne_r(v166, splat(4294967295u32 as u32)), splat(1));
						v169 = (cx.fp as u64 + 7172);
						v170 = (((v169 as u64)) as *const u32).read_unaligned();
						v171 = (((v164 as u64)) as *const u32).read_unaligned();
						v172 = ie1641a4a690cfff2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v153, a0, v170, v171, v162);
						v174 = and_r(cne_r(v172, splat(4294967295u32 as u32)), splat(1));
						v176 = ceq_r(v174, v168);
						v177 = and_r(v153, v176);
						v178 = bsl_r(v177, splat((0i64 as i32) as u32), v151);
						v179 = orr_r(v152, v177);
						v180 = bic_r(v153, v179);
						v182 = cne_r(v174, splat(v63 as u32));
						v183 = bic_r(v180, v182);
						v185 = bsl_r(v180, bsl_r(v183, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v178);
						v77 = v185;
						break 'b5;
					} else {
						v77 = v151;
						break 'b5;
					}
				} else {
					v77 = v121;
					break 'b5;
				}
			} else {
				v77 = v85;
				break 'b5;
			}
		} else {
			v75 = i64e8e54a8b9642f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v19, a1, a2, a3, v23);
			v77 = v75;
			break 'b5;
		}
	}
	return v77;
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aa8135b45d5cabe(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6adc3ba4ddb672a6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(splat64(a0 as u64), a1);
		v17 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b1881f57f397aa4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v23: bool;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v87: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v145: R<2>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v159: bool;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v188: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v161: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v184: R<1>;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v23 = false;
		v24 = (l64(a0)[first(&v8)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
			v31 = add64(v30, splat64(432u64 as u64));
			v33 = lda_u32(add64(v31, splat64(24u64 as u64)), v8);
			(v39, v40, v41, v42, v43) = (v8, splat(0u32 as u32), splat(v13 as u32), v11, splat(if v23 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v52 = clt_r(v40, v33);
						v53 = and_r(v39, v52);
						v54 = any(&v53);
						if v54 {
							v58 = add_r(splat(64u32 as u32), mul_r(v40, splat(16u32 as u32)));
							v62 = lda_u32(add64(v31, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
							v67 = lda_u64(add64(v30, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v40)), R([vdupq_n_u32(0); 1]))), v53);
							v70 = lda_u32(add64(v31, cat_w(v58, R([vdupq_n_u32(0); 1]))), v53);
							v72 = cne_r(and_r(v70, splat(16u32 as u32)), splat(0u32 as u32));
							v73 = v72;
							v74 = and_r(v53, v73);
							v75 = add64(a0, splat64(300u64 as u64));
							v76 = lda_u32(v75, v74);
							v78 = and_r(v72, ceq_r(v62, v76));
							v80 = and_r(v78, ne64(v67, splat64(0u64 as u64)));
							(v83, v84, v85, v86) = (v53, splat(0u32 as u32), v80, v41);
							'l10: loop {
								'b15: {
									v87 = any(&v83);
									if v87 {
										v101 = and_r(clt_r(v84, v62), v85);
										v102 = and_r(v83, v101);
										v103 = any(&v102);
										if v103 {
											v110 = lda_u8(add64(v31, cat_w(add_r(add_r(v58, splat(8u32 as u32)), v84), R([vdupq_n_u32(0); 1]))), v102);
											v111 = v110;
											v113 = lda_u64(add64(a0, splat64(280u64 as u64)), v102);
											v119 = bsl_r(v102, and_r((lo::<1, 2>(shrv64(v113, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v84), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v86);
											v121 = bsl_r(v102, ceq_r(v111, v119), v85);
											v122 = bic_r(v102, v42);
											v123 = any(&v122);
											if v123 {
												v127 = bsl_r(v122, add_r(v84, splat(1u32 as u32)), v84);
												(v83, v84, v85, v86) = (v122, v127, v121, v119);
												continue 'l10;
											} else {
												(v89, v90) = (v121, v119);
												break 'b15;
											}
										} else {
											(v89, v90) = (v85, v86);
											break 'b15;
										}
									} else {
										(v89, v90) = (v85, v86);
										break 'b15;
									}
								}
								'b22: {
									v91 = bic_r(v53, v42);
									v93 = ceq_r(v89, R([vdupq_n_u32(0); 1]));
									v94 = and_r(v91, v93);
									v95 = bic_r(v91, v94);
									v96 = bic_r(v95, v42);
									v97 = any(&v96);
									if v97 {
										'b24: {
											v130 = id2bab7702f50fc95(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, a0, 0u32);
											v131 = lda_u32(v75, v96);
											v133 = cgt_r(v131, splat(1u32 as u32));
											v134 = and_r(v96, v133);
											v135 = any(&v134);
											if v135 {
												(v156, v157, v158) = (v134, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v159 = any(&v156);
														if v159 {
															v167 = lda_u32(v75, v156);
															v169 = clt_r(v157, v167);
															v170 = and_r(v156, v169);
															v171 = any(&v170);
															if v171 {
																v174 = (words1(v157)[first(&v170)] as u32);
																v175 = id2bab7702f50fc95(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, a0, v174);
																v177 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, 0u64, 0u32, v158, v175);
																v178 = bsl_w(v170, v177, v158);
																v179 = bic_r(v170, v42);
																v180 = any(&v179);
																if v180 {
																	v184 = bsl_r(v179, add_r(v157, splat(1u32 as u32)), v157);
																	(v156, v157, v158) = (v179, v184, v178);
																	continue 'l23;
																} else {
																	v161 = v178;
																	break 'b31;
																}
															} else {
																v161 = v158;
																break 'b31;
															}
														} else {
															v161 = v158;
															break 'b31;
														}
													}
													v162 = bic_r(v134, v42);
													v163 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v162, 0u64, 0u32, v161, 24301u64);
													v165 = bsl_w(v162, v163, v130);
													v145 = v165;
													break 'b24;
												}
											} else {
												v145 = v130;
												break 'b24;
											}
										}
										v146 = lo::<1, 2>(v67);
										v148 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, 0u64, 0u32, v145);
										v149 = iab0f1f6d5e633563(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, v30, v146, v148);
										v151 = ceq_r(v149, splat(0u32 as u32));
										v152 = and_r(v96, v151);
										v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v43);
										v154 = orr_r(v42, v152);
										(v138, v139) = (v154, v153);
										break 'b22;
									} else {
										(v138, v139) = (v42, v43);
										break 'b22;
									}
								}
								v140 = bic_r(v53, v138);
								v141 = any(&v140);
								if v141 {
									v188 = bsl_r(v140, add_r(v40, splat(1u32 as u32)), v40);
									(v39, v40, v41, v42, v43) = (v140, v188, v90, v138, v139);
									continue 'l3;
								} else {
									(v46, v47) = (v138, v139);
									break 'b9;
								}
							}
						} else {
							(v46, v47) = (v42, v43);
							break 'b9;
						}
					} else {
						(v46, v47) = (v42, v43);
						break 'b9;
					}
				}
				v48 = bic_r(v8, v46);
				v49 = bsl_r(v48, splat(if true { u32::MAX } else { 0 }), v47);
				v37 = v49;
				break 'b4;
			}
		} else {
			v35 = ibb26e763e2f50d56(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1);
			v37 = v35;
			break 'b4;
		}
	}
	return v37;
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b2e420e5c8e8d79(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v173: R<1>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111)] as u64);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = ib7de8bd69437fa24(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words1(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words1(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136)] as u64);
										v160 = (l64(v129)[first(&v136)] as u64);
										v161 = (l64(v84)[first(&v136)] as u64);
										v162 = (l64(v85)[first(&v136)] as u64);
										v163 = ic43c9abeb683e65e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words1(v168)[first(&v120)] as u32);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			if v61 {
				i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b2febcb4fe89c1c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		iec341529f74387f2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

