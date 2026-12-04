//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie24ba43fe7156cc6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(16u32) as u32), a28);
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
					ibe391e235b19dddc(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
					v161 = fla(cx.fp as u64 + 59904, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v140, 208);
					break 'b13;
				} else {
					ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v110);
					v165 = (cx.fp as u64 + 59904);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v165 as u64); 16], &v140, 208);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v140, 208);
			v170 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v170);
			v172 = id8a9d594e17f7689(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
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
											v243 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v225, v171, v242);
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
										v293 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v274, v171, v291, v178, v292, v292);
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
											v349 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v343, v171, v347, v178, v348);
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
													v455 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v449, v171, v453, v178, v454);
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
																						v586 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v573, v171, v583, v178, v584, v585);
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
															v664 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v656, v93, v663, v610, 0u32);
															v665 = lo::<1, 2>(v664);
															v666 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v667 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v656, v93, v666, v610, 1u32);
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
															v694 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v689, v171, v692, v178, v693);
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
																												v920 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v907, v171, v917, v178, v918, v919);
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
																											v1016 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1008, v171, v174, v176, v1014, v1015);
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

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2670eed63b61660(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ifbadbe4d322f29f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie272f84e00135f51(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v7 = (v6 == 4294967295u32);
		if v7 {
			v13 = splat(if v7 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v10 = ia9d0549b0bdbf0cc(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, v6);
			v11 = cge_r(a1, v10);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = ic82c1ff10a3192a4(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v6, a1);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 1])), v13);
			v23 = v20;
			break 'b6;
		} else {
			v23 = v13;
			break 'b6;
		}
	}
	v24 = v23;
	v25 = and_r(v0, v24);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, a1, splat(4294967295u32 as u32));
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie339a2ca64c90d1d(cx: Cx) {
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
	if6612081140fe805(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie33a5e6522d50fa4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: u32;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v216: R<1>;
	let mut v219: u32;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v231: R<2>;
	let mut v233: u64;
	let mut v235: R<1>;
	let mut v237: u32;
	let mut v244: u32;
	let mut v252: u32;
	v7 = k;
	v62 = (l64(a3)[first(&v7)] as u64);
	v64 = eq64(a3, splat64(v62 as u64));
	v65 = bic_r(v7, v64);
	v66 = any(&v65);
	if v66 {
		v68 = (cx.fp as u64 + 7936);
		v69 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v71 = (cx.fp as u64 + 40448);
		{ let f = [(v71 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v69 as u64) as *mut u8, 176); }
		{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v68 as u64) as *mut u8, 176); }
		v74 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
		v76 = ceq_r(v74, splat(4294967295u32 as u32));
		v77 = and_r(v7, v76);
		v78 = bic_r(v7, v77);
		v79 = any(&v78);
		if v79 {
			'b7: {
				v83 = (words1(v74)[first(&v78)] as u32);
				v84 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, a5, a3, v83);
				v86 = lda_u32(add64(a3, splat64(12u64 as u64)), v78);
				v91 = bsl_w(v78, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v74, v86), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v93 = lda_u32(add64(a3, splat64(16u64 as u64)), v78);
				v97 = bsl_w(v78, add64(splat64(a2 as u64), cat_w(mul_r(v74, v93), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v103 = mul64(cat_w(mul_r(v74, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v105 = bsl_w(v78, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v78, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v84), splat(16u32 as u32)), a28);
				v111 = lda_u32(a3, v78);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v78);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v78, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v78, v136);
			v138 = orr_r(v77, v137);
			v139 = bic_r(v78, v138);
			v140 = any(&v139);
			if v140 {
				v142 = fla(cx.fp as u64 + 23808, 176);
				cpy(at((cx.fp as u64 + 23808), iota(0), 176), [(v68 as u64); 16], &v139, 176);
				v145 = lda_u32(add64(v91, splat64(0u64 as u64)), v139);
				v146 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v139, v142, v145);
				v147 = lda_u64(v97, v139);
				v149 = add64(v146, v147);
				v151 = lda_u32(add64(v149, splat64(336u64 as u64)), v139);
				v153 = lda_u32(add64(v149, splat64(332u64 as u64)), v139);
				v155 = clt_r(v151, v153);
				v156 = bic_r(v139, v155);
				v159 = cge_r(v110, bsl_r(v156, v153, v151));
				v160 = and_r(v139, v159);
				v161 = orr_r(v138, v160);
				v162 = bic_r(v139, v161);
				v163 = any(&v162);
				if v163 {
					v166 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v162, v149, v110, splat(0u32 as u32));
					v168 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v162, v68, (lo::<1, 2>(v166)));
					v169 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v162, v149, v110, splat(1u32 as u32));
					v170 = lo::<1, 2>(v169);
					v171 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v162, v149, v110, splat(2u32 as u32));
					v172 = lo::<1, 2>(v171);
					v173 = fla(cx.fp as u64 + 20992, 32);
					zro(at((cx.fp as u64 + 20992), iota(0), 32), &v162, 32);
					{ let i = words1(iota(0)); stj_u32(v162, splat(1779033703u32 as u32), |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v176 = fla(cx.fp as u64 + 20996, 32);
					{ let i = words1(iota(0)); stj_u32(v162, splat(3144134277u32 as u32), |j| (((cx.fp as u64 + 20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v178 = fla(cx.fp as u64 + 21000, 32);
					{ let i = words1(iota(0)); stj_u32(v162, splat(1013904242u32 as u32), |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v180 = fla(cx.fp as u64 + 21004, 32);
					{ let i = words1(iota(0)); stj_u32(v162, splat(2773480762u32 as u32), |j| (((cx.fp as u64 + 21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v182 = fla(cx.fp as u64 + 21008, 32);
					{ let i = words1(iota(0)); stj_u32(v162, splat(1359893119u32 as u32), |j| (((cx.fp as u64 + 21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v184 = fla(cx.fp as u64 + 21012, 32);
					{ let i = words1(iota(0)); stj_u32(v162, splat(2600822924u32 as u32), |j| (((cx.fp as u64 + 21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v186 = fla(cx.fp as u64 + 21016, 32);
					{ let i = words1(iota(0)); stj_u32(v162, splat(528734635u32 as u32), |j| (((cx.fp as u64 + 21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v188 = fla(cx.fp as u64 + 21020, 32);
					{ let i = words1(iota(0)); stj_u32(v162, splat(1541459225u32 as u32), |j| (((cx.fp as u64 + 21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v192 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v172, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v195, v196) = (v162, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v197 = any(&v195);
							if v197 {
								v204 = clt_r(v196, v192);
								v205 = and_r(v195, v204);
								v206 = any(&v205);
								if v206 {
									v209 = (words1(v196)[first(&v205)] as u32);
									i9f5cd5a82d083f1e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v205, v173, v168, v170, v172, v209);
									v211 = bic_r(v205, v161);
									v212 = any(&v211);
									if v212 {
										v216 = bsl_r(v211, add_r(v196, splat(1u32 as u32)), v196);
										(v195, v196) = (v211, v216);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						v200 = lda_u32(add64(v91, splat64(12u64 as u64)), v162);
						v201 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v162, v68, v200);
						if v163 {
							v219 = 0u32;
							'l22: loop {
								'b26: {
									if v163 {
										v224 = 0u32;
										'l25: loop {
											v226 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v110));
											v231 = add64(v201, cat_w(add_r(add_r(v226, splat(4u32.wrapping_mul(v219) as u32)), splat(v224 as u32)), R([vdupq_n_u32(0); 1])));
											v233 = ((v219 as u64)).wrapping_mul(4u64);
											v235 = ld_u32(((cx.fp as u64 + 20992).wrapping_add((v233 as u64))) as *const u8, iota(0), 32);
											v237 = 24u32.wrapping_sub(8u32.wrapping_mul(v224));
											sta_u8(v231, v162, and_r(R(core::array::from_fn(|r| vshlq_u32(v235.0[r], vdupq_n_s32(-(((v237 as u32) % 32) as i32))))), splat(0xff)));
											if v163 {
												v244 = v224.wrapping_add(1u32);
												if v163 {
													if ((v244 < 4u32)) {
														v224 = v244;
														continue 'l25;
													} else {
														break 'b26;
													}
												} else {
													break 'b26;
												}
											} else {
												break 'b26;
											}
										}
									} else {
										break 'b26;
									}
								}
								if v163 {
									v252 = v219.wrapping_add(1u32);
									if v163 {
										if ((v252 < 8u32)) {
											v219 = v252;
											continue 'l22;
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
		ib68b3e6056ded704(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v62, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie36baadd6c9d9d7a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = if123c3cc96167612(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = i8627711412e7969a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = i615d6de9f5a33011(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie394d3296ae0ec7a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v154: u64;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 37376);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(16u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				v127 = lda_u32(add64(v81, splat64(32u64 as u64)), v123);
				v131 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v132 = and_r(v123, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add64(v75, splat64(8u64 as u64));
					v137 = lda_u32(v136, v132);
					v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, v137);
					v140 = lda_u64(add64(v81, splat64(0u64 as u64)), v132);
					v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, (lo::<1, 2>(v140)));
					v143 = (l64(v138)[first(&v132)] as u64);
					v144 = (l64(v142)[first(&v132)] as u64);
					ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v143, v144);
					v146 = lda_u32(v136, v132);
					v147 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, v146);
					v148 = (((v52 as u64)) as *const u64).read_unaligned();
					v149 = lda_u32(v136, v132);
					v150 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v148, v149);
					v152 = lda_u64(add64(v150, splat64(24u64 as u64)), v132);
					v153 = (l64(v147)[first(&v132)] as u64);
					v154 = (l64(v152)[first(&v132)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v153, v154);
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
		ifc51d74ad3d159d6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f1c01bdfb1c741(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v253: R<2>;
	let mut v257: u64;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u64;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v274: R<2>;
	let mut v278: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v295: u64;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v306: u64;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 100352);
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(16u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 208);
					v128 = fla(cx.fp as u64 + 26624, 208);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v129, v130, false);
					v132 = fla(cx.fp as u64 + 102912, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v124, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 83456, 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 40960, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						ie41ace405800b064(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						ie9601eca27612266(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v192 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v124);
					v196 = lda_u32(add64(v190, splat64(24u64 as u64)), v124);
					v198 = clt_r(v196, v194);
					v199 = bic_r(v124, v198);
					v200 = bsl_r(v199, splat(0u32 as u32), v194);
					v202 = clt_r(v95, v200);
					v203 = and_r(v124, v202);
					v204 = bic_r(v124, v202);
					v205 = any(&v203);
					if v205 {
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
						v208 = fla(cx.fp as u64 + 85504, 16);
						v209 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u64(v203, v209, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v211 = fla(cx.fp as u64 + 85512, 16);
						v212 = fla(cx.fp as u64 + 83480, 64);
						v213 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v213, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v215 = fla(cx.fp as u64 + 85516, 16);
						v216 = fla(cx.fp as u64 + 83500, 64);
						v217 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v217, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v219 = fla(cx.fp as u64 + 86016, 16);
						cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v203, 16);
						v221 = fla(cx.fp as u64 + 44544, 16);
						cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v203, 16);
						v223 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v224 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v225 = fla(cx.fp as u64 + 33296, 64);
						v226 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						v227 = fla(cx.fp as u64 + 33300, 64);
						v228 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
						v230 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						v232 = lda_u32(add64(v230, splat64(0u64 as u64)), v203);
						v233 = (((cx.fp as u64 + 33296).wrapping_add(first(&v203) as u64 * 64)) as *const u32).read_unaligned();
						i51a246463aa5d22e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v203, v221, v223, 24u32, v224, v233, v228, v232, v95);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v237 = any(&v204);
				if v237 {
					'b23: {
						v239 = fla(cx.fp as u64 + 54016, 472);
						v240 = (l64(v127)[first(&v204)] as u64);
						v242 = eq64(v127, splat64(v240 as u64));
						v243 = bic_r(v204, v242);
						v244 = (l64(v159)[first(&v204)] as u64);
						v246 = eq64(v159, splat64(v244 as u64));
						v247 = bic_r(v204, v246);
						v248 = orr_r(v243, v247);
						v249 = any(&v248);
						if v249 {
							i4ce3f84f7271cf49(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127, v159);
							v253 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240, v244);
							v257 = (cx.fp as u64 + 120320);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), [(v257 as u64); 16], &v204, 472);
							break 'b23;
						}
					}
					'b26: {
						v260 = fla(cx.fp as u64 + 45056, 280);
						v261 = (l64(v160)[first(&v204)] as u64);
						v263 = eq64(v160, splat64(v261 as u64));
						v264 = bic_r(v204, v263);
						v265 = (l64(v239)[first(&v204)] as u64);
						v267 = eq64(v239, splat64(v265 as u64));
						v268 = bic_r(v204, v267);
						v269 = orr_r(v264, v268);
						v270 = orr_r(v269, v247);
						v271 = any(&v270);
						if v271 {
							i5e27b1c11fa3d46e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v160, v239, v159);
							v274 = fla(cx.fp as u64 + 111104, 280);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v204, 280);
							break 'b26;
						} else {
							i98ce5c6c4580df03(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v261, v265, v244);
							v278 = (cx.fp as u64 + 111104);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v278 as u64); 16], &v204, 280);
							break 'b26;
						}
					}
					'b29: {
						v281 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v282 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v283 = fla(cx.fp as u64 + 37656, 104);
						v284 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v285 = fla(cx.fp as u64 + 37660, 104);
						v286 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
						v287 = fla(cx.fp as u64 + 69120, 216);
						v288 = any(&v243);
						if v288 {
							id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v291 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						} else {
							ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v295 = (cx.fp as u64 + 98816);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), [(v295 as u64); 16], &v204, 216);
							break 'b29;
						}
					}
					'b32: {
						v298 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
						v299 = fla(cx.fp as u64 + 76032, 216);
						if v288 {
							id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v302 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						} else {
							ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v306 = (cx.fp as u64 + 98816);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), [(v306 as u64); 16], &v204, 216);
							break 'b32;
						}
					}
					v310 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v311 = add_r(v298, v310);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v204, 64);
					v313 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v315 = lda_u32(add64(v313, splat64(4u64 as u64)), v204);
					v316 = mul_r(v311, v315);
					i7cd379087c5c0550(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v260, v281, 32u32, v282, v284, v286, v316, sub_r(v95, v200));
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
		i0ca0d5117b0fdedb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ch_projects`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie400200122a37830(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v54: u32;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v58: u32;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v83: R<1>;
	let mut v88: u32;
	let mut v89: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v192: u32;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v102: bool;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v183: u32;
	let mut v122: bool;
	let mut v118: bool;
	let mut v125: bool;
	let mut v128: bool;
	let mut v119: R<1>;
	let mut v178: bool;
	let mut v179: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v112: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v135: u32;
	let mut v139: u32;
	let mut v141: bool;
	let mut v144: bool;
	let mut v149: u32;
	let mut v153: u32;
	let mut v155: bool;
	let mut v158: bool;
	let mut v159: bool;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v167: bool;
	let mut v171: bool;
	let mut v174: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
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
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53, v54) = (v3, v19, v10, v14, 0u32);
			'l11: loop {
				'b19: {
					v58 = (((base_on(&v50, (a0.wrapping_add(((v51.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v59 = any(&v50);
					if v59 {
						if ((0u32 < v58)) {
							(v68, v69, v70, v71) = (v50, 0u32, v52, v53);
							'l20: loop {
								'b27: {
									v75 = v51.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69))));
									v78 = (((base_on(&v68, (a0.wrapping_add(((v75 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v78 != 1u32)) {
										(v96, v97) = (v70, v71);
										break 'b27;
									} else {
										v102 = any(&v68);
										if v102 {
											'b40: {
												if v102 {
													'b43: {
														v122 = (0u32 < v38);
														if v122 {
															v125 = if any(&v68) { true } else { v122 };
															v128 = v125;
															break 'b43;
														} else {
															v128 = v122;
															break 'b43;
														}
													}
													if v128 {
														(v106, v107, v108) = (v68, 0u32, false);
														'l48: loop {
															'b51: {
																v112 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v107))));
																v115 = (((base_on(&v106, (a0.wrapping_add(((v112 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v116 = (v115 == 2u32);
																if v116 {
																	v135 = (((base_on(&v106, (a0.wrapping_add(((v112.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v139 = (((base_on(&v106, (a0.wrapping_add(((v75.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v141 = if any(&v106) { ((v135 == v139)) } else { v116 };
																	v144 = v141;
																	break 'b51;
																} else {
																	v144 = v116;
																	break 'b51;
																}
															}
															'b54: {
																if v144 {
																	v149 = (((base_on(&v106, (a0.wrapping_add(((v112.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v153 = (((base_on(&v106, (a0.wrapping_add(((v75.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v155 = if any(&v106) { ((v149 == v153)) } else { v144 };
																	v158 = v155;
																	break 'b54;
																} else {
																	v158 = v144;
																	break 'b54;
																}
															}
															v159 = if any(&v106) { v158 } else { v108 };
															v160 = bic_r(v106, v70);
															v161 = any(&v160);
															if v161 {
																v164 = if any(&v160) { v107.wrapping_add(1u32) } else { v107 };
																if v161 {
																	'b61: {
																		v167 = (v164 < v38);
																		if v167 {
																			v171 = if any(&v160) { ((!v159)) } else { v167 };
																			v174 = v171;
																			break 'b61;
																		} else {
																			v174 = v167;
																			break 'b61;
																		}
																	}
																	if v174 {
																		(v106, v107, v108) = (v160, v164, v159);
																		continue 'l48;
																	} else {
																		v118 = v159;
																		break 'b40;
																	}
																} else {
																	v118 = v159;
																	break 'b40;
																}
															} else {
																v118 = v159;
																break 'b40;
															}
														}
													} else {
														v118 = false;
														break 'b40;
													}
												} else {
													v118 = false;
													break 'b40;
												}
											}
											v119 = bic_r(v68, v70);
											if ((!v118)) {
												v178 = if any(&v119) { true } else { v71 };
												v179 = orr_r(v70, v119);
												(v96, v97) = (v179, v178);
												break 'b27;
											} else {
												(v96, v97) = (v70, v71);
												break 'b27;
											}
										} else {
											(v96, v97) = (v70, v71);
											break 'b27;
										}
									}
								}
								v98 = bic_r(v68, v96);
								v99 = any(&v98);
								if v99 {
									v183 = if any(&v98) { v69.wrapping_add(1u32) } else { v69 };
									if v99 {
										if ((v183 < v58)) {
											(v68, v69, v70, v71) = (v98, v183, v96, v97);
											continue 'l20;
										} else {
											(v81, v82) = (v96, v97);
											break 'b19;
										}
									} else {
										(v81, v82) = (v96, v97);
										break 'b19;
									}
								} else {
									(v81, v82) = (v96, v97);
									break 'b19;
								}
							}
						} else {
							(v81, v82) = (v52, v53);
							break 'b19;
						}
					} else {
						(v81, v82) = (v52, v53);
						break 'b19;
					}
				}
				v83 = bic_r(v50, v81);
				v88 = if any(&v83) { v51.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) } else { v51 };
				v89 = any(&v83);
				if v89 {
					v192 = if any(&v83) { v54.wrapping_add(1u32) } else { v54 };
					if v89 {
						if ((v192 < v18)) {
							(v50, v51, v52, v53, v54) = (v83, v88, v81, v82, v192);
							continue 'l11;
						} else {
							(v61, v62) = (v81, v82);
							break 'b12;
						}
					} else {
						(v61, v62) = (v81, v82);
						break 'b12;
					}
				} else {
					(v61, v62) = (v81, v82);
					break 'b12;
				}
			}
		} else {
			(v61, v62) = (v10, v14);
			break 'b12;
		}
	}
	v63 = bic_r(v3, v61);
	return (if any(&v63) { false } else { v62 });
}

