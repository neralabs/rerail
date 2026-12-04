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
pub(super) unsafe fn i491b0f321efc4fb5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v258: bool;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: bool;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v267: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v321: bool;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v281: R<1>;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u32;
	let mut v295: u32;
	let mut v296: bool;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v330: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v380: bool;
	let mut v306: R<1>;
	let mut v350: u64;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v354: bool;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v389: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v423: bool;
	let mut v315: R<1>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v445: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v375: R<1>;
	let mut v411: R<1>;
	let mut v458: u64;
	let mut v459: u32;
	let mut v460: u32;
	let mut v461: u32;
	let mut v462: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v484: bool;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v634: bool;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v607: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v658: R<1>;
	let mut v662: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v670: R<1>;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v673: R<2>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v701: u64;
	let mut v702: u32;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: bool;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v1108: u64;
	let mut v1110: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: bool;
	let mut v573: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v584: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v733: bool;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v1118: u64;
	let mut v590: u64;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: u32;
	let mut v594: u32;
	let mut v595: bool;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v603: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v1066: R<1>;
	let mut v600: R<1>;
	let mut v741: R<1>;
	let mut v746: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v781: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v793: R<2>;
	let mut v794: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v811: bool;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v813: R<1>;
	let mut v1062: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v855: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v824: R<1>;
	let mut v827: R<2>;
	let mut v828: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v866: R<1>;
	let mut v870: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v902: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v903: bool;
	let mut v982: bool;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: bool;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v922: R<1>;
	let mut v995: R<1>;
	let mut v999: R<1>;
	let mut v1003: R<1>;
	let mut v1007: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: bool;
	let mut v928: u64;
	let mut v929: u32;
	let mut v930: u32;
	let mut v931: u32;
	let mut v932: u32;
	let mut v933: bool;
	let mut v934: R<1>;
	let mut v937: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v1026: R<1>;
	let mut v1027: u64;
	let mut v1028: u32;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1031: u32;
	let mut v1032: bool;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1055: R<2>;
	let mut v1056: R<1>;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v949: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1040: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: bool;
	let mut v950: bool;
	let mut v1050: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: bool;
	let mut v958: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v970: R<1>;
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
					iba16eebb84aad2bc(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
					v161 = fla(cx.fp as u64 + 59904, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v140, 208);
					break 'b13;
				} else {
					ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v110);
					v165 = (cx.fp as u64 + 59904);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v165 as u64); 8], &v140, 208);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v140, 208);
			v170 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, splat(v170 as u32));
			v172 = i3e0a18aa9e5bc979(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
			v174 = lda_u32(add64(v171, splat64(484u64 as u64)), v140);
			v176 = lda_u32(add64(v171, splat64(480u64 as u64)), v140);
			v178 = lda_u32(add64(v171, splat64(488u64 as u64)), v140);
			v179 = add64(v171, splat64(504u64 as u64));
			v180 = lda_u32(v179, v140);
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
								v197 = lda_u32(add64(v171, cat_w(v194, R([vdupq_n_u32(0); 1]))), v189);
								v201 = lda_u32(add64(v171, cat_w(add_r(v194, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v189);
								v205 = lda_u32(add64(v171, cat_w(add_r(v194, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v189);
								v206 = ceq_r(v205, splat(0u32 as u32));
								v209 = and_r(v206, cgt_r(v201, splat(0u32 as u32)));
								v210 = and_r(v189, v209);
								v211 = any(&v210);
								if v211 {
									'b30: {
										v218 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v197)), R([vdupq_n_u32(0); 1]))), v210);
										v222 = lda_u32(add64(v171, cat_w(add_r(v218, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v210);
										v223 = cne_r(v222, splat(0u32 as u32));
										v224 = v223;
										v225 = and_r(v210, v224);
										v226 = any(&v225);
										if v226 {
											v242 = (l64(v171)[first(&v225)] as u64);
											v243 = (words1(v218)[first(&v225)] as u32);
											v244 = i2a0c3f557608b1c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v225, v242, v243);
											v245 = bsl_r(v225, splat(if v244 { u32::MAX } else { 0 }), v223);
											v248 = v245;
											break 'b30;
										} else {
											v248 = v223;
											break 'b30;
										}
									}
									v249 = bsl_r(v210, v248, splat(if false { u32::MAX } else { 0 }));
									v229 = v249;
									break 'b26;
								} else {
									v229 = splat(if false { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							v232 = add64(v171, cat_w(add_r(v194, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v233 = v229;
							v234 = and_r(v189, v233);
							v235 = bic_r(v189, v233);
							v237 = bsl_r(v235, splat(0u32 as u32), bsl_r(v234, splat(1u32 as u32), v184));
							sta_u32(v232, v189, v237);
							v239 = bic_r(v189, v139);
							v240 = any(&v239);
							if v240 {
								v252 = bsl_r(v239, add_r(v183, splat(1u32 as u32)), v183);
								(v182, v183, v184) = (v239, v252, v237);
								continue 'l14;
							} else {
								(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
								break 'b19;
							}
						} else {
							(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
							break 'b19;
						}
					} else {
						(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b29: {
						v258 = any(&v255);
						if v258 {
							v261 = clt_r(v256, v172);
							v262 = and_r(v255, v261);
							v263 = any(&v262);
							if v263 {
								'b37: {
									v267 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v256));
									v270 = add64(v171, cat_w(add_r(v267, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
									v271 = lda_u32(v270, v262);
									v273 = cne_r(and_r(v271, splat(1u32 as u32)), splat(0u32 as u32));
									v274 = v273;
									v275 = and_r(v262, v274);
									v276 = any(&v275);
									if v276 {
										v281 = lda_u32(add64(v171, cat_w(v267, R([vdupq_n_u32(0); 1]))), v275);
										v286 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v281)), R([vdupq_n_u32(0); 1]))), v275);
										v290 = lda_u32(add64(v171, cat_w(add_r(v286, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v275);
										v291 = bsl_r(v275, v290, v257);
										v292 = (l64(v171)[first(&v275)] as u64);
										v293 = (words1(v172)[first(&v275)] as u32);
										v294 = (words1(v178)[first(&v275)] as u32);
										v295 = (words1(v291)[first(&v275)] as u32);
										v296 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v275, v292, v293, v294, v295, v295);
										v297 = bsl_r(v275, splat(if v296 { u32::MAX } else { 0 }), v273);
										(v300, v301) = (v297, v291);
										break 'b37;
									} else {
										(v300, v301) = (v273, v257);
										break 'b37;
									}
								}
								'b47: {
									v302 = v300;
									v303 = and_r(v262, v302);
									v304 = any(&v303);
									if v304 {
										v306 = lda_u32(v270, v303);
										sta_u32(v270, v303, orr_r(v306, splat(2u32 as u32)));
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v311 = bic_r(v262, v139);
								v312 = any(&v311);
								if v312 {
									v315 = bsl_r(v311, add_r(v256, splat(1u32 as u32)), v256);
									(v255, v256, v257) = (v311, v315, v301);
									continue 'l19;
								} else {
									(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b29;
								}
							} else {
								(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b29;
							}
						} else {
							(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b29;
						}
					}
					'l29: loop {
						'b40: {
							v321 = any(&v318);
							if v321 {
								v324 = clt_r(v319, v172);
								v325 = and_r(v318, v324);
								v326 = any(&v325);
								if v326 {
									'b48: {
										v330 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v319));
										v334 = lda_u32(add64(v171, cat_w(add_r(v330, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v325);
										v335 = ceq_r(v334, splat(0u32 as u32));
										v336 = v335;
										v337 = and_r(v325, v336);
										v341 = lda_u32(add64(v171, cat_w(add_r(v330, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v337);
										v344 = bsl_r(v325, and_r(v335, cgt_r(v341, splat(0u32 as u32))), v320);
										v345 = v344;
										v346 = and_r(v325, v345);
										v347 = any(&v346);
										if v347 {
											v350 = (l64(v171)[first(&v346)] as u64);
											v351 = (words1(v172)[first(&v346)] as u32);
											v352 = (words1(v178)[first(&v346)] as u32);
											v353 = (words1(v319)[first(&v346)] as u32);
											v354 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v346, v350, v351, v352, v353);
											v355 = bsl_r(v346, splat(if v354 { u32::MAX } else { 0 }), v344);
											v358 = v355;
											break 'b48;
										} else {
											v358 = v344;
											break 'b48;
										}
									}
									'b60: {
										v359 = v358;
										v360 = and_r(v325, v359);
										v361 = any(&v360);
										if v361 {
											v365 = add64(v171, cat_w(add_r(v330, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
											v366 = lda_u32(v365, v360);
											sta_u32(v365, v360, orr_r(v366, splat(8u32 as u32)));
											break 'b60;
										} else {
											break 'b60;
										}
									}
									v371 = bic_r(v325, v139);
									v372 = any(&v371);
									if v372 {
										v375 = bsl_r(v371, add_r(v319, splat(1u32 as u32)), v319);
										(v318, v319, v320) = (v371, v375, v344);
										continue 'l29;
									} else {
										(v378, v379) = (v140, splat(0u32 as u32));
										break 'b40;
									}
								} else {
									(v378, v379) = (v140, splat(0u32 as u32));
									break 'b40;
								}
							} else {
								(v378, v379) = (v140, splat(0u32 as u32));
								break 'b40;
							}
						}
						'l40: loop {
							'b51: {
								v380 = any(&v378);
								if v380 {
									v383 = clt_r(v379, v172);
									v384 = and_r(v378, v383);
									v385 = any(&v384);
									if v385 {
										'b61: {
											v389 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v379));
											v393 = lda_u32(add64(v171, cat_w(add_r(v389, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v384);
											v396 = cne_r(and_r(v393, splat(8u32 as u32)), splat(0u32 as u32));
											v397 = and_r(v384, v396);
											v398 = any(&v397);
											if v398 {
												sta_u32(add64(v171, cat_w(add_r(v389, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v397, splat(9u32 as u32));
												break 'b61;
											} else {
												break 'b61;
											}
										}
										v407 = bic_r(v384, v139);
										v408 = any(&v407);
										if v408 {
											v411 = bsl_r(v407, add_r(v379, splat(1u32 as u32)), v379);
											(v378, v379) = (v407, v411);
											continue 'l40;
										} else {
											(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b51;
										}
									} else {
										(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b51;
									}
								} else {
									(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									break 'b51;
								}
							}
							'l51: loop {
								'b64: {
									v423 = any(&v414);
									if v423 {
										v432 = clt_r(v415, v172);
										v433 = and_r(v414, v432);
										v434 = any(&v433);
										if v434 {
											'b74: {
												v438 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v415));
												v441 = lda_u32(add64(v171, cat_w(v438, R([vdupq_n_u32(0); 1]))), v433);
												v445 = lda_u32(add64(v171, cat_w(add_r(v438, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v433);
												v449 = lda_u32(add64(v171, cat_w(add_r(v438, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v433);
												v451 = cne_r(v449, splat(0u32 as u32));
												v452 = and_r(v433, v451);
												v453 = bic_r(v433, v452);
												v454 = bic_r(v453, v139);
												v455 = any(&v454);
												if v455 {
													v458 = (l64(v171)[first(&v454)] as u64);
													v459 = (words1(v172)[first(&v454)] as u32);
													v460 = (words1(v178)[first(&v454)] as u32);
													v461 = (words1(v415)[first(&v454)] as u32);
													v462 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v454, v458, v459, v460, v461);
													(v475, v476, v477, v478, v479, v480, v481, v482, v483) = (v454, splat(0u32 as u32), v416, v417, v418, v419, v420, v421, v422);
													'l73: loop {
														v484 = any(&v475);
														if v484 {
															v487 = clt_r(v476, v445);
															v488 = and_r(v475, v487);
															v489 = any(&v488);
															if v489 {
																'b93: {
																	v497 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), add_r(v441, v476))), R([vdupq_n_u32(0); 1]))), v488);
																	v501 = lda_u32(add64(v171, cat_w(add_r(v497, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v488);
																	v503 = ceq_r(v501, splat(0u32 as u32));
																	v504 = and_r(v488, v503);
																	v505 = bsl_r(v504, splat(0u32 as u32), v477);
																	v506 = bic_r(v488, v504);
																	v508 = ceq_r(v501, splat(2u32 as u32));
																	v509 = and_r(v506, v508);
																	v510 = bsl_r(v509, splat(3u32 as u32), v505);
																	v511 = orr_r(v504, v509);
																	v512 = bic_r(v506, v511);
																	v516 = lda_u32(add64(v171, cat_w(add_r(v497, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v512);
																	v518 = ceq_r(v516, splat(4294967295u32 as u32));
																	v519 = and_r(v512, v518);
																	v520 = bic_r(v512, v518);
																	v522 = bsl_r(v520, splat(2u32 as u32), bsl_r(v519, splat(1u32 as u32), v478));
																	v523 = bsl_r(v512, v522, v510);
																	if v462 {
																		v527 = bsl_r(v488, ceq_r(v523, splat(3u32 as u32)), splat(if v462 { u32::MAX } else { 0 }));
																		v530 = v527;
																		break 'b93;
																	} else {
																		v530 = splat(if v462 { u32::MAX } else { 0 });
																		break 'b93;
																	}
																}
																'b104: {
																	v531 = v530;
																	v532 = and_r(v488, v531);
																	v533 = bic_r(v488, v532);
																	v534 = bic_r(v533, v139);
																	v535 = any(&v534);
																	if v535 {
																		'b111: {
																			v538 = ceq_r(v523, splat(0u32 as u32));
																			v539 = and_r(v534, v538);
																			v540 = bic_r(v534, v538);
																			v542 = bsl_r(v539, add_r(v479, splat(1u32 as u32)), v479);
																			v544 = ceq_r(v523, splat(1u32 as u32));
																			v545 = and_r(v540, v544);
																			v546 = bic_r(v540, v544);
																			v548 = bsl_r(v545, add_r(v480, splat(1u32 as u32)), v480);
																			v549 = ceq_r(v523, splat(2u32 as u32));
																			v550 = v549;
																			v551 = and_r(v546, v550);
																			v552 = bic_r(v546, v550);
																			v554 = bsl_r(v551, add_r(v481, splat(1u32 as u32)), v481);
																			v556 = bsl_r(v552, add_r(v482, splat(1u32 as u32)), v482);
																			v557 = and_r(v534, v550);
																			v558 = any(&v557);
																			if v558 {
																				'b118: {
																					v573 = lda_u32(add64(v171, cat_w(add_r(add_r(v497, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v557);
																					v577 = lda_u32(add64(v171, cat_w(add_r(v497, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v557);
																					v578 = ceq_r(v573, v577);
																					v579 = v578;
																					v580 = bic_r(v557, v579);
																					v581 = any(&v580);
																					if v581 {
																						v590 = (l64(v171)[first(&v580)] as u64);
																						v591 = (words1(v172)[first(&v580)] as u32);
																						v592 = (words1(v178)[first(&v580)] as u32);
																						v593 = (words1(v573)[first(&v580)] as u32);
																						v594 = (words1(v577)[first(&v580)] as u32);
																						v595 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v580, v590, v591, v592, v593, v594);
																						v596 = bsl_r(v580, splat(if v595 { u32::MAX } else { 0 }), v578);
																						v599 = v596;
																						break 'b118;
																					} else {
																						v599 = v578;
																						break 'b118;
																					}
																				}
																				v600 = bsl_r(v557, v599, v549);
																				v584 = v600;
																				break 'b111;
																			} else {
																				v584 = v549;
																				break 'b111;
																			}
																		}
																		v585 = v584;
																		v586 = and_r(v534, v585);
																		v588 = bsl_r(v586, add_r(v483, splat(1u32 as u32)), v483);
																		(v561, v562, v563, v564, v565) = (v542, v548, v554, v556, v588);
																		break 'b104;
																	} else {
																		(v561, v562, v563, v564, v565) = (v479, v480, v481, v482, v483);
																		break 'b104;
																	}
																}
																v566 = bic_r(v488, v139);
																v567 = any(&v566);
																if v567 {
																	v603 = bsl_r(v566, add_r(v476, splat(1u32 as u32)), v476);
																	(v475, v476, v477, v478, v479, v480, v481, v482, v483) = (v566, v603, v523, v522, v561, v562, v563, v564, v565);
																	continue 'l73;
																} else {
																	(v465, v466, v467, v468, v469, v470, v471) = (v523, v522, v561, v562, v563, v564, v565);
																	break 'b74;
																}
															} else {
																(v465, v466, v467, v468, v469, v470, v471) = (v477, v478, v479, v480, v481, v482, v483);
																break 'b74;
															}
														} else {
															(v465, v466, v467, v468, v469, v470, v471) = (v477, v478, v479, v480, v481, v482, v483);
															break 'b74;
														}
													}
												} else {
													(v465, v466, v467, v468, v469, v470, v471) = (v416, v417, v418, v419, v420, v421, v422);
													break 'b74;
												}
											}
											v472 = bic_r(v433, v139);
											v473 = any(&v472);
											if v473 {
												v607 = bsl_r(v472, add_r(v415, splat(1u32 as u32)), v415);
												(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v472, v607, v465, v466, v467, v468, v469, v470, v471);
												continue 'l51;
											} else {
												(v425, v426, v427, v428, v429) = (v467, v468, v469, v471, v470);
												break 'b64;
											}
										} else {
											(v425, v426, v427, v428, v429) = (v418, v419, v420, v422, v421);
											break 'b64;
										}
									} else {
										(v425, v426, v427, v428, v429) = (v418, v419, v420, v422, v421);
										break 'b64;
									}
								}
								if v141 {
									v611 = add_r(v180, mul_r(splat(4u32 as u32), v425));
									v613 = add_r(v611, mul_r(splat(4u32 as u32), v426));
									v615 = add_r(v613, mul_r(splat(4u32 as u32), v427));
									(v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v140, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v428, splat(0u32 as u32), splat(0u32 as u32));
									'l75: loop {
										'b86: {
											v634 = any(&v618);
											if v634 {
												v645 = clt_r(v619, v172);
												v646 = and_r(v618, v645);
												v647 = any(&v646);
												if v647 {
													'b94: {
														v651 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v619));
														v654 = lda_u32(add64(v171, cat_w(v651, R([vdupq_n_u32(0); 1]))), v646);
														v658 = lda_u32(add64(v171, cat_w(add_r(v651, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v646);
														v662 = lda_u32(add64(v171, cat_w(add_r(v651, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v646);
														v664 = cne_r(v662, splat(0u32 as u32));
														v665 = and_r(v646, v664);
														v666 = any(&v665);
														if v666 {
															v670 = bsl_r(v665, add_r(v620, splat(1u32 as u32)), v620);
															v671 = fla(cx.fp as u64 + 20144, 208);
															v672 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v673 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v665, v93, v672, v619, splat(0u32 as u32));
															v674 = lo::<1, 2>(v673);
															v675 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v676 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v665, v93, v675, v619, splat(1u32 as u32));
															v677 = lo::<1, 2>(v676);
															v678 = ceq_r(v621, splat(0u32 as u32));
															v680 = orr_r(v678, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v674.0[r]), vreinterpretq_s32_u32(v622.0[r])))));
															v681 = ceq_r(v674, v622);
															v685 = orr_r(v680, and_r(v681, clt_r(v677, v623)));
															v686 = and_r(v665, v685);
															v687 = bsl_r(v686, v674, v622);
															v688 = bsl_r(v686, v677, v623);
															v689 = bsl_r(v686, v662, v621);
															(v692, v693, v694, v695, v696) = (v665, v670, v689, v687, v688);
															break 'b94;
														} else {
															(v692, v693, v694, v695, v696) = (v60, v620, v621, v622, v623);
															break 'b94;
														}
													}
													'b106: {
														v697 = bic_r(v646, v692);
														v698 = bic_r(v697, v139);
														v699 = any(&v698);
														if v699 {
															v701 = (l64(v171)[first(&v698)] as u64);
															v702 = (words1(v172)[first(&v698)] as u32);
															v703 = (words1(v178)[first(&v698)] as u32);
															v704 = (words1(v619)[first(&v698)] as u32);
															v705 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v698, v701, v702, v703, v704);
															(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v698, splat(0u32 as u32), v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
															'l105: loop {
																v733 = any(&v721);
																if v733 {
																	v736 = clt_r(v722, v658);
																	v737 = and_r(v721, v736);
																	v738 = any(&v737);
																	if v738 {
																		'b123: {
																			v741 = add_r(v654, v722);
																			v746 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v741)), R([vdupq_n_u32(0); 1]))), v737);
																			v750 = lda_u32(add64(v171, cat_w(add_r(v746, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v737);
																			v751 = add_r(v746, splat(48u32 as u32));
																			v755 = lda_u32(add64(v171, cat_w(add_r(v746, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v737);
																			v757 = ceq_r(v755, splat(0u32 as u32));
																			v758 = and_r(v737, v757);
																			v759 = bsl_r(v758, splat(0u32 as u32), v723);
																			v760 = bic_r(v737, v758);
																			v762 = ceq_r(v755, splat(2u32 as u32));
																			v763 = and_r(v760, v762);
																			v764 = bsl_r(v763, splat(3u32 as u32), v759);
																			v765 = orr_r(v758, v763);
																			v766 = bic_r(v760, v765);
																			v770 = lda_u32(add64(v171, cat_w(add_r(v746, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v766);
																			v772 = ceq_r(v770, splat(4294967295u32 as u32));
																			v773 = and_r(v766, v772);
																			v774 = bic_r(v766, v772);
																			v776 = bsl_r(v774, splat(2u32 as u32), bsl_r(v773, splat(1u32 as u32), v724));
																			v777 = bsl_r(v766, v776, v764);
																			if v705 {
																				v781 = bsl_r(v737, ceq_r(v777, splat(3u32 as u32)), splat(if v705 { u32::MAX } else { 0 }));
																				v784 = v781;
																				break 'b123;
																			} else {
																				v784 = splat(if v705 { u32::MAX } else { 0 });
																				break 'b123;
																			}
																		}
																		'b127: {
																			v785 = v784;
																			v786 = and_r(v737, v785);
																			v787 = bic_r(v737, v786);
																			v788 = bic_r(v787, v139);
																			v789 = any(&v788);
																			if v789 {
																				v793 = add64(v171, cat_w(add_r(v746, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																				v794 = lda_u32(v793, v788);
																				(v808, v809, v810) = (v788, splat(0u32 as u32), splat(4294967295u32 as u32));
																				'l126: loop {
																					'b134: {
																						v811 = any(&v808);
																						if v811 {
																							v839 = clt_r(v809, splat(8u32 as u32));
																							v842 = and_r(v839, ceq_r(v810, splat(4294967295u32 as u32)));
																							v843 = and_r(v808, v842);
																							v844 = any(&v843);
																							if v844 {
																								v847 = cne_r(v794, splat(0u32 as u32));
																								v848 = v847;
																								v849 = and_r(v843, v848);
																								v855 = lda_u32(add64(v171, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v809))), R([vdupq_n_u32(0); 1]))), v849);
																								v858 = and_r(v847, ceq_r(v855, v794));
																								v859 = and_r(v843, v858);
																								v860 = bsl_r(v859, v809, v810);
																								v861 = bic_r(v843, v139);
																								v862 = any(&v861);
																								if v862 {
																									v866 = bsl_r(v861, add_r(v809, splat(1u32 as u32)), v809);
																									(v808, v809, v810) = (v861, v866, v860);
																									continue 'l126;
																								} else {
																									v813 = v860;
																									break 'b134;
																								}
																							} else {
																								v813 = v810;
																								break 'b134;
																							}
																						} else {
																							v813 = v810;
																							break 'b134;
																						}
																					}
																					'b139: {
																						sta_u32(add64(v171, cat_w(add_r(v746, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v788, v813);
																						v818 = ceq_r(v813, splat(4294967295u32 as u32));
																						v819 = ceq_r(v777, splat(0u32 as u32));
																						v821 = and_r(v818, v819);
																						v822 = and_r(v788, v821);
																						v824 = bsl_r(v822, add_r(v725, splat(1u32 as u32)), v725);
																						v827 = add64(v171, cat_w(add_r(v746, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
																						v828 = lda_u32(v827, v788);
																						v830 = cgt_r(v828, v726);
																						v831 = and_r(v788, v830);
																						v832 = lda_u32(v827, v831);
																						v833 = bsl_r(v831, v832, v726);
																						v834 = v819;
																						v835 = and_r(v788, v834);
																						v836 = bic_r(v788, v834);
																						v837 = any(&v835);
																						if v837 {
																							v870 = bsl_r(v835, add_r(v727, splat(1u32 as u32)), v727);
																							sta_u32(add64(v171, cat_w(add_r(v180, mul_r(splat(4u32 as u32), v727)), R([vdupq_n_u32(0); 1]))), v835, v741);
																							v878 = v870;
																							break 'b139;
																						} else {
																							v878 = v727;
																							break 'b139;
																						}
																					}
																					'b144: {
																						v879 = any(&v836);
																						if v879 {
																							'b145: {
																								v882 = ceq_r(v777, splat(1u32 as u32));
																								v883 = and_r(v836, v882);
																								v884 = bic_r(v836, v882);
																								v885 = any(&v883);
																								if v885 {
																									v894 = bsl_r(v883, add_r(v728, splat(1u32 as u32)), v728);
																									sta_u32(add64(v171, cat_w(add_r(v611, mul_r(splat(4u32 as u32), v728)), R([vdupq_n_u32(0); 1]))), v883, v741);
																									v902 = v894;
																									break 'b145;
																								} else {
																									v902 = v728;
																									break 'b145;
																								}
																							}
																							v903 = any(&v884);
																							if v903 {
																								'b158: {
																									v905 = ceq_r(v777, splat(2u32 as u32));
																									v906 = v905;
																									v907 = and_r(v884, v906);
																									v908 = any(&v907);
																									if v908 {
																										'b163: {
																											v914 = lda_u32(add64(v171, cat_w(add_r(v751, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v907);
																											v915 = lda_u32(v793, v907);
																											v916 = ceq_r(v914, v915);
																											v917 = v916;
																											v918 = bic_r(v907, v917);
																											v919 = any(&v918);
																											if v919 {
																												v928 = (l64(v171)[first(&v918)] as u64);
																												v929 = (words1(v172)[first(&v918)] as u32);
																												v930 = (words1(v178)[first(&v918)] as u32);
																												v931 = (words1(v914)[first(&v918)] as u32);
																												v932 = (words1(v915)[first(&v918)] as u32);
																												v933 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v918, v928, v929, v930, v931, v932);
																												v934 = bsl_r(v918, splat(if v933 { u32::MAX } else { 0 }), v916);
																												v937 = v934;
																												break 'b163;
																											} else {
																												v937 = v916;
																												break 'b163;
																											}
																										}
																										v938 = bsl_r(v907, v937, v905);
																										v922 = v938;
																										break 'b158;
																									} else {
																										v922 = v905;
																										break 'b158;
																									}
																								}
																								'b167: {
																									v923 = v922;
																									v924 = and_r(v884, v923);
																									v925 = bic_r(v884, v923);
																									v926 = any(&v924);
																									if v926 {
																										v941 = bsl_r(v924, add_r(v729, splat(1u32 as u32)), v729);
																										sta_u32(add64(v171, cat_w(add_r(v613, mul_r(splat(4u32 as u32), v729)), R([vdupq_n_u32(0); 1]))), v924, v741);
																										v949 = v941;
																										break 'b167;
																									} else {
																										v949 = v729;
																										break 'b167;
																									}
																								}
																								v950 = any(&v925);
																								if v950 {
																									'b174: {
																										v952 = and_r(v925, v906);
																										v953 = bic_r(v925, v906);
																										v954 = any(&v952);
																										if v954 {
																											v958 = bsl_r(v952, add_r(v730, splat(1u32 as u32)), v730);
																											sta_u32(add64(v171, cat_w(add_r(v613, mul_r(splat(4u32 as u32), v730)), R([vdupq_n_u32(0); 1]))), v952, v741);
																											v966 = v958;
																											break 'b174;
																										} else {
																											v966 = v730;
																											break 'b174;
																										}
																									}
																									v967 = any(&v953);
																									if v967 {
																										v970 = bsl_r(v953, add_r(v731, splat(1u32 as u32)), v731);
																										sta_u32(add64(v171, cat_w(add_r(v615, mul_r(splat(4u32 as u32), v731)), R([vdupq_n_u32(0); 1]))), v953, v741);
																										(v888, v889, v890, v891) = (v902, v949, v966, v970);
																										break 'b144;
																									} else {
																										(v888, v889, v890, v891) = (v902, v949, v966, v731);
																										break 'b144;
																									}
																								} else {
																									(v888, v889, v890, v891) = (v902, v949, v730, v731);
																									break 'b144;
																								}
																							} else {
																								(v888, v889, v890, v891) = (v902, v729, v730, v731);
																								break 'b144;
																							}
																						} else {
																							(v888, v889, v890, v891) = (v728, v729, v730, v731);
																							break 'b144;
																						}
																					}
																					(v978, v979, v980, v981) = (v788, splat(0u32 as u32), v751, v732);
																					'l146: loop {
																						'b155: {
																							v982 = any(&v978);
																							if v982 {
																								v988 = clt_r(v979, v750);
																								v989 = and_r(v978, v988);
																								v990 = any(&v989);
																								if v990 {
																									'b166: {
																										v995 = lda_u32(add64(v171, cat_w(v980, R([vdupq_n_u32(0); 1]))), v989);
																										v999 = lda_u32(add64(v171, cat_w(add_r(v980, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v989);
																										v1003 = lda_u32(add64(v171, cat_w(add_r(v980, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v989);
																										v1007 = lda_u32(add64(v171, cat_w(add_r(v980, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v989);
																										v1011 = lda_u32(add64(v171, cat_w(add_r(v980, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v989);
																										v1012 = cne_r(v995, splat(5u32 as u32));
																										v1014 = and_r(v1012, cne_r(v995, splat(7u32 as u32)));
																										v1017 = and_r(v1014, ceq_r(and_r(v1007, splat(255u32 as u32)), splat(255u32 as u32)));
																										v1019 = and_r(v1017, cne_r(v1011, splat(0u32 as u32)));
																										v1020 = v1019;
																										v1021 = and_r(v989, v1020);
																										v1022 = any(&v1021);
																										if v1022 {
																											v1026 = orr_r(v1003, R(core::array::from_fn(|r| vshlq_u32(v1011.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																											v1027 = (l64(v171)[first(&v1021)] as u64);
																											v1028 = (words1(v174)[first(&v1021)] as u32);
																											v1029 = (words1(v176)[first(&v1021)] as u32);
																											v1030 = (words1(v999)[first(&v1021)] as u32);
																											v1031 = (words1(v1026)[first(&v1021)] as u32);
																											v1032 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1021, v1027, v1028, v1029, v1030, v1031);
																											v1033 = bsl_r(v1021, splat(if v1032 { u32::MAX } else { 0 }), v1019);
																											v1036 = v1033;
																											break 'b166;
																										} else {
																											v1036 = v1019;
																											break 'b166;
																										}
																									}
																									v1037 = v1036;
																									v1038 = and_r(v989, v1037);
																									v1040 = bsl_r(v1038, add_r(v981, splat(1u32 as u32)), v981);
																									v1045 = bsl_r(v989, add_r(v980, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1003)))), v980);
																									v1046 = bic_r(v989, v139);
																									v1047 = any(&v1046);
																									if v1047 {
																										v1050 = bsl_r(v1046, add_r(v979, splat(1u32 as u32)), v979);
																										(v978, v979, v980, v981) = (v1046, v1050, v1045, v1040);
																										continue 'l146;
																									} else {
																										(v984, v985) = (v1045, v1040);
																										break 'b155;
																									}
																								} else {
																									(v984, v985) = (v980, v981);
																									break 'b155;
																								}
																							} else {
																								(v984, v985) = (v980, v981);
																								break 'b155;
																							}
																						}
																						if v705 {
																							v1055 = add64(v171, cat_w(add_r(v984, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
																							v1056 = lda_u32(v1055, v788);
																							sta_u32(v1055, v788, orr_r(v1056, splat(16777216u32 as u32)));
																							(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v985);
																							break 'b127;
																						} else {
																							(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v985);
																							break 'b127;
																						}
																					}
																				}
																			} else {
																				(v797, v798, v799, v800, v801, v802, v803, v804) = (v725, v726, v727, v728, v729, v730, v731, v732);
																				break 'b127;
																			}
																		}
																		v805 = bic_r(v737, v139);
																		v806 = any(&v805);
																		if v806 {
																			v1062 = bsl_r(v805, add_r(v722, splat(1u32 as u32)), v722);
																			(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v805, v1062, v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																			continue 'l105;
																		} else {
																			(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																			break 'b106;
																		}
																	} else {
																		(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																		break 'b106;
																	}
																} else {
																	(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																	break 'b106;
																}
															}
														} else {
															(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
															break 'b106;
														}
													}
													v718 = bic_r(v646, v139);
													v719 = any(&v718);
													if v719 {
														v1066 = bsl_r(v718, add_r(v619, splat(1u32 as u32)), v619);
														(v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v718, v1066, v693, v694, v695, v696, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717);
														continue 'l75;
													} else {
														(v636, v637, v638, v639, v640, v641, v642) = (v717, v693, v711, v710, v694, v695, v696);
														break 'b86;
													}
												} else {
													(v636, v637, v638, v639, v640, v641, v642) = (v633, v620, v627, v626, v621, v622, v623);
													break 'b86;
												}
											} else {
												(v636, v637, v638, v639, v640, v641, v642) = (v633, v620, v627, v626, v621, v622, v623);
												break 'b86;
											}
										}
										if v141 {
											'b101: {
												sta_u32(add64(v171, splat64(476u64 as u64)), v140, v636);
												sta_u32(add64(v171, splat64(460u64 as u64)), v140, v637);
												sta_u32(add64(v171, splat64(496u64 as u64)), v140, v638);
												sta_u32(add64(v171, splat64(500u64 as u64)), v140, v425);
												sta_u32(v179, v140, v180);
												sta_u32(add64(v171, splat64(512u64 as u64)), v140, v426);
												sta_u32(add64(v171, splat64(516u64 as u64)), v140, v611);
												sta_u32(add64(v171, splat64(520u64 as u64)), v140, v427);
												sta_u32(add64(v171, splat64(524u64 as u64)), v140, v613);
												sta_u32(add64(v171, splat64(528u64 as u64)), v140, v429);
												sta_u32(add64(v171, splat64(532u64 as u64)), v140, v615);
												sta_u32(add64(v171, splat64(508u64 as u64)), v140, v639);
												sta_u32(add64(v171, splat64(536u64 as u64)), v140, v428);
												v1095 = cne_r(v640, splat(0u32 as u32));
												v1096 = and_r(v140, v1095);
												v1097 = any(&v1096);
												if v1097 {
													sta_u32(add64(v171, splat64(464u64 as u64)), v1096, v640);
													sta_u32(add64(v171, splat64(468u64 as u64)), v1096, v641);
													sta_u32(add64(v171, splat64(472u64 as u64)), v1096, v642);
													break 'b101;
												} else {
													break 'b101;
												}
											}
											v1108 = v118.wrapping_add(408u64);
											v1110 = lda_u32(add64(v171, splat64(492u64 as u64)), v140);
											(((v1108 as u64)) as *mut u32).write_unaligned((words1(sub_r(v1110, splat(320u32 as u32)))[last(&v140)] as u32));
											v1114 = cne_r(v637, splat(0u32 as u32));
											v1115 = and_r(v140, v1114);
											v1116 = any(&v1115);
											if v1116 {
												v1118 = v118.wrapping_add(360u64);
												(((v1118 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v640))[last(&v1115)] as u32));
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

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4951454fd860b3ee(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v67: u32;
	let mut v69: bool;
	let mut v132: u32;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	'b3: {
		v2 = k;
		v8 = 0u32;
		v20 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v20 as u64) as *mut u8, 16); }
		v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v23 as u32));
		v25 = fla(cx.fp as u64 + 6912, 144);
		v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v28 = fla(cx.fp as u64 + 11520, 80);
		v29 = (l64(a0)[first(&v2)] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v2, v31);
		v33 = any(&v32);
		if v33 {
			ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v27 as u32));
			v36 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		} else {
			i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v29, splat(v27 as u32));
			v40 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v44 = fla(cx.fp as u64 + 7008, 144);
	v45 = (cx.fp as u64 + 6152);
	v46 = (((v45 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v46 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	(v49, v50) = (0u32, v8);
	'l4: loop {
		'b9: {
			v51 = add64(v25, splat64(80u64 as u64));
			v53 = ((v49 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			v55 = (((v45 as u64)) as *const u32).read_unaligned();
			v57 = splat(if ((v49 < v55)) { u32::MAX } else { 0 });
			v58 = and_r(v2, v57);
			v59 = bic_r(v2, v57);
			v60 = (((base_on(&v58, (v20 as u64)) as u64)) as *const u64).read_unaligned();
			v67 = if any(&v59) { 0u32 } else { (if any(&v58) { ((((v60.wrapping_shr(((16u32.wrapping_mul(v49) as u64)) as u32) as u32)) & 65535u32)) } else { v50 }) };
			{ let i = words1(iota(0)); stj_u32(v2, splat(v67 as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v69 = any(&v2);
			if v69 {
				v132 = v49.wrapping_add(1u32);
				if v69 {
					if ((v132 < 4u32)) {
						(v49, v50) = (v132, v67);
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v71 = fla(cx.fp as u64 + 7016, 144);
		v72 = (cx.fp as u64 + 6156);
		v73 = (((v72 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v73 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 7048, 144);
		v76 = (((v72 as u64)) as *const u32).read_unaligned();
		v77 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v79 = fla(cx.fp as u64 + 19552, 104);
		v80 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v81 = add64(v77, splat64(80u64 as u64));
		v82 = (l64(v24)[first(&v2)] as u64);
		v83 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v84 = i8909b5d76a2025e5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v82, splat(v76 as u32), v83, v81);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v84, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v87 = fla(cx.fp as u64 + 7020, 144);
		v88 = fla(cx.fp as u64 + 6960, 144);
		v89 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v90 = fla(cx.fp as u64 + 6956, 144);
		v91 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v89, v91), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v94 = fla(cx.fp as u64 + 7024, 144);
		v95 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v95, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v100 = fla(cx.fp as u64 + 7028, 144);
		v102 = lda_u64(add64(v24, splat64(352u64 as u64)), v2);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(384u32 as u32), (lo::<1, 2>(v102))), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v106 = fla(cx.fp as u64 + 7032, 144);
		v107 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v107, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v110 = fla(cx.fp as u64 + 7036, 144);
		v111 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v112 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v114 = add_r(mul_r(splat(4u32 as u32), v112), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v111, and_r(v114, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 7040, 144);
		v120 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v121 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v120, mul_r(splat(8u32 as u32), v121)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 7044, 144);
		v126 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v126, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v129 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

/// `gone_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49a2c15e229e0854(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: R<1>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = ic8bce76895381af0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = ib8454e68ebe6ef75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49dc03cc1e0c0527(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v12, v13, v14) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(v13, a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v23, v13), 4);
					v31 = i78f00742672a00f9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v39 = bsl_r(v23, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14) = (v23, v39, v35);
						continue 'l1;
					} else {
						v17 = v35;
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
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49eab3b52e810efc(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v36: R<1>;
	let mut v50: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v75: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v80: bool;
	let mut v135: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v124: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v176: bool;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v120: R<1>;
	let mut v170: R<1>;
	let mut v187: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v178: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v236: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v229: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v249: R<2>;
	let mut v267: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v290: R<1>;
	v4 = k;
	v8 = 0u32;
	v20 = fla(cx.fp as u64 + 6656, 216);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v22 = add64(a0, splat64(184u64 as u64));
	v23 = lda_u64(v22, v4);
	v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v4);
	v26 = lda_u64(v22, v4);
	v28 = lda_u32(add64(v26, splat64(24u64 as u64)), v4);
	(v30, v31, v32, v33) = (v4, splat(0u32 as u32), splat(v8 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v30);
			if v34 {
				v45 = clt_r(v31, v28);
				v46 = and_r(v30, v45);
				v47 = any(&v46);
				if v47 {
					'b12: {
						v50 = lda_u64(v22, v46);
						v55 = lda_u32(add64(v50, cat_w(add_r(splat(64u32 as u32), mul_r(v31, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v46);
						v56 = bsl_r(v46, v55, v32);
						v58 = cne_r(v56, splat(8u32 as u32));
						v59 = and_r(v46, v58);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v64 = lda_u64(v22, v60);
							v65 = add64(v20, splat64(56u64 as u64));
							v66 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
							v69 = add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
							v70 = (words1(v31)[first(&v60)] as u32);
							v71 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v60, v64, v70, v69);
							v72 = ceq_r(v71, v25);
							(v77, v78, v79) = (v60, splat(0u32 as u32), v72);
							'l11: loop {
								'b24: {
									v80 = any(&v77);
									if v80 {
										v102 = and_r(clt_r(v78, v71), v79);
										v103 = and_r(v77, v102);
										v104 = any(&v103);
										if v104 {
											v107 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
											v110 = add64(v65, mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v114 = lda_u32(add64(v110, mul64(cat_w(v78, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v103);
											v116 = bsl_r(v103, ceq_r(v114, v78), v79);
											if v104 {
												v120 = bsl_r(v103, add_r(v78, splat(1u32 as u32)), v78);
												(v77, v78, v79) = (v103, v120, v116);
												continue 'l11;
											} else {
												v82 = v116;
												break 'b24;
											}
										} else {
											v82 = v79;
											break 'b24;
										}
									} else {
										v82 = v79;
										break 'b24;
									}
								}
								v84 = bsl_r(v60, orr_r(v33, v82), v33);
								v85 = add64(v20, splat64(36u64 as u64));
								v86 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v85, mul64(cat_w(v86, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, splat(8u32 as u32));
								v91 = add64(v20, splat64(16u64 as u64));
								v92 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v60, add_r(v92, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v91, mul64(cat_w(v92, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, v71);
								v75 = v84;
								break 'b12;
							}
						} else {
							v75 = v33;
							break 'b12;
						}
					}
					if v47 {
						v124 = bsl_r(v46, add_r(v31, splat(1u32 as u32)), v31);
						(v30, v31, v32, v33) = (v46, v124, v56, v75);
						continue 'l1;
					} else {
						v36 = v75;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		'b14: {
			v37 = cle_r(v25, splat(8u32 as u32));
			v40 = and_r(v37, ceq_r(v36, R([vdupq_n_u32(0); 1])));
			v41 = and_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				(v133, v134) = (v41, splat(0u32 as u32));
				'l13: loop {
					'b27: {
						v135 = any(&v133);
						if v135 {
							v153 = clt_r(v134, v25);
							v154 = and_r(v133, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add64(v20, splat64(56u64 as u64));
								v159 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v162 = add64(v158, mul64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v162, mul64(cat_w(v134, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v154, v134);
								if v155 {
									v170 = bsl_r(v154, add_r(v134, splat(1u32 as u32)), v134);
									(v133, v134) = (v154, v170);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v137 = add64(v20, splat64(36u64 as u64));
					v138 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
					sta_u32(add64(v137, mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, splat(8u32 as u32));
					v143 = add64(v20, splat64(16u64 as u64));
					v144 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v41, add_r(v144, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v143, mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, v25);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v129 = fla(cx.fp as u64 + 6660, 216);
		v130 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u32(v4, v130, |j| (((cx.fp as u64 + 6660)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v173, v174, v175) = (v4, splat(0u32 as u32), splat(v8 as u32));
		'l21: loop {
			'b36: {
				v176 = any(&v173);
				if v176 {
					v182 = clt_r(v174, v28);
					v183 = and_r(v173, v182);
					v184 = any(&v183);
					if v184 {
						'b40: {
							v187 = lda_u64(v22, v183);
							v192 = lda_u32(add64(v187, cat_w(add_r(splat(64u32 as u32), mul_r(v174, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v183);
							v193 = bsl_r(v183, v192, v175);
							v196 = ceq_r(and_r(v193, splat(1u32 as u32)), splat(0u32 as u32));
							v197 = and_r(v183, v196);
							v198 = bic_r(v183, v197);
							v199 = any(&v198);
							if v199 {
								v202 = add64(v20, splat64(36u64 as u64));
								v203 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v202, mul64(cat_w(v203, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v198, v193);
								v208 = add64(v20, splat64(16u64 as u64));
								v209 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v212 = add64(v208, mul64(cat_w(v209, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v213 = lda_u64(v22, v198);
								v214 = add64(v20, splat64(56u64 as u64));
								v215 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v218 = add64(v214, mul64(cat_w(v215, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								v219 = (words1(v174)[first(&v198)] as u32);
								v220 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v198, v213, v219, v218);
								sta_u32(v212, v198, v220);
								v222 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v198, add_r(v222, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v184 {
							v229 = bsl_r(v183, add_r(v174, splat(1u32 as u32)), v174);
							(v173, v174, v175) = (v183, v229, v193);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v178 = fla(cx.fp as u64 + 6668, 216);
			{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v232, v233, v234, v235) = (v4, splat(0u32 as u32), splat(v8 as u32), splat(v8 as u32));
			'l39: loop {
				'b47: {
					v236 = any(&v232);
					if v236 {
						v253 = clt_r(v233, v28);
						v254 = and_r(v232, v253);
						v255 = any(&v254);
						if v255 {
							'b50: {
								v258 = lda_u64(v22, v254);
								v260 = lda_u32(add64(v258, splat64(12u64 as u64)), v254);
								v261 = cne_r(v260, splat(0u32 as u32));
								v262 = v261;
								v263 = and_r(v254, v262);
								v264 = any(&v263);
								if v264 {
									v267 = lda_u64(v22, v263);
									v272 = lda_u32(add64(v267, cat_w(add_r(splat(64u32 as u32), mul_r(v233, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v263);
									v273 = bsl_r(v263, v272, v234);
									v275 = bsl_r(v263, ceq_r(v273, splat(32u32 as u32)), v261);
									(v278, v279) = (v275, v273);
									break 'b50;
								} else {
									(v278, v279) = (v261, v234);
									break 'b50;
								}
							}
							v280 = v278;
							v281 = and_r(v254, v280);
							v282 = bic_r(v254, v280);
							v284 = bsl_r(v282, splat(0u32 as u32), bsl_r(v281, splat(1u32 as u32), v235));
							v285 = ld_u32(((cx.fp as u64 + 6668)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v254, add_r(v285, v284), |j| (((cx.fp as u64 + 6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v255 {
								v290 = bsl_r(v254, add_r(v233, splat(1u32 as u32)), v233);
								(v232, v233, v234, v235) = (v254, v290, v279, v284);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v238 = fla(cx.fp as u64 + 6664, 216);
				v239 = ld_u32(((cx.fp as u64 + 6668)) as *const u8, iota(0), 216);
				v240 = lda_u64(v22, v4);
				v242 = lda_u32(add64(v240, splat64(12u64 as u64)), v4);
				v244 = ceq_r(v242, splat(3u32 as u32));
				v245 = bic_r(v4, v244);
				{ let i = words1(iota(0)); stj_u32(v4, add_r(v239, bsl_r(v245, splat(0u32 as u32), v25)), |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v249 = fla(cx.fp as u64 + 15360, 216);
				cpy(at((cx.fp as u64 + 15360), iota(0), 216), at((cx.fp as u64 + 6656), iota(0), 216), &v4, 216);
				return ;
			}
		}
	}
}

/// `px_hash_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a186fd950a9f356(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, splat64(a0 as u64), a1, splat(v18 as u32));
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ab733b43ac69a7c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v9 = i0e18c907e224664e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<1, 2>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ab80ccee9f0429b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i17da95c076f272b0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `order_rank_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b4c2c4ad1d6f580(cx: Cx) {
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
	ib0cf987487a1d0a3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

