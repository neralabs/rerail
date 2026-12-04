//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i342efdf8fdc19b38(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v169: u64;
	let mut v173: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v265: bool;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v250: u32;
	let mut v251: bool;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v238: R<2>;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v325: bool;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v300: bool;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v381: bool;
	let mut v310: R<2>;
	let mut v354: u32;
	let mut v355: bool;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v424: bool;
	let mut v319: R<2>;
	let mut v364: R<2>;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v402: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v376: R<2>;
	let mut v412: R<2>;
	let mut v459: u32;
	let mut v460: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v610: R<2>;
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
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v482: bool;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v629: bool;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v602: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v665: R<2>;
	let mut v666: R<4>;
	let mut v667: R<2>;
	let mut v668: R<4>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<4>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v696: u32;
	let mut v697: bool;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v1094: u64;
	let mut v1096: u32;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v582: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v725: bool;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v1104: u64;
	let mut v588: u32;
	let mut v589: u32;
	let mut v590: bool;
	let mut v591: R<2>;
	let mut v594: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v598: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v1052: R<2>;
	let mut v595: R<2>;
	let mut v733: R<2>;
	let mut v735: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v747: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v773: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: bool;
	let mut v783: R<2>;
	let mut v785: R<4>;
	let mut v786: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v803: bool;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v831: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v805: R<2>;
	let mut v1048: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v806: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v819: R<4>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v858: R<2>;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v870: R<2>;
	let mut v871: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v894: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v895: bool;
	let mut v971: bool;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: bool;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v903: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v914: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1003: R<2>;
	let mut v1006: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v920: u32;
	let mut v921: u32;
	let mut v922: bool;
	let mut v923: R<2>;
	let mut v926: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: bool;
	let mut v1015: R<2>;
	let mut v1016: u32;
	let mut v1017: u32;
	let mut v1018: bool;
	let mut v1019: R<2>;
	let mut v1022: R<2>;
	let mut v1039: R<2>;
	let mut v1041: R<4>;
	let mut v1042: R<2>;
	let mut v927: R<2>;
	let mut v930: R<2>;
	let mut v932: R<2>;
	let mut v938: R<2>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1026: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v939: bool;
	let mut v1036: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: bool;
	let mut v947: R<2>;
	let mut v949: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v959: R<2>;
	let mut v961: R<2>;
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
			v153 = cne_r(v121, splat(0u32 as u32));
			v154 = and_r(v140, v153);
			v155 = orr_r(v139, v154);
			v156 = bic_r(v140, v155);
			v157 = any(&v156);
			if v157 {
				'b15: {
					v160 = fla(cx.fp as u64 + 19968, 208);
					v161 = fla(cx.fp as u64 + 26624, 208);
					v163 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
					v164 = bic_r(v156, v163);
					v165 = any(&v164);
					if v165 {
						ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v169 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v169 as u64); 8], &v156, 208);
						break 'b15;
					} else {
						ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v173 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v173 as u64); 8], &v156, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v156, 208);
				v178 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v178);
				v180 = ibda31f1dc5125cc6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
				v182 = (((v179.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v184 = (((v179.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v186 = (((v179.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v187 = v179.wrapping_add(504u64);
				v188 = (((v187 as u64)) as *const u32).read_unaligned();
				(v190, v191, v192) = (v156, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v193 = any(&v190);
						if v193 {
							v196 = clt_r(v191, splat(v180 as u32));
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								'b28: {
									v202 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v191));
									v205 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v202), 1);
									v206 = add_r(v202, splat(4u32 as u32));
									v209 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v206), 1);
									v210 = add_r(v202, splat(12u32 as u32));
									v213 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v210), 1);
									v214 = ceq_r(v213, splat(0u32 as u32));
									v217 = and_r(v214, cgt_r(v209, splat(0u32 as u32)));
									v218 = and_r(v197, v217);
									v219 = any(&v218);
									if v219 {
										'b32: {
											v223 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v205));
											v226 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v223), 1);
											v227 = add_r(v226, splat(20u32 as u32));
											v230 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v227), 1);
											v231 = cne_r(v230, splat(0u32 as u32));
											v232 = v231;
											v233 = and_r(v218, v232);
											v234 = any(&v233);
											if v234 {
												v250 = (words2(v226)[first(&v233)] as u32);
												v251 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v233, v179, v250);
												v252 = bsl_r(v233, splat(if v251 { u32::MAX } else { 0 }), v231);
												v255 = v252;
												break 'b32;
											} else {
												v255 = v231;
												break 'b32;
											}
										}
										v256 = bsl_r(v218, v255, splat(if false { u32::MAX } else { 0 }));
										v237 = v256;
										break 'b28;
									} else {
										v237 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v238 = add_r(v202, splat(8u32 as u32));
								v240 = add64(splat64(v179 as u64), cat_w(v238, R([vdupq_n_u32(0); 2])));
								v241 = v237;
								v242 = and_r(v197, v241);
								v243 = bic_r(v197, v241);
								v245 = bsl_r(v243, splat(0u32 as u32), bsl_r(v242, splat(1u32 as u32), v192));
								{ let i = words2(v238); stj_u32(v197, v245, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v247 = bic_r(v197, v155);
								v248 = any(&v247);
								if v248 {
									v259 = bsl_r(v247, add_r(v191, splat(1u32 as u32)), v191);
									(v190, v191, v192) = (v247, v259, v245);
									continue 'l16;
								} else {
									(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v265 = any(&v262);
							if v265 {
								v268 = clt_r(v263, splat(v180 as u32));
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									'b39: {
										v274 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v263));
										v275 = add_r(v274, splat(8u32 as u32));
										v277 = add64(splat64(v179 as u64), cat_w(v275, R([vdupq_n_u32(0); 2])));
										v278 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v269, v275), 1);
										v280 = cne_r(and_r(v278, splat(1u32 as u32)), splat(0u32 as u32));
										v281 = v280;
										v282 = and_r(v269, v281);
										v283 = any(&v282);
										if v283 {
											v288 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v274), 1);
											v290 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v288));
											v293 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v290), 1);
											v294 = add_r(v293, splat(8u32 as u32));
											v297 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v294), 1);
											v298 = bsl_r(v282, v297, v264);
											v299 = (words2(v298)[first(&v282)] as u32);
											v300 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v282, v179, v180, v186, v299, v299);
											v301 = bsl_r(v282, splat(if v300 { u32::MAX } else { 0 }), v280);
											(v304, v305) = (v301, v298);
											break 'b39;
										} else {
											(v304, v305) = (v280, v264);
											break 'b39;
										}
									}
									'b49: {
										v306 = v304;
										v307 = and_r(v269, v306);
										v308 = any(&v307);
										if v308 {
											v310 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v307, v275), 1);
											{ let i = words2(v275); stj_u32(v307, orr_r(v310, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v315 = bic_r(v269, v155);
									v316 = any(&v315);
									if v316 {
										v319 = bsl_r(v315, add_r(v263, splat(1u32 as u32)), v263);
										(v262, v263, v264) = (v315, v319, v305);
										continue 'l21;
									} else {
										(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v325 = any(&v322);
								if v325 {
									v328 = clt_r(v323, splat(v180 as u32));
									v329 = and_r(v322, v328);
									v330 = any(&v329);
									if v330 {
										'b50: {
											v334 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v323));
											v335 = add_r(v334, splat(12u32 as u32));
											v338 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v329, v335), 1);
											v339 = ceq_r(v338, splat(0u32 as u32));
											v340 = v339;
											v341 = and_r(v329, v340);
											v342 = add_r(v334, splat(4u32 as u32));
											v345 = ld_u32(base_on(&v341, 0u64.wrapping_add((v179 as u64))), ix_on(v341, v342), 1);
											v348 = bsl_r(v329, and_r(v339, cgt_r(v345, splat(0u32 as u32))), v324);
											v349 = v348;
											v350 = and_r(v329, v349);
											v351 = any(&v350);
											if v351 {
												v354 = (words2(v323)[first(&v350)] as u32);
												v355 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v350, v179, v180, v186, v354);
												v356 = bsl_r(v350, splat(if v355 { u32::MAX } else { 0 }), v348);
												v359 = v356;
												break 'b50;
											} else {
												v359 = v348;
												break 'b50;
											}
										}
										'b62: {
											v360 = v359;
											v361 = and_r(v329, v360);
											v362 = any(&v361);
											if v362 {
												v364 = add_r(v334, splat(8u32 as u32));
												v366 = add64(splat64(v179 as u64), cat_w(v364, R([vdupq_n_u32(0); 2])));
												v367 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v361, v364), 1);
												{ let i = words2(v364); stj_u32(v361, orr_r(v367, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v372 = bic_r(v329, v155);
										v373 = any(&v372);
										if v373 {
											v376 = bsl_r(v372, add_r(v323, splat(1u32 as u32)), v323);
											(v322, v323, v324) = (v372, v376, v348);
											continue 'l31;
										} else {
											(v379, v380) = (v156, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v379, v380) = (v156, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v379, v380) = (v156, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v381 = any(&v379);
									if v381 {
										v384 = clt_r(v380, splat(v180 as u32));
										v385 = and_r(v379, v384);
										v386 = any(&v385);
										if v386 {
											'b63: {
												v390 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v380));
												v391 = add_r(v390, splat(8u32 as u32));
												v394 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v385, v391), 1);
												v397 = cne_r(and_r(v394, splat(8u32 as u32)), splat(0u32 as u32));
												v398 = and_r(v385, v397);
												v399 = any(&v398);
												if v399 {
													v402 = add_r(v390, splat(12u32 as u32));
													{ let i = words2(v402); stj_u32(v398, splat(9u32 as u32), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v408 = bic_r(v385, v155);
											v409 = any(&v408);
											if v409 {
												v412 = bsl_r(v408, add_r(v380, splat(1u32 as u32)), v380);
												(v379, v380) = (v408, v412);
												continue 'l42;
											} else {
												(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v424 = any(&v415);
										if v424 {
											v433 = clt_r(v416, splat(v180 as u32));
											v434 = and_r(v415, v433);
											v435 = any(&v434);
											if v435 {
												'b76: {
													v439 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v416));
													v442 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v439), 1);
													v443 = add_r(v439, splat(4u32 as u32));
													v446 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v443), 1);
													v447 = add_r(v439, splat(12u32 as u32));
													v450 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v447), 1);
													v452 = cne_r(v450, splat(0u32 as u32));
													v453 = and_r(v434, v452);
													v454 = bic_r(v434, v453);
													v455 = bic_r(v454, v155);
													v456 = any(&v455);
													if v456 {
														v459 = (words2(v416)[first(&v455)] as u32);
														v460 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v455, v179, v180, v186, v459);
														(v473, v474, v475, v476, v477, v478, v479, v480, v481) = (v455, splat(0u32 as u32), v417, v418, v419, v420, v421, v422, v423);
														'l75: loop {
															v482 = any(&v473);
															if v482 {
																v485 = clt_r(v474, v446);
																v486 = and_r(v473, v485);
																v487 = any(&v486);
																if v487 {
																	'b95: {
																		v492 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(v442, v474)));
																		v495 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v486, v492), 1);
																		v496 = add_r(v495, splat(20u32 as u32));
																		v499 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v486, v496), 1);
																		v501 = ceq_r(v499, splat(0u32 as u32));
																		v502 = and_r(v486, v501);
																		v503 = bsl_r(v502, splat(0u32 as u32), v475);
																		v504 = bic_r(v486, v502);
																		v506 = ceq_r(v499, splat(2u32 as u32));
																		v507 = and_r(v504, v506);
																		v508 = bsl_r(v507, splat(3u32 as u32), v503);
																		v509 = orr_r(v502, v507);
																		v510 = bic_r(v504, v509);
																		v511 = add_r(v495, splat(16u32 as u32));
																		v514 = ld_u32(base_on(&v510, 0u64.wrapping_add((v179 as u64))), ix_on(v510, v511), 1);
																		v516 = ceq_r(v514, splat(4294967295u32 as u32));
																		v517 = and_r(v510, v516);
																		v518 = bic_r(v510, v516);
																		v520 = bsl_r(v518, splat(2u32 as u32), bsl_r(v517, splat(1u32 as u32), v476));
																		v521 = bsl_r(v510, v520, v508);
																		if v460 {
																			v525 = bsl_r(v486, ceq_r(v521, splat(3u32 as u32)), splat(if v460 { u32::MAX } else { 0 }));
																			v528 = v525;
																			break 'b95;
																		} else {
																			v528 = splat(if v460 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v529 = v528;
																		v530 = and_r(v486, v529);
																		v531 = bic_r(v486, v530);
																		v532 = bic_r(v531, v155);
																		v533 = any(&v532);
																		if v533 {
																			'b113: {
																				v536 = ceq_r(v521, splat(0u32 as u32));
																				v537 = and_r(v532, v536);
																				v538 = bic_r(v532, v536);
																				v540 = bsl_r(v537, add_r(v477, splat(1u32 as u32)), v477);
																				v542 = ceq_r(v521, splat(1u32 as u32));
																				v543 = and_r(v538, v542);
																				v544 = bic_r(v538, v542);
																				v546 = bsl_r(v543, add_r(v478, splat(1u32 as u32)), v478);
																				v547 = ceq_r(v521, splat(2u32 as u32));
																				v548 = v547;
																				v549 = and_r(v544, v548);
																				v550 = bic_r(v544, v548);
																				v552 = bsl_r(v549, add_r(v479, splat(1u32 as u32)), v479);
																				v554 = bsl_r(v550, add_r(v480, splat(1u32 as u32)), v480);
																				v555 = and_r(v532, v548);
																				v556 = any(&v555);
																				if v556 {
																					'b120: {
																						v568 = add_r(add_r(v495, splat(48u32 as u32)), splat(4u32 as u32));
																						v571 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v555, v568), 1);
																						v572 = add_r(v495, splat(8u32 as u32));
																						v575 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v555, v572), 1);
																						v576 = ceq_r(v571, v575);
																						v577 = v576;
																						v578 = bic_r(v555, v577);
																						v579 = any(&v578);
																						if v579 {
																							v588 = (words2(v571)[first(&v578)] as u32);
																							v589 = (words2(v575)[first(&v578)] as u32);
																							v590 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v578, v179, v180, v186, v588, v589);
																							v591 = bsl_r(v578, splat(if v590 { u32::MAX } else { 0 }), v576);
																							v594 = v591;
																							break 'b120;
																						} else {
																							v594 = v576;
																							break 'b120;
																						}
																					}
																					v595 = bsl_r(v555, v594, v547);
																					v582 = v595;
																					break 'b113;
																				} else {
																					v582 = v547;
																					break 'b113;
																				}
																			}
																			v583 = v582;
																			v584 = and_r(v532, v583);
																			v586 = bsl_r(v584, add_r(v481, splat(1u32 as u32)), v481);
																			(v559, v560, v561, v562, v563) = (v540, v546, v552, v554, v586);
																			break 'b106;
																		} else {
																			(v559, v560, v561, v562, v563) = (v477, v478, v479, v480, v481);
																			break 'b106;
																		}
																	}
																	v564 = bic_r(v486, v155);
																	v565 = any(&v564);
																	if v565 {
																		v598 = bsl_r(v564, add_r(v474, splat(1u32 as u32)), v474);
																		(v473, v474, v475, v476, v477, v478, v479, v480, v481) = (v564, v598, v521, v520, v559, v560, v561, v562, v563);
																		continue 'l75;
																	} else {
																		(v463, v464, v465, v466, v467, v468, v469) = (v521, v520, v559, v560, v561, v562, v563);
																		break 'b76;
																	}
																} else {
																	(v463, v464, v465, v466, v467, v468, v469) = (v475, v476, v477, v478, v479, v480, v481);
																	break 'b76;
																}
															} else {
																(v463, v464, v465, v466, v467, v468, v469) = (v475, v476, v477, v478, v479, v480, v481);
																break 'b76;
															}
														}
													} else {
														(v463, v464, v465, v466, v467, v468, v469) = (v417, v418, v419, v420, v421, v422, v423);
														break 'b76;
													}
												}
												v470 = bic_r(v434, v155);
												v471 = any(&v470);
												if v471 {
													v602 = bsl_r(v470, add_r(v416, splat(1u32 as u32)), v416);
													(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v470, v602, v463, v464, v465, v466, v467, v468, v469);
													continue 'l53;
												} else {
													(v426, v427, v428, v429, v430) = (v465, v466, v467, v469, v468);
													break 'b66;
												}
											} else {
												(v426, v427, v428, v429, v430) = (v419, v420, v421, v423, v422);
												break 'b66;
											}
										} else {
											(v426, v427, v428, v429, v430) = (v419, v420, v421, v423, v422);
											break 'b66;
										}
									}
									if v157 {
										v606 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v426));
										v608 = add_r(v606, mul_r(splat(4u32 as u32), v427));
										v610 = add_r(v608, mul_r(splat(4u32 as u32), v428));
										(v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628) = (v156, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v429, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v629 = any(&v613);
												if v629 {
													v640 = clt_r(v614, splat(v180 as u32));
													v641 = and_r(v613, v640);
													v642 = any(&v641);
													if v642 {
														'b96: {
															v646 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v614));
															v649 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v646), 1);
															v650 = add_r(v646, splat(4u32 as u32));
															v653 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v650), 1);
															v654 = add_r(v646, splat(12u32 as u32));
															v657 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v654), 1);
															v659 = cne_r(v657, splat(0u32 as u32));
															v660 = and_r(v641, v659);
															v661 = any(&v660);
															if v661 {
																v665 = bsl_r(v660, add_r(v615, splat(1u32 as u32)), v615);
																v666 = fla(cx.fp as u64 + 20144, 208);
																v667 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v668 = id14eea7e26701062(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v660, v93, v667, v614, 0u32);
																v669 = lo::<2, 4>(v668);
																v670 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v671 = id14eea7e26701062(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v660, v93, v670, v614, 1u32);
																v672 = lo::<2, 4>(v671);
																v673 = ceq_r(v616, splat(0u32 as u32));
																v675 = orr_r(v673, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v669.0[r]), vreinterpretq_s32_u32(v617.0[r])))));
																v676 = ceq_r(v669, v617);
																v680 = orr_r(v675, and_r(v676, clt_r(v672, v618)));
																v681 = and_r(v660, v680);
																v682 = bsl_r(v681, v669, v617);
																v683 = bsl_r(v681, v672, v618);
																v684 = bsl_r(v681, v657, v616);
																(v687, v688, v689, v690, v691) = (v660, v665, v684, v682, v683);
																break 'b96;
															} else {
																(v687, v688, v689, v690, v691) = (v60, v615, v616, v617, v618);
																break 'b96;
															}
														}
														'b108: {
															v692 = bic_r(v641, v687);
															v693 = bic_r(v692, v155);
															v694 = any(&v693);
															if v694 {
																v696 = (words2(v614)[first(&v693)] as u32);
																v697 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v693, v179, v180, v186, v696);
																(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724) = (v693, splat(0u32 as u32), v619, v620, v621, v622, v623, v624, v625, v626, v627, v628);
																'l107: loop {
																	v725 = any(&v713);
																	if v725 {
																		v728 = clt_r(v714, v653);
																		v729 = and_r(v713, v728);
																		v730 = any(&v729);
																		if v730 {
																			'b125: {
																				v733 = add_r(v649, v714);
																				v735 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v733));
																				v738 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v735), 1);
																				v739 = add_r(v738, splat(24u32 as u32));
																				v742 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v739), 1);
																				v743 = add_r(v738, splat(48u32 as u32));
																				v744 = add_r(v738, splat(20u32 as u32));
																				v747 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v744), 1);
																				v749 = ceq_r(v747, splat(0u32 as u32));
																				v750 = and_r(v729, v749);
																				v751 = bsl_r(v750, splat(0u32 as u32), v715);
																				v752 = bic_r(v729, v750);
																				v754 = ceq_r(v747, splat(2u32 as u32));
																				v755 = and_r(v752, v754);
																				v756 = bsl_r(v755, splat(3u32 as u32), v751);
																				v757 = orr_r(v750, v755);
																				v758 = bic_r(v752, v757);
																				v759 = add_r(v738, splat(16u32 as u32));
																				v762 = ld_u32(base_on(&v758, 0u64.wrapping_add((v179 as u64))), ix_on(v758, v759), 1);
																				v764 = ceq_r(v762, splat(4294967295u32 as u32));
																				v765 = and_r(v758, v764);
																				v766 = bic_r(v758, v764);
																				v768 = bsl_r(v766, splat(2u32 as u32), bsl_r(v765, splat(1u32 as u32), v716));
																				v769 = bsl_r(v758, v768, v756);
																				if v697 {
																					v773 = bsl_r(v729, ceq_r(v769, splat(3u32 as u32)), splat(if v697 { u32::MAX } else { 0 }));
																					v776 = v773;
																					break 'b125;
																				} else {
																					v776 = splat(if v697 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v777 = v776;
																				v778 = and_r(v729, v777);
																				v779 = bic_r(v729, v778);
																				v780 = bic_r(v779, v155);
																				v781 = any(&v780);
																				if v781 {
																					v783 = add_r(v738, splat(8u32 as u32));
																					v785 = add64(splat64(v179 as u64), cat_w(v783, R([vdupq_n_u32(0); 2])));
																					v786 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v783), 1);
																					(v800, v801, v802) = (v780, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v803 = any(&v800);
																							if v803 {
																								v831 = clt_r(v801, splat(8u32 as u32));
																								v834 = and_r(v831, ceq_r(v802, splat(4294967295u32 as u32)));
																								v835 = and_r(v800, v834);
																								v836 = any(&v835);
																								if v836 {
																									v839 = cne_r(v786, splat(0u32 as u32));
																									v840 = v839;
																									v841 = and_r(v835, v840);
																									v844 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v801)));
																									v847 = ld_u32(base_on(&v841, 0u64.wrapping_add((v179 as u64))), ix_on(v841, v844), 1);
																									v850 = and_r(v839, ceq_r(v847, v786));
																									v851 = and_r(v835, v850);
																									v852 = bsl_r(v851, v801, v802);
																									v853 = bic_r(v835, v155);
																									v854 = any(&v853);
																									if v854 {
																										v858 = bsl_r(v853, add_r(v801, splat(1u32 as u32)), v801);
																										(v800, v801, v802) = (v853, v858, v852);
																										continue 'l128;
																									} else {
																										v805 = v852;
																										break 'b136;
																									}
																								} else {
																									v805 = v802;
																									break 'b136;
																								}
																							} else {
																								v805 = v802;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v806 = add_r(v738, splat(44u32 as u32));
																							{ let i = words2(v806); stj_u32(v780, v805, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v810 = ceq_r(v805, splat(4294967295u32 as u32));
																							v811 = ceq_r(v769, splat(0u32 as u32));
																							v813 = and_r(v810, v811);
																							v814 = and_r(v780, v813);
																							v816 = bsl_r(v814, add_r(v717, splat(1u32 as u32)), v717);
																							v817 = add_r(v738, splat(28u32 as u32));
																							v819 = add64(splat64(v179 as u64), cat_w(v817, R([vdupq_n_u32(0); 2])));
																							v820 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v817), 1);
																							v822 = cgt_r(v820, v718);
																							v823 = and_r(v780, v822);
																							v824 = ld_u32(base_on(&v823, 0u64.wrapping_add((v179 as u64))), ix_on(v823, v817), 1);
																							v825 = bsl_r(v823, v824, v718);
																							v826 = v811;
																							v827 = and_r(v780, v826);
																							v828 = bic_r(v780, v826);
																							v829 = any(&v827);
																							if v829 {
																								v862 = bsl_r(v827, add_r(v719, splat(1u32 as u32)), v719);
																								v864 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v719));
																								{ let i = words2(v864); stj_u32(v827, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v870 = v862;
																								break 'b141;
																							} else {
																								v870 = v719;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v871 = any(&v828);
																							if v871 {
																								'b147: {
																									v874 = ceq_r(v769, splat(1u32 as u32));
																									v875 = and_r(v828, v874);
																									v876 = bic_r(v828, v874);
																									v877 = any(&v875);
																									if v877 {
																										v886 = bsl_r(v875, add_r(v720, splat(1u32 as u32)), v720);
																										v888 = add_r(v606, mul_r(splat(4u32 as u32), v720));
																										{ let i = words2(v888); stj_u32(v875, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v894 = v886;
																										break 'b147;
																									} else {
																										v894 = v720;
																										break 'b147;
																									}
																								}
																								v895 = any(&v876);
																								if v895 {
																									'b160: {
																										v897 = ceq_r(v769, splat(2u32 as u32));
																										v898 = v897;
																										v899 = and_r(v876, v898);
																										v900 = any(&v899);
																										if v900 {
																											'b165: {
																												v903 = add_r(v743, splat(4u32 as u32));
																												v906 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v899, v903), 1);
																												v907 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v899, v783), 1);
																												v908 = ceq_r(v906, v907);
																												v909 = v908;
																												v910 = bic_r(v899, v909);
																												v911 = any(&v910);
																												if v911 {
																													v920 = (words2(v906)[first(&v910)] as u32);
																													v921 = (words2(v907)[first(&v910)] as u32);
																													v922 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v910, v179, v180, v186, v920, v921);
																													v923 = bsl_r(v910, splat(if v922 { u32::MAX } else { 0 }), v908);
																													v926 = v923;
																													break 'b165;
																												} else {
																													v926 = v908;
																													break 'b165;
																												}
																											}
																											v927 = bsl_r(v899, v926, v897);
																											v914 = v927;
																											break 'b160;
																										} else {
																											v914 = v897;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v915 = v914;
																										v916 = and_r(v876, v915);
																										v917 = bic_r(v876, v915);
																										v918 = any(&v916);
																										if v918 {
																											v930 = bsl_r(v916, add_r(v721, splat(1u32 as u32)), v721);
																											v932 = add_r(v608, mul_r(splat(4u32 as u32), v721));
																											{ let i = words2(v932); stj_u32(v916, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v938 = v930;
																											break 'b169;
																										} else {
																											v938 = v721;
																											break 'b169;
																										}
																									}
																									v939 = any(&v917);
																									if v939 {
																										'b176: {
																											v941 = and_r(v917, v898);
																											v942 = bic_r(v917, v898);
																											v943 = any(&v941);
																											if v943 {
																												v947 = bsl_r(v941, add_r(v722, splat(1u32 as u32)), v722);
																												v949 = add_r(v608, mul_r(splat(4u32 as u32), v722));
																												{ let i = words2(v949); stj_u32(v941, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v955 = v947;
																												break 'b176;
																											} else {
																												v955 = v722;
																												break 'b176;
																											}
																										}
																										v956 = any(&v942);
																										if v956 {
																											v959 = bsl_r(v942, add_r(v723, splat(1u32 as u32)), v723);
																											v961 = add_r(v610, mul_r(splat(4u32 as u32), v723));
																											{ let i = words2(v961); stj_u32(v942, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v880, v881, v882, v883) = (v894, v938, v955, v959);
																											break 'b146;
																										} else {
																											(v880, v881, v882, v883) = (v894, v938, v955, v723);
																											break 'b146;
																										}
																									} else {
																										(v880, v881, v882, v883) = (v894, v938, v722, v723);
																										break 'b146;
																									}
																								} else {
																									(v880, v881, v882, v883) = (v894, v721, v722, v723);
																									break 'b146;
																								}
																							} else {
																								(v880, v881, v882, v883) = (v720, v721, v722, v723);
																								break 'b146;
																							}
																						}
																						(v967, v968, v969, v970) = (v780, splat(0u32 as u32), v743, v724);
																						'l148: loop {
																							'b157: {
																								v971 = any(&v967);
																								if v971 {
																									v977 = clt_r(v968, v742);
																									v978 = and_r(v967, v977);
																									v979 = any(&v978);
																									if v979 {
																										'b168: {
																											v984 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v969), 1);
																											v985 = add_r(v969, splat(4u32 as u32));
																											v988 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v985), 1);
																											v989 = add_r(v969, splat(8u32 as u32));
																											v992 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v989), 1);
																											v993 = add_r(v969, splat(12u32 as u32));
																											v996 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v993), 1);
																											v997 = add_r(v969, splat(28u32 as u32));
																											v1000 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v997), 1);
																											v1001 = cne_r(v984, splat(5u32 as u32));
																											v1003 = and_r(v1001, cne_r(v984, splat(7u32 as u32)));
																											v1006 = and_r(v1003, ceq_r(and_r(v996, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1008 = and_r(v1006, cne_r(v1000, splat(0u32 as u32)));
																											v1009 = v1008;
																											v1010 = and_r(v978, v1009);
																											v1011 = any(&v1010);
																											if v1011 {
																												v1015 = orr_r(v992, R(core::array::from_fn(|r| vshlq_u32(v1000.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1016 = (words2(v988)[first(&v1010)] as u32);
																												v1017 = (words2(v1015)[first(&v1010)] as u32);
																												v1018 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1010, v179, v182, v184, v1016, v1017);
																												v1019 = bsl_r(v1010, splat(if v1018 { u32::MAX } else { 0 }), v1008);
																												v1022 = v1019;
																												break 'b168;
																											} else {
																												v1022 = v1008;
																												break 'b168;
																											}
																										}
																										v1023 = v1022;
																										v1024 = and_r(v978, v1023);
																										v1026 = bsl_r(v1024, add_r(v970, splat(1u32 as u32)), v970);
																										v1031 = bsl_r(v978, add_r(v969, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v992)))), v969);
																										v1032 = bic_r(v978, v155);
																										v1033 = any(&v1032);
																										if v1033 {
																											v1036 = bsl_r(v1032, add_r(v968, splat(1u32 as u32)), v968);
																											(v967, v968, v969, v970) = (v1032, v1036, v1031, v1026);
																											continue 'l148;
																										} else {
																											(v973, v974) = (v1031, v1026);
																											break 'b157;
																										}
																									} else {
																										(v973, v974) = (v969, v970);
																										break 'b157;
																									}
																								} else {
																									(v973, v974) = (v969, v970);
																									break 'b157;
																								}
																							}
																							if v697 {
																								v1039 = add_r(v973, splat(12u32 as u32));
																								v1041 = add64(splat64(v179 as u64), cat_w(v1039, R([vdupq_n_u32(0); 2])));
																								v1042 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v1039), 1);
																								{ let i = words2(v1039); stj_u32(v780, orr_r(v1042, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v789, v790, v791, v792, v793, v794, v795, v796) = (v816, v825, v870, v880, v881, v882, v883, v974);
																								break 'b129;
																							} else {
																								(v789, v790, v791, v792, v793, v794, v795, v796) = (v816, v825, v870, v880, v881, v882, v883, v974);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v789, v790, v791, v792, v793, v794, v795, v796) = (v717, v718, v719, v720, v721, v722, v723, v724);
																					break 'b129;
																				}
																			}
																			v797 = bic_r(v729, v155);
																			v798 = any(&v797);
																			if v798 {
																				v1048 = bsl_r(v797, add_r(v714, splat(1u32 as u32)), v714);
																				(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724) = (v797, v1048, v769, v768, v789, v790, v791, v792, v793, v794, v795, v796);
																				continue 'l107;
																			} else {
																				(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v769, v768, v789, v790, v791, v792, v793, v794, v795, v796);
																				break 'b108;
																			}
																		} else {
																			(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v715, v716, v717, v718, v719, v720, v721, v722, v723, v724);
																			break 'b108;
																		}
																	} else {
																		(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v715, v716, v717, v718, v719, v720, v721, v722, v723, v724);
																		break 'b108;
																	}
																}
															} else {
																(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v619, v620, v621, v622, v623, v624, v625, v626, v627, v628);
																break 'b108;
															}
														}
														v710 = bic_r(v641, v155);
														v711 = any(&v710);
														if v711 {
															v1052 = bsl_r(v710, add_r(v614, splat(1u32 as u32)), v614);
															(v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628) = (v710, v1052, v688, v689, v690, v691, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709);
															continue 'l77;
														} else {
															(v631, v632, v633, v634, v635, v636, v637) = (v709, v688, v703, v702, v689, v690, v691);
															break 'b88;
														}
													} else {
														(v631, v632, v633, v634, v635, v636, v637) = (v628, v615, v622, v621, v616, v617, v618);
														break 'b88;
													}
												} else {
													(v631, v632, v633, v634, v635, v636, v637) = (v628, v615, v622, v621, v616, v617, v618);
													break 'b88;
												}
											}
											if v157 {
												'b103: {
													(((v179.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v631)[last(&v156)] as u32));
													(((v179.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v632)[last(&v156)] as u32));
													(((v179.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v633)[last(&v156)] as u32));
													(((v179.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v426)[last(&v156)] as u32));
													(((v187 as u64)) as *mut u32).write_unaligned(v188);
													(((v179.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v427)[last(&v156)] as u32));
													(((v179.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v606)[last(&v156)] as u32));
													(((v179.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v428)[last(&v156)] as u32));
													(((v179.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v608)[last(&v156)] as u32));
													(((v179.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v156)] as u32));
													(((v179.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v610)[last(&v156)] as u32));
													(((v179.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v634)[last(&v156)] as u32));
													(((v179.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v429)[last(&v156)] as u32));
													v1081 = cne_r(v635, splat(0u32 as u32));
													v1082 = and_r(v156, v1081);
													v1083 = any(&v1082);
													if v1083 {
														(((v179.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v635)[last(&v1082)] as u32));
														(((v179.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v636)[last(&v1082)] as i32));
														(((v179.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v637)[last(&v1082)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1094 = v118.wrapping_add(408u64);
												v1096 = (((v179.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1094 as u64)) as *mut u32).write_unaligned(v1096.wrapping_sub(320u32));
												v1100 = cne_r(v632, splat(0u32 as u32));
												v1101 = and_r(v156, v1100);
												v1102 = any(&v1101);
												if v1102 {
													v1104 = v118.wrapping_add(360u64);
													(((v1104 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v635))[last(&v1101)] as u32));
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
		} else {
			return ;
		}
	}
}

/// `text_byte`, called.
pub(super) unsafe fn i344064bf6dedf0fd(cx: Cx, k: R<2>, a0: u64) -> i32 {
	let mut v0: R<2>;
	let mut v8: i32;
	let mut v9: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v30: R<2>;
	let mut v31: i32;
	let mut v35: u32;
	let mut v32: bool;
	let mut v40: i32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v51: i32;
	'b10: {
		'b5: {
			v0 = k;
			v8 = 0i32;
			v9 = R([vdupq_n_u32(0); 2]);
			v15 = a0.wrapping_add(36u64);
			v16 = (((v15 as u64)) as *const u32).read_unaligned();
			v17 = a0.wrapping_add(32u64);
			v18 = (((v17 as u64)) as *const u32).read_unaligned();
			if ((v16 == v18)) {
				v21 = a0.wrapping_add(24u64);
				v23 = i5b29967826b605ef(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, a0, v21, a0.wrapping_add(28u64));
				(((v17 as u64)) as *mut u32).write_unaligned((words2(v23)[last(&v0)] as u32));
				(((v15 as u64)) as *mut u32).write_unaligned(0u32);
				v26 = (((v17 as u64)) as *const u32).read_unaligned();
				if ((v26 == 0u32)) {
					(v30, v31) = (v9, (-1i64 as i32));
					break 'b5;
				} else {
					v35 = (((v17 as u64)) as *const u32).read_unaligned();
					if ((v35 == 4294967295u32)) {
						v40 = (-2i64 as i32);
						break 'b10;
					} else {
						(v30, v31) = (v0, v8);
						break 'b5;
					}
				}
			} else {
				(v30, v31) = (v0, v8);
				break 'b5;
			}
		}
		v32 = any(&v30);
		if v32 {
			v43 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v15 as u64)) as *const u32).read_unaligned();
			(((v15 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
			v51 = if any(&v30) { ((((v43.wrapping_shr(8u32.wrapping_mul(v44) as u32) & 255u32)) as i32)) } else { v31 };
			v40 = v51;
			break 'b10;
		} else {
			v40 = v31;
			break 'b10;
		}
	}
	return v40;
}

/// `src_written`, called.
pub(super) unsafe fn i348dd44e89e8ae42(cx: Cx, k: R<2>, a0: u64) -> bool {
	let mut v6: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `consolidate_header_items`'s chunk of every lane.
pub(super) unsafe fn i34c6f9419b809c88(cx: Cx) {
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
	i622a6d0ed8747c45(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_col`, called.
#[inline]
pub(super) unsafe fn i34db420003ca9aa4(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `wave_source_write_inner`, called.
pub(super) unsafe fn i34dcf3efcbaf4b9f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v50: u64;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v90: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v185: u64;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: u64;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u32;
	let mut v201: R<4>;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u32;
	let mut v208: u64;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	v10 = k;
	v50 = 0u64;
	v55 = (l64(a3)[first(&v10)] as u64);
	v57 = eq64(a3, splat64(v55 as u64));
	v58 = bic_r(v10, v57);
	v59 = any(&v58);
	if v59 {
		v61 = (cx.fp as u64 + 7936);
		v62 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v64 = (cx.fp as u64 + 41984);
		{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
		{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
		v67 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
		v69 = ceq_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v10, v69);
		v71 = bic_r(v10, v70);
		v72 = any(&v71);
		if v72 {
			'b7: {
				v76 = (words2(v67)[first(&v71)] as u32);
				v77 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v71, a5, a3, v76);
				v79 = lda_u32(add64(a3, splat64(12u64 as u64)), v71);
				v84 = bsl_w(v71, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v79), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v86 = lda_u32(add64(a3, splat64(16u64 as u64)), v71);
				v90 = bsl_w(v71, add64(splat64(a2 as u64), cat_w(mul_r(v67, v86), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v96 = mul64(cat_w(mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v98 = bsl_w(v71, add64(splat64(a4 as u64), v96), splat64(a4 as u64));
				v100 = bsl_w(v71, add64(splat64(a5 as u64), v96), splat64(a5 as u64));
				v103 = add_r(mul_r(sub_r(splat(a27 as u32), v77), splat(8u32 as u32)), a28);
				v104 = lda_u32(a3, v71);
				v109 = lda_u32(add64(v98, mul64(cat_w(add_r(splat(0u32 as u32), v104), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v71);
				v110 = cge_r(v103, v109);
				v111 = v110;
				v112 = bic_r(v71, v111);
				v113 = any(&v112);
				if v113 {
					v117 = lda_u32(add64(v100, splat64(360u64 as u64)), v112);
					v118 = cne_r(v117, splat(0u32 as u32));
					v119 = v118;
					v120 = bic_r(v112, v119);
					v122 = lda_u32(add64(v100, splat64(364u64 as u64)), v120);
					v125 = bsl_r(v112, orr_r(v118, cne_r(v122, splat(0u32 as u32))), v110);
					v128 = v125;
					break 'b7;
				} else {
					v128 = v110;
					break 'b7;
				}
			}
			v129 = v128;
			v130 = and_r(v71, v129);
			v131 = orr_r(v70, v130);
			v132 = bic_r(v71, v131);
			v133 = any(&v132);
			if v133 {
				v136 = lda_u32(add64(v84, splat64(0u64 as u64)), v132);
				v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v61, v136);
				v139 = lda_u32(add64(v84, splat64(4u64 as u64)), v132);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v61, v139);
				v142 = lda_u32(add64(v140, splat64(324u64 as u64)), v132);
				v149 = lda_u32(add64(v140, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v142, v103), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v132);
				v150 = lda_u32(v90, v132);
				v153 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = add64(v84, splat64(20u64 as u64));
					v161 = lda_u32(v160, v156);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v156, v61, v161);
					v163 = (words2(v150)[first(&v156)] as u32);
					v164 = i3977ec945cbe651d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v156, v137, v162, v140, v103, v163, 1u32);
					v166 = ceq_r(v164, splat(4294967295u32 as u32));
					v167 = and_r(v156, v166);
					v168 = orr_r(v155, v167);
					v169 = bic_r(v156, v168);
					v170 = any(&v169);
					if v170 {
						'b16: {
							v173 = fla(cx.fp as u64 + 21248, 48);
							v174 = add64(v84, splat64(24u64 as u64));
							v175 = lda_u32(v174, v169);
							v176 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v175);
							v178 = lda_u32(add64(v84, splat64(64u64 as u64)), v169);
							v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v178);
							v181 = lda_u32(add64(v90, splat64(12u64 as u64)), v169);
							v183 = lda_u32(add64(v90, splat64(8u64 as u64)), v169);
							v184 = fla(cx.fp as u64 + 22784, 48);
							v185 = (l64(v176)[first(&v169)] as u64);
							v187 = eq64(v176, splat64(v185 as u64));
							v188 = bic_r(v169, v187);
							v189 = (l64(v179)[first(&v169)] as u64);
							v191 = eq64(v179, splat64(v189 as u64));
							v192 = bic_r(v169, v191);
							v193 = orr_r(v188, v192);
							v194 = any(&v193);
							if v194 {
								v197 = (l64(v84)[first(&v169)] as u64);
								v198 = (words2(v181)[first(&v169)] as u32);
								v199 = (words2(v183)[first(&v169)] as u32);
								if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v197, v176, v179, 8u32, v198, v199);
								v201 = fla(cx.fp as u64 + 28160, 48);
								cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28160), &v169, 48);
								break 'b16;
							} else {
								v204 = (l64(v84)[first(&v169)] as u64);
								v205 = (words2(v181)[first(&v169)] as u32);
								v206 = (words2(v183)[first(&v169)] as u32);
								i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v204, v185, v189, 8u32, v205, v206);
								v208 = (cx.fp as u64 + 28160);
								cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v208 as u64); 8], &v169, 48);
								break 'b16;
							}
						}
						'b19: {
							cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 22784), &v169, 48);
							v212 = (words2(v150)[first(&v169)] as u32);
							v213 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v137, v140, v103, v212);
							v214 = v213;
							v215 = and_r(v169, v214);
							v216 = bic_r(v169, v214);
							v217 = any(&v215);
							if v217 {
								v220 = lda_u32(add64(v84, splat64(28u64 as u64)), v215);
								v221 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v215, v61, v220);
								v224 = v221;
								break 'b19;
							} else {
								v224 = splat64(v50 as u64);
								break 'b19;
							}
						}
						'b22: {
							v225 = any(&v216);
							if v225 {
								v228 = lda_u32(add64(v84, splat64(16u64 as u64)), v216);
								v229 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v216, v61, v228);
								v230 = bsl_w(v216, v229, v224);
								v233 = v230;
								break 'b22;
							} else {
								v233 = v224;
								break 'b22;
							}
						}
						v235 = lda_u32(add64(v84, splat64(8u64 as u64)), v169);
						v236 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v235);
						v238 = lda_u32(add64(v84, splat64(12u64 as u64)), v169);
						v239 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v238);
						v240 = lda_u32(v160, v169);
						v241 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v240);
						v242 = lda_u32(v174, v169);
						v243 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v242);
						v245 = ief8a76a18577d80f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, splat64(v61 as u64), v137, v236, v239, v241, v243, v173, v140, v103, v164, 1u32, v233, and_r(v149, splat(268435455u32 as u32)));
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
	} else {
		ieb6624667da0bcc5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v55, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `src_get`, called.
pub(super) unsafe fn i34f00f2170fa46b3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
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
						i2074724bea486bbf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v36, v37);
						v57 = fla(cx.fp as u64 + 29184, 80);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 29184), &v32, 80);
						break 'b11;
					} else {
						ibab1896d834fb1c5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, v39, a1, v43, v48);
						v61 = fla(cx.fp as u64 + 29184, 80);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 29184), &v32, 80);
						break 'b11;
					}
				}
				'b14: {
					cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 10240), &v32, 80);
					v65 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
					v66 = v65;
					v67 = and_r(v32, v66);
					v68 = bic_r(v32, v66);
					v69 = any(&v67);
					if v69 {
						v72 = lda_u32(add64(a0, splat64(192u64 as u64)), v67);
						v73 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
						v74 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v67, a0, v72, v73, a2);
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
			v22 = i5c355b2ceb0541f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i34f11e61ee891e47(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iafe6f2594a03c04f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = iee5cbac98c578766(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ch_rule_row`, called.
pub(super) unsafe fn i34f3ae61bb6b8b08(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = add64(a0, splat64(176u64 as u64));
				v12 = lda_u32(v11, v0);
				v13 = ceq_r(v12, splat(4294967295u32 as u32));
				v14 = v13;
				v15 = bic_r(v0, v14);
				v16 = any(&v15);
				if v16 {
					v22 = lda_u32(v11, v15);
					v23 = idb91565953ba9870(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v22);
					v25 = bsl_r(v15, cge_r(a1, v23), v13);
					v28 = v25;
					break 'b6;
				} else {
					v28 = v13;
					break 'b6;
				}
			}
			'b9: {
				v29 = v28;
				v30 = bic_r(v0, v29);
				v31 = any(&v30);
				if v31 {
					v33 = lda_u32(v11, v30);
					v34 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, v33, a1);
					v36 = bsl_r(v30, ceq_r(v34, R([vdupq_n_u32(0); 2])), v28);
					v39 = v36;
					break 'b9;
				} else {
					v39 = v28;
					break 'b9;
				}
			}
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, a1, splat(4294967295u32 as u32));
			v20 = v43;
			break 'b5;
		} else {
			v18 = i2ab09412c9a098ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v20 = v18;
			break 'b5;
		}
	}
	return v20;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i351dca0ead6e6460(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `delta_key_col`, called.
pub(super) unsafe fn i358e1b068912476f(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v14: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v55: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: u8;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v65: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v82: bool;
	let mut v85: bool;
	'b3: {
		v9 = k;
		v13 = false;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v55 = true;
						break 'b8;
					} else {
						v55 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v55 {
						(v36, v37, v38, v39) = (v9, 0u32, v13, v14);
						'l11: loop {
							'b17: {
								v40 = v18.wrapping_add(64u64);
								v43 = v40.wrapping_add(((v37.wrapping_mul(16u32) as u64)));
								v45 = (((base_on(&v36, (v43.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 > 0u32)) {
									v60 = (((base_on(&v36, (v43.wrapping_add(8u64) as u64)) as u64)) as *const u8).read_unaligned();
									if ((((v60 as u32)) == a1)) {
										v65 = if any(&v36) { true } else { v38 };
										v66 = orr_r(v39, v36);
										(v69, v70) = (v66, v65);
										break 'b17;
									} else {
										(v69, v70) = (v39, v38);
										break 'b17;
									}
								} else {
									(v69, v70) = (v39, v38);
									break 'b17;
								}
							}
							v71 = bic_r(v36, v69);
							v72 = any(&v71);
							if v72 {
								v75 = if any(&v71) { v37.wrapping_add(1u32) } else { v37 };
								if v72 {
									'b24: {
										v78 = (v75 < v33);
										if v78 {
											v82 = if any(&v71) { ((v75 < 4u32)) } else { v78 };
											v85 = v82;
											break 'b24;
										} else {
											v85 = v78;
											break 'b24;
										}
									}
									if v85 {
										(v36, v37, v38, v39) = (v71, v75, v70, v69);
										continue 'l11;
									} else {
										(v48, v49) = (v69, v70);
										break 'b12;
									}
								} else {
									(v48, v49) = (v69, v70);
									break 'b12;
								}
							} else {
								(v48, v49) = (v69, v70);
								break 'b12;
							}
						}
					} else {
						(v48, v49) = (v14, v13);
						break 'b12;
					}
				}
				v50 = bic_r(v9, v48);
				v51 = if any(&v50) { false } else { v49 };
				v29 = v51;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wv_mode`, called.
pub(super) unsafe fn i35c261fc99cd753c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<4>;
	'b5: {
		v6 = k;
		v26 = (l64(a0)[first(&v6)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v6, v28);
		v30 = (l64(a1)[first(&v6)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v6, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v6)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v6, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
				v46 = and_r(v45, splat(255u32 as u32));
				v49 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
				v50 = add_r(a5, splat(32u32 as u32));
				v53 = lda_u32(add64(a0, cat_w(v50, R([vdupq_n_u32(0); 2]))), v6);
				v54 = ceq_r(v53, splat(2u32 as u32));
				v56 = orr_r(v54, ceq_r(v53, splat(4u32 as u32)));
				v58 = orr_r(v56, ceq_r(v53, splat(5u32 as u32)));
				v59 = v58;
				v60 = and_r(v6, v59);
				v61 = any(&v60);
				if v61 {
					v67 = i54fa382dbfad5f57(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v60, a0, a1, a2, a3, a4, v50);
					v69 = bsl_r(v60, ne64(v67, a2), v58);
					v72 = v69;
					break 'b6;
				} else {
					v72 = v58;
					break 'b6;
				}
			}
			v73 = v72;
			v74 = and_r(v6, v73);
			v75 = 0u64.wrapping_shl(32u64 as u32);
			v76 = bic_r(v6, v74);
			v77 = any(&v76);
			if v77 {
				v80 = ceq_r(v46, splat(6u32 as u32));
				v81 = and_r(v76, v80);
				v82 = 1u64.wrapping_shl(32u64 as u32);
				v83 = bsl_w(v81, splat64(v82 as u64), splat64(v75 as u64));
				v84 = orr_r(v74, v81);
				v85 = bic_r(v76, v84);
				v86 = any(&v85);
				if v86 {
					'b13: {
						v89 = ceq_r(v46, splat(2u32 as u32));
						v90 = v89;
						v91 = bic_r(v85, v90);
						v92 = ceq_r(v46, splat(3u32 as u32));
						v93 = v92;
						v94 = bic_r(v91, v93);
						v100 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v91, bsl_r(v94, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
						v101 = add_r(a5, splat(48u32 as u32));
						v104 = lda_u32(add64(a0, cat_w(v100, R([vdupq_n_u32(0); 2]))), v85);
						v105 = ceq_r(v104, splat(2u32 as u32));
						v107 = orr_r(v105, ceq_r(v104, splat(4u32 as u32)));
						v110 = orr_r(v107, ceq_r(v104, splat(5u32 as u32)));
						v111 = and_r(v85, v110);
						v112 = any(&v111);
						if v112 {
							v115 = i54fa382dbfad5f57(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v111, a0, a1, a2, a3, a4, v100);
							v116 = lt64s(v115, splat64((0i64 as i64) as u64));
							v120 = orr_r(v116, ge64s(v115, cat_w(v49, R([vdupq_n_u32(0); 2]))));
							v121 = and_r(v111, v120);
							v122 = bsl_w(v121, splat64(v75 as u64), v83);
							v123 = orr_r(v84, v121);
							v124 = bic_r(v111, v123);
							v127 = bsl_w(v124, orr_r(splat64(v82 as u64), v115), v122);
							v128 = orr_r(v123, v124);
							(v131, v132) = (v128, v127);
							break 'b13;
						} else {
							(v131, v132) = (v84, v83);
							break 'b13;
						}
					}
					v133 = bic_r(v85, v131);
					v134 = any(&v133);
					if v134 {
						'b18: {
							v136 = orr_r(v89, v92);
							v137 = v136;
							v138 = and_r(v133, v137);
							v139 = any(&v138);
							if v139 {
								v144 = lda_u32(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v138);
								v145 = ceq_r(v144, splat(2u32 as u32));
								v147 = orr_r(v145, ceq_r(v144, splat(4u32 as u32)));
								v150 = bsl_r(v138, orr_r(v147, ceq_r(v144, splat(5u32 as u32))), v136);
								v153 = v150;
								break 'b18;
							} else {
								v153 = v136;
								break 'b18;
							}
						}
						'b21: {
							v154 = v153;
							v155 = and_r(v133, v154);
							v156 = any(&v155);
							if v156 {
								v158 = i54fa382dbfad5f57(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v155, a0, a1, a2, a3, a4, v101);
								v159 = lt64s(v158, splat64((0i64 as i64) as u64));
								v163 = orr_r(v159, ge64s(v158, cat_w(v49, R([vdupq_n_u32(0); 2]))));
								v164 = and_r(v155, v163);
								v165 = bsl_w(v164, splat64(v75 as u64), v132);
								v166 = orr_r(v131, v164);
								v167 = bic_r(v155, v166);
								v168 = 2u64.wrapping_shl(32u64 as u32);
								v171 = bsl_w(v167, orr_r(splat64(v168 as u64), v158), v165);
								v172 = orr_r(v166, v167);
								(v175, v176) = (v172, v171);
								break 'b21;
							} else {
								(v175, v176) = (v131, v132);
								break 'b21;
							}
						}
						v177 = bic_r(v133, v175);
						v179 = ceq_r(v49, splat(0u32 as u32));
						v180 = bic_r(v177, v179);
						v184 = bsl_w(v177, shl64(cat_w(bsl_r(v180, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v176);
						v65 = v184;
						break 'b5;
					} else {
						v65 = v132;
						break 'b5;
					}
				} else {
					v65 = v83;
					break 'b5;
				}
			} else {
				v65 = splat64(v75 as u64);
				break 'b5;
			}
		} else {
			v63 = i35de6ce75b5d9e50(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v26, v30, a2, v35, a4, a5);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `house_header_items_inner`, called.
pub(super) unsafe fn i35da85784288214c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_mode`, called.
pub(super) unsafe fn i35de6ce75b5d9e50(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v164: u32;
	let mut v167: R<4>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = (((a1.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ie8778a66a45d5746(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = ie8778a66a45d5746(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, splat64(((v33 as i64)) as u64)));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = ie8778a66a45d5746(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, splat64(((v33 as i64)) as u64)));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					'b22: {
						v159 = bic_r(v115, v157);
						if ((v33 == 0u32)) {
							v164 = 0u32;
							break 'b22;
						} else {
							v164 = 3u32;
							break 'b22;
						}
					}
					v167 = bsl_w(v159, splat64((((v164 as u64)).wrapping_shl(32u64 as u32)) as u64), v158);
					v69 = v167;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

