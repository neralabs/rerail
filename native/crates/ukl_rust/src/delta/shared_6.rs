//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i0bc123ae0db67ca4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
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
	let mut v121: R<2>;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v149: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v150: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v161: R<4>;
	let mut v165: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v257: bool;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v318: bool;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u32;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v375: bool;
	let mut v303: R<2>;
	let mut v347: u32;
	let mut v348: u32;
	let mut v349: bool;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v418: bool;
	let mut v312: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v396: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v370: R<2>;
	let mut v406: R<2>;
	let mut v453: u32;
	let mut v454: u32;
	let mut v455: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v477: bool;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v625: bool;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v598: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v642: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v653: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v661: R<2>;
	let mut v662: R<4>;
	let mut v663: R<2>;
	let mut v664: R<4>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<4>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v692: u32;
	let mut v693: u32;
	let mut v694: bool;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v1092: u64;
	let mut v1094: u32;
	let mut v1098: R<2>;
	let mut v1099: R<2>;
	let mut v1100: bool;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v577: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v722: bool;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v1102: u64;
	let mut v583: u32;
	let mut v584: u32;
	let mut v585: u32;
	let mut v586: bool;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v594: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: bool;
	let mut v1050: R<2>;
	let mut v591: R<2>;
	let mut v730: R<2>;
	let mut v732: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v744: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v770: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v780: R<2>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v800: bool;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v802: R<2>;
	let mut v1046: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v803: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<4>;
	let mut v817: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v855: R<2>;
	let mut v859: R<2>;
	let mut v861: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v885: R<2>;
	let mut v891: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v892: bool;
	let mut v969: bool;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v900: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v911: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1001: R<2>;
	let mut v1004: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: bool;
	let mut v917: u32;
	let mut v918: u32;
	let mut v919: u32;
	let mut v920: bool;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v1013: R<2>;
	let mut v1014: u32;
	let mut v1015: u32;
	let mut v1016: bool;
	let mut v1017: R<2>;
	let mut v1020: R<2>;
	let mut v1037: R<2>;
	let mut v1039: R<4>;
	let mut v1040: R<2>;
	let mut v925: R<2>;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v936: R<2>;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1024: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: bool;
	let mut v937: bool;
	let mut v1034: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v945: R<2>;
	let mut v947: R<2>;
	let mut v953: R<2>;
	let mut v954: bool;
	let mut v957: R<2>;
	let mut v959: R<2>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 2]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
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
					i143301b178990149(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
					v161 = fla(cx.fp as u64 + 59904, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v140, 208);
					break 'b13;
				} else {
					ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v110);
					v165 = (cx.fp as u64 + 59904);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v165 as u64); 8], &v140, 208);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v140, 208);
			v170 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v170);
			v172 = ie3a1eb750193272e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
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
											v242 = (words2(v218)[first(&v225)] as u32);
											v243 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v225, v171, v242);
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
							v232 = add64(splat64(v171 as u64), cat_w(v230, R([vdupq_n_u32(0); 2])));
							v233 = v229;
							v234 = and_r(v189, v233);
							v235 = bic_r(v189, v233);
							v237 = bsl_r(v235, splat(0u32 as u32), bsl_r(v234, splat(1u32 as u32), v184));
							{ let i = words2(v230); stj_u32(v189, v237, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									v269 = add64(splat64(v171 as u64), cat_w(v267, R([vdupq_n_u32(0); 2])));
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
										v291 = (words2(v172)[first(&v274)] as u32);
										v292 = (words2(v290)[first(&v274)] as u32);
										v293 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v274, v171, v291, v178, v292, v292);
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
										{ let i = words2(v267); stj_u32(v300, orr_r(v303, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v347 = (words2(v172)[first(&v343)] as u32);
											v348 = (words2(v316)[first(&v343)] as u32);
											v349 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v343, v171, v347, v178, v348);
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
											v360 = add64(splat64(v171 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
											v361 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v355, v358), 1);
											{ let i = words2(v358); stj_u32(v355, orr_r(v361, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												{ let i = words2(v396); stj_u32(v392, splat(9u32 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v453 = (words2(v172)[first(&v449)] as u32);
													v454 = (words2(v410)[first(&v449)] as u32);
													v455 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v449, v171, v453, v178, v454);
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
																						v583 = (words2(v172)[first(&v573)] as u32);
																						v584 = (words2(v566)[first(&v573)] as u32);
																						v585 = (words2(v570)[first(&v573)] as u32);
																						v586 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v573, v171, v583, v178, v584, v585);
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
															v664 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v656, v93, v663, v610, 0u32);
															v665 = lo::<2, 4>(v664);
															v666 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v667 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v656, v93, v666, v610, 1u32);
															v668 = lo::<2, 4>(v667);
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
															v692 = (words2(v172)[first(&v689)] as u32);
															v693 = (words2(v610)[first(&v689)] as u32);
															v694 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v689, v171, v692, v178, v693);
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
																				v782 = add64(splat64(v171 as u64), cat_w(v780, R([vdupq_n_u32(0); 2])));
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
																						{ let i = words2(v803); stj_u32(v777, v802, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v807 = ceq_r(v802, splat(4294967295u32 as u32));
																						v808 = ceq_r(v766, splat(0u32 as u32));
																						v810 = and_r(v807, v808);
																						v811 = and_r(v777, v810);
																						v813 = bsl_r(v811, add_r(v714, splat(1u32 as u32)), v714);
																						v814 = add_r(v735, splat(28u32 as u32));
																						v816 = add64(splat64(v171 as u64), cat_w(v814, R([vdupq_n_u32(0); 2])));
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
																							{ let i = words2(v861); stj_u32(v824, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									{ let i = words2(v885); stj_u32(v872, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												v917 = (words2(v172)[first(&v907)] as u32);
																												v918 = (words2(v903)[first(&v907)] as u32);
																												v919 = (words2(v904)[first(&v907)] as u32);
																												v920 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v907, v171, v917, v178, v918, v919);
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
																										{ let i = words2(v930); stj_u32(v913, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																											{ let i = words2(v947); stj_u32(v939, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																										{ let i = words2(v959); stj_u32(v940, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																											v1014 = (words2(v986)[first(&v1008)] as u32);
																											v1015 = (words2(v1013)[first(&v1008)] as u32);
																											v1016 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1008, v171, v174, v176, v1014, v1015);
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
																							v1039 = add64(splat64(v171 as u64), cat_w(v1037, R([vdupq_n_u32(0); 2])));
																							v1040 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v777, v1037), 1);
																							{ let i = words2(v1037); stj_u32(v777, orr_r(v1040, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												(((v171.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v627)[last(&v140)] as u32));
												(((v171.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v628)[last(&v140)] as u32));
												(((v171.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v629)[last(&v140)] as u32));
												(((v171.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v140)] as u32));
												(((v179 as u64)) as *mut u32).write_unaligned(v180);
												(((v171.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v140)] as u32));
												(((v171.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v602)[last(&v140)] as u32));
												(((v171.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v422)[last(&v140)] as u32));
												(((v171.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v604)[last(&v140)] as u32));
												(((v171.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v424)[last(&v140)] as u32));
												(((v171.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v606)[last(&v140)] as u32));
												(((v171.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v630)[last(&v140)] as u32));
												(((v171.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v423)[last(&v140)] as u32));
												v1079 = cne_r(v631, splat(0u32 as u32));
												v1080 = and_r(v140, v1079);
												v1081 = any(&v1080);
												if v1081 {
													(((v171.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v631)[last(&v1080)] as u32));
													(((v171.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v632)[last(&v1080)] as i32));
													(((v171.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v633)[last(&v1080)] as u32));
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
												(((v1102 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v631))[last(&v1099)] as u32));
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

/// `enc_region`, called.
pub(super) unsafe fn i0bc5040a13468cb9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `src_get`, called.
pub(super) unsafe fn i0bcb29eb17f3c6ae(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v15 = add64(a0, splat64(176u64 as u64));
				v16 = lda_u64(v15, v1);
				v18 = ne64(v16, splat64(0u64 as u64));
				v19 = and_r(v1, v18);
				v20 = any(&v19);
				if v20 {
					v26 = lda_u64(v15, v19);
					v27 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, v26, a1, a2);
					(v30, v31) = (v19, v27);
					break 'b6;
				} else {
					(v30, v31) = (v5, splat64(v7 as u64));
					break 'b6;
				}
			}
			v32 = bic_r(v1, v30);
			v33 = any(&v32);
			if v33 {
				'b11: {
					v35 = fla(cx.fp as u64 + 7680, 80);
					v36 = fla(cx.fp as u64 + 7168, 4);
					v37 = fla(cx.fp as u64 + 7424, 1);
					v38 = fla(cx.fp as u64 + 10240, 80);
					v39 = (l64(a0)[first(&v32)] as u64);
					v41 = eq64(a0, splat64(v39 as u64));
					v42 = bic_r(v32, v41);
					v43 = (l64(v36)[first(&v32)] as u64);
					v45 = eq64(v36, splat64(v43 as u64));
					v46 = bic_r(v32, v45);
					v47 = orr_r(v42, v46);
					v48 = (l64(v37)[first(&v32)] as u64);
					v50 = eq64(v37, splat64(v48 as u64));
					v51 = bic_r(v32, v50);
					v52 = orr_r(v47, v51);
					v53 = any(&v52);
					if v53 {
						idd281001645048e1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v36, v37);
						v57 = fla(cx.fp as u64 + 29184, 80);
						cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v32, 80);
						break 'b11;
					} else {
						i20a8ca431e2e2270(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, v39, a1, v43, v48);
						v61 = fla(cx.fp as u64 + 29184, 80);
						cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v32, 80);
						break 'b11;
					}
				}
				'b14: {
					cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v32, 80);
					v65 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
					v66 = v65;
					v67 = and_r(v32, v66);
					v68 = bic_r(v32, v66);
					v69 = any(&v67);
					if v69 {
						v72 = lda_u32(add64(a0, splat64(192u64 as u64)), v67);
						v73 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
						v74 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v67, a0, v72, v73, a2);
						v77 = v74;
						break 'b14;
					} else {
						v77 = splat64(v7 as u64);
						break 'b14;
					}
				}
				'b17: {
					v78 = any(&v68);
					if v78 {
						v80 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
						v81 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, v35, v80, a2);
						v82 = bsl_w(v68, v81, v77);
						v85 = v82;
						break 'b17;
					} else {
						v85 = v77;
						break 'b17;
					}
				}
				v86 = bsl_w(v32, v85, v31);
				v24 = v86;
				break 'b5;
			} else {
				v24 = v31;
				break 'b5;
			}
		} else {
			v22 = i17aacfe5402c45a4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `merge_enc_inner`, called.
pub(super) unsafe fn i0bf1c9092583de03(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<4>;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<4>;
	let mut v188: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v95, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					ifcc954ab7383a927(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v95, 104);
				v166 = fla(cx.fp as u64 + 44288, 352);
				v167 = (l64(v113)[first(&v95)] as u64);
				v169 = eq64(v113, splat64(v167 as u64));
				v170 = bic_r(v95, v169);
				v171 = orr_r(v153, v170);
				v173 = splat(if ((v136 == v136)) { u32::MAX } else { 0 });
				v174 = bic_r(v95, v173);
				v175 = orr_r(v171, v174);
				v176 = (l64(v137)[first(&v95)] as u64);
				v178 = eq64(v137, splat64(v176 as u64));
				v179 = bic_r(v95, v178);
				v180 = orr_r(v175, v179);
				v181 = any(&v180);
				if v181 {
					i16ef543b1a2d17ce(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				} else {
					ie6c9d16879960e3a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v150, v167, v136, v176);
					v188 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v188 as u64); 8], &v95, 352);
					break 'b19;
				}
			}
			ice2668fabe80f16a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v166, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `kill_place`, called.
pub(super) unsafe fn i0c1b060b052988c4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v97: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i62230c9b63899235(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `i128_max`, called.
pub(super) unsafe fn i0cba071281cdb38e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 3328), iota(0), 16), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpy(at((cx.fp as u64 + 1024), iota(0), 16), at((cx.fp as u64 + 4096), iota(0), 16), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v0, 16);
	return ;
}

/// `merge_xpasses_items_n`, called.
pub(super) unsafe fn i0cce652f3cf47bec(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v64: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<4>;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v112: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, false);
					v34 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v4, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v14, a1, a2, false);
					v38 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v4, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v4, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v4, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v4, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v4, 64);
			v68 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v4);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					v76 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
					v78 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v73);
					v82 = lda_u32(add64(v76, splat64(24u64 as u64)), v73);
					v84 = clt_r(v82, v80);
					v85 = bic_r(v73, v84);
					v86 = bsl_r(v85, splat(0u32 as u32), v80);
					v87 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v88 = fla(cx.fp as u64 + 25088, 216);
					v89 = (l64(v25)[first(&v73)] as u64);
					v91 = eq64(v25, splat64(v89 as u64));
					v92 = bic_r(v73, v91);
					v93 = any(&v92);
					if v93 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v97 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v101 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v101 as u64); 8], &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v104 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v105 = fla(cx.fp as u64 + 32000, 216);
					if v93 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v108 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v112 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v112 as u64); 8], &v73, 216);
						break 'b17;
					}
				}
				v116 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v117 = add_r(v104, v116);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
				v119 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v121 = lda_u32(add64(v119, splat64(4u64 as u64)), v73);
				v122 = mul_r(v117, v121);
				v124 = lda_u32(add64(v87, splat64(32u64 as u64)), v73);
				v126 = clt_r(v124, v122);
				v127 = bic_r(v73, v126);
				v130 = bsl_r(v73, add_r(v86, bsl_r(v127, splat(0u32 as u32), v122)), splat(0u32 as u32));
				v31 = v130;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i080376b0faa81753(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `order_passes_more`, called.
pub(super) unsafe fn i0cdc3355d0379ccb(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: u32;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a3)[first(&v1)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 144);
				v24 = fla(cx.fp as u64 + 12032, 144);
				v25 = any(&v15);
				if v25 {
					if11b99370ec6e953(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
					v32 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v1, 144);
					break 'b6;
				} else {
					i5f79f815a7db2ca9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v12, a1, a2);
					v36 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v1, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v1, 144);
			v41 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v42 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, splat(v41 as u32));
			v43 = fla(cx.fp as u64 + 7552, 144);
			v44 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
			v45 = fla(cx.fp as u64 + 7532, 144);
			v46 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
			v48 = add64(v42, cat_w(v44, R([vdupq_n_u32(0); 2])));
			v49 = lda_u32(v48, v1);
			v51 = cge_r(v49, v46);
			v52 = and_r(v1, v51);
			v53 = bic_r(v1, v52);
			v54 = any(&v53);
			if v54 {
				v56 = mul_r(splat(16u32 as u32), v49);
				sta_u32(v48, v53, v56);
				v60 = add64(v42, cat_w(add_r(v44, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
				v61 = lda_u32(v60, v53);
				sta_u32(v60, v53, eor_r(v61, splat(1u32 as u32)));
				v65 = bsl_r(v53, clt_r(v56, v46), splat(if false { u32::MAX } else { 0 }));
				v29 = v65;
				break 'b5;
			} else {
				v29 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v27 = i3d89f0d6a166260e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `member_kill`, called.
pub(super) unsafe fn i0ceb1f59d9d1682d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v86: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<2, 4>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla(cx.fp as u64 + 8448, 352);
				v54 = fla(cx.fp as u64 + 19712, 352);
				ib93a58be82757a7e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a0, v22, v20, a2, v24);
				v56 = fla(cx.fp as u64 + 50688, 352);
				cpy(at((cx.fp as u64 + 19712), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v50, 352);
				cpy(at((cx.fp as u64 + 8448), iota(0), 352), at((cx.fp as u64 + 19712), iota(0), 352), &v50, 352);
				v59 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											v97 = and_r(clt_r(v82, splat(v24 as u32)), v83);
											v98 = and_r(v81, v97);
											v99 = any(&v98);
											if v99 {
												v103 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v98, v20, a2, v82);
												v106 = bsl_r(v98, eq64(v103, v104), v83);
												v107 = bic_r(v98, v64);
												v108 = any(&v107);
												if v108 {
													v112 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
													(v81, v82, v83) = (v107, v112, v106);
													continue 'l15;
												} else {
													v86 = v106;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v115 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v92, v53);
										v116 = bsl_r(v92, v115, v63);
										(v62, v63, v64, v65) = (v92, v116, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `wave_gate_pick_items_n`, called.
pub(super) unsafe fn i0cf5ecc575275bd4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: bool;
	let mut v28: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v14);
		v17 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v15.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v20 = (v19 != 0u32);
		if v20 {
			v23 = (((v15.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v24 = (v23 == 0u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	'b6: {
		v28 = (v17 == 3u32);
		if v28 {
			v33 = v28;
			break 'b6;
		} else {
			v31 = (v17 == 4u32);
			if v31 {
				v36 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v37 = (v36 != 0u32);
				v33 = v37;
				break 'b6;
			} else {
				v33 = v31;
				break 'b6;
			}
		}
	}
	'b11: {
		if v27 {
			v42 = v33;
			break 'b11;
		} else {
			v42 = v27;
			break 'b11;
		}
	}
	'b14: {
		if v42 {
			v45 = (((v15.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v48 = v45;
			break 'b14;
		} else {
			v48 = 0u32;
			break 'b14;
		}
	}
	return v48;
}

/// `part_of`, called.
pub(super) unsafe fn i0d935ce275d838e9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = (l64(a1)[first(&v2)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v24 = lda_u32(add64(v22, splat64(4u64 as u64)), v2);
			v26 = ceq_r(v24, splat(4294967295u32 as u32));
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				v34 = lda_u64(a1, v27);
				v36 = lda_u32(add64(a1, splat64(36u64 as u64)), v27);
				v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v27);
				v42 = i0bcb29eb17f3c6ae(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, v41, v24);
				v43 = bsl_w(v27, v42, splat64((0i64 as i64) as u64));
				v32 = v43;
				break 'b5;
			} else {
				v32 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v30 = i01d0f0e707a8907b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, v14, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `delta_set_grid`, called.
pub(super) unsafe fn i0dbac3a01379c123(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `merge_digests_items_inner`, called.
pub(super) unsafe fn i0dc249878ec250c7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ie00a9dd330eedaeb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		id2a7305aac6f85e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_clear_items_n`, called.
pub(super) unsafe fn i0dfaf88bf127c92f(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v10: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v92: u32;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v136: u32;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v202: u32;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	'b5: {
		v10 = k;
		v26 = (l64(a0)[first(&v10)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v10, v28);
		v30 = (l64(a3)[first(&v10)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v10, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = a2.wrapping_add(20u64);
				v38 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v38.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v48 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v49 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v48 as u32));
					v51 = lda_u32(add64(v49, splat64(320u64 as u64)), v10);
					v52 = add_r(splat(320u32 as u32), v51);
					v54 = lda_u32(add64(v49, splat64(616u64 as u64)), v10);
					v56 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v52, v54).0[r], vdupq_n_s32(-2))));
					v59 = v56;
					break 'b6;
				} else {
					v59 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v61 = cgt_r(v59, splat(0u32 as u32));
				v62 = and_r(v10, v61);
				v63 = bsl_r(v62, v59, splat(0u32 as u32));
				v64 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v64.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v70 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v71 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v70 as u32));
					v73 = lda_u32(add64(v71, splat64(320u64 as u64)), v10);
					v74 = add_r(splat(320u32 as u32), v73);
					v76 = lda_u32(add64(v71, splat64(616u64 as u64)), v10);
					v78 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v74, v76).0[r], vdupq_n_s32(-2))));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v83 = cgt_r(v81, v63);
				v84 = and_r(v10, v83);
				v85 = bsl_r(v84, v81, v63);
				v86 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v86.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v92 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v93 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v92 as u32));
					v95 = lda_u32(add64(v93, splat64(320u64 as u64)), v10);
					v96 = add_r(splat(320u32 as u32), v95);
					v98 = lda_u32(add64(v93, splat64(616u64 as u64)), v10);
					v100 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v96, v98).0[r], vdupq_n_s32(-2))));
					v103 = v100;
					break 'b12;
				} else {
					v103 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v105 = cgt_r(v103, v85);
				v106 = and_r(v10, v105);
				v107 = bsl_r(v106, v103, v85);
				v108 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v108.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v114 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v115 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v114 as u32));
					v117 = lda_u32(add64(v115, splat64(320u64 as u64)), v10);
					v118 = add_r(splat(320u32 as u32), v117);
					v120 = lda_u32(add64(v115, splat64(616u64 as u64)), v10);
					v122 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v118, v120).0[r], vdupq_n_s32(-2))));
					v125 = v122;
					break 'b15;
				} else {
					v125 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v127 = cgt_r(v125, v107);
				v128 = and_r(v10, v127);
				v129 = bsl_r(v128, v125, v107);
				v130 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v130.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v136 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v137 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v136 as u32));
					v139 = lda_u32(add64(v137, splat64(320u64 as u64)), v10);
					v140 = add_r(splat(320u32 as u32), v139);
					v142 = lda_u32(add64(v137, splat64(616u64 as u64)), v10);
					v144 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v140, v142).0[r], vdupq_n_s32(-2))));
					v147 = v144;
					break 'b18;
				} else {
					v147 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v149 = cgt_r(v147, v129);
				v150 = and_r(v10, v149);
				v151 = bsl_r(v150, v147, v129);
				v152 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v152.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v158 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v159 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v158 as u32));
					v161 = lda_u32(add64(v159, splat64(320u64 as u64)), v10);
					v162 = add_r(splat(320u32 as u32), v161);
					v164 = lda_u32(add64(v159, splat64(616u64 as u64)), v10);
					v166 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v162, v164).0[r], vdupq_n_s32(-2))));
					v169 = v166;
					break 'b21;
				} else {
					v169 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v171 = cgt_r(v169, v151);
				v172 = and_r(v10, v171);
				v173 = bsl_r(v172, v169, v151);
				v174 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v174.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v180 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v181 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v180 as u32));
					v183 = lda_u32(add64(v181, splat64(320u64 as u64)), v10);
					v184 = add_r(splat(320u32 as u32), v183);
					v186 = lda_u32(add64(v181, splat64(616u64 as u64)), v10);
					v188 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v184, v186).0[r], vdupq_n_s32(-2))));
					v191 = v188;
					break 'b24;
				} else {
					v191 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v193 = cgt_r(v191, v173);
				v194 = and_r(v10, v193);
				v195 = bsl_r(v194, v191, v173);
				v196 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v196.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v202 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v203 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v202 as u32));
					v205 = lda_u32(add64(v203, splat64(320u64 as u64)), v10);
					v206 = add_r(splat(320u32 as u32), v205);
					v208 = lda_u32(add64(v203, splat64(616u64 as u64)), v10);
					v210 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v206, v208).0[r], vdupq_n_s32(-2))));
					v213 = v210;
					break 'b27;
				} else {
					v213 = splat(0u32 as u32);
					break 'b27;
				}
			}
			v215 = cgt_r(v213, v195);
			v216 = and_r(v10, v215);
			v217 = bsl_r(v216, v213, v195);
			v45 = v217;
			break 'b5;
		} else {
			v43 = iac91f2a7828db66d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = splat(v43 as u32);
			break 'b5;
		}
	}
	return v45;
}

/// `own_get`, called.
pub(super) unsafe fn i0e5e0bd49fbea5d3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i17aacfe5402c45a4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = id2f9064f9d14a31a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

