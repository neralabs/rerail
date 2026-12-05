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
pub(super) unsafe fn iaa4d11cad7b9f795(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v170: u64;
	let mut v174: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u32;
	let mut v185: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v266: bool;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v251: u32;
	let mut v252: bool;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v239: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v326: bool;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v301: bool;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v382: bool;
	let mut v311: R<1>;
	let mut v355: u32;
	let mut v356: bool;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v425: bool;
	let mut v320: R<1>;
	let mut v365: R<1>;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v403: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v377: R<1>;
	let mut v413: R<1>;
	let mut v460: u32;
	let mut v461: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v607: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<2>;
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
	let mut v483: bool;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v632: bool;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v603: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v526: R<1>;
	let mut v529: R<1>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v671: R<2>;
	let mut v673: R<1>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v714: u32;
	let mut v715: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v1112: u64;
	let mut v1114: u32;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: bool;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v583: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v743: bool;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v1122: u64;
	let mut v589: u32;
	let mut v590: u32;
	let mut v591: bool;
	let mut v592: R<1>;
	let mut v595: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v599: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v1070: R<1>;
	let mut v596: R<1>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v801: R<1>;
	let mut v803: R<2>;
	let mut v804: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v821: bool;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v823: R<1>;
	let mut v1066: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v862: R<1>;
	let mut v865: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v824: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v837: R<2>;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v876: R<1>;
	let mut v880: R<1>;
	let mut v882: R<1>;
	let mut v888: R<1>;
	let mut v889: bool;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v912: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v913: bool;
	let mut v989: bool;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: bool;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v932: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1021: R<1>;
	let mut v1024: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: bool;
	let mut v938: u32;
	let mut v939: u32;
	let mut v940: bool;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: bool;
	let mut v1033: R<1>;
	let mut v1034: u32;
	let mut v1035: u32;
	let mut v1036: bool;
	let mut v1037: R<1>;
	let mut v1040: R<1>;
	let mut v1057: R<1>;
	let mut v1059: R<2>;
	let mut v1060: R<1>;
	let mut v945: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v956: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1044: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: bool;
	let mut v957: bool;
	let mut v1054: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v965: R<1>;
	let mut v967: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v977: R<1>;
	let mut v979: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64 + 7936);
	v95 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64 + 62464);
	{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(16u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				'b15: {
					v161 = fla(cx.fp as u64 + 19968, 208);
					v162 = fla(cx.fp as u64 + 26624, 208);
					v164 = splat(if ((v111 == v111)) { u32::MAX } else { 0 });
					v165 = bic_r(v157, v164);
					v166 = any(&v165);
					if v166 {
						ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
						v170 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v170 as u64); 16], &v157, 208);
						break 'b15;
					} else {
						ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
						v174 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v174 as u64); 16], &v157, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v157, 208);
				v179 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v179);
				v181 = i0e58bccb124c2b33(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v183 = (((v180.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v185 = (((v180.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v187 = (((v180.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v188 = v180.wrapping_add(504u64);
				v189 = (((v188 as u64)) as *const u32).read_unaligned();
				(v191, v192, v193) = (v157, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v194 = any(&v191);
						if v194 {
							v197 = clt_r(v192, splat(v181 as u32));
							v198 = and_r(v191, v197);
							v199 = any(&v198);
							if v199 {
								'b28: {
									v203 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v192));
									v206 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v203), 1);
									v207 = add_r(v203, splat(4u32 as u32));
									v210 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v207), 1);
									v211 = add_r(v203, splat(12u32 as u32));
									v214 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v198, v211), 1);
									v215 = ceq_r(v214, splat(0u32 as u32));
									v218 = and_r(v215, cgt_r(v210, splat(0u32 as u32)));
									v219 = and_r(v198, v218);
									v220 = any(&v219);
									if v220 {
										'b32: {
											v224 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v206));
											v227 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v219, v224), 1);
											v228 = add_r(v227, splat(20u32 as u32));
											v231 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v219, v228), 1);
											v232 = cne_r(v231, splat(0u32 as u32));
											v233 = v232;
											v234 = and_r(v219, v233);
											v235 = any(&v234);
											if v235 {
												v251 = (words1(v227)[first(&v234)] as u32);
												v252 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v234, v180, v251);
												v253 = bsl_r(v234, splat(if v252 { u32::MAX } else { 0 }), v232);
												v256 = v253;
												break 'b32;
											} else {
												v256 = v232;
												break 'b32;
											}
										}
										v257 = bsl_r(v219, v256, splat(if false { u32::MAX } else { 0 }));
										v238 = v257;
										break 'b28;
									} else {
										v238 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v239 = add_r(v203, splat(8u32 as u32));
								v241 = add64(splat64(v180 as u64), cat_w(v239, R([vdupq_n_u32(0); 1])));
								v242 = v238;
								v243 = and_r(v198, v242);
								v244 = bic_r(v198, v242);
								v246 = bsl_r(v244, splat(0u32 as u32), bsl_r(v243, splat(1u32 as u32), v193));
								{ let i = words1(v239); stj_u32(v198, v246, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v248 = bic_r(v198, v156);
								v249 = any(&v248);
								if v249 {
									v260 = bsl_r(v248, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v248, v260, v246);
									continue 'l16;
								} else {
									(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v263, v264, v265) = (v157, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v266 = any(&v263);
							if v266 {
								v269 = clt_r(v264, splat(v181 as u32));
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									'b39: {
										v275 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v264));
										v276 = add_r(v275, splat(8u32 as u32));
										v278 = add64(splat64(v180 as u64), cat_w(v276, R([vdupq_n_u32(0); 1])));
										v279 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v270, v276), 1);
										v281 = cne_r(and_r(v279, splat(1u32 as u32)), splat(0u32 as u32));
										v282 = v281;
										v283 = and_r(v270, v282);
										v284 = any(&v283);
										if v284 {
											v289 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v275), 1);
											v291 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v289));
											v294 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v291), 1);
											v295 = add_r(v294, splat(8u32 as u32));
											v298 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v283, v295), 1);
											v299 = bsl_r(v283, v298, v265);
											v300 = (words1(v299)[first(&v283)] as u32);
											v301 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v283, v180, v181, v187, v300, v300);
											v302 = bsl_r(v283, splat(if v301 { u32::MAX } else { 0 }), v281);
											(v305, v306) = (v302, v299);
											break 'b39;
										} else {
											(v305, v306) = (v281, v265);
											break 'b39;
										}
									}
									'b49: {
										v307 = v305;
										v308 = and_r(v270, v307);
										v309 = any(&v308);
										if v309 {
											v311 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v308, v276), 1);
											{ let i = words1(v276); stj_u32(v308, orr_r(v311, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v316 = bic_r(v270, v156);
									v317 = any(&v316);
									if v317 {
										v320 = bsl_r(v316, add_r(v264, splat(1u32 as u32)), v264);
										(v263, v264, v265) = (v316, v320, v306);
										continue 'l21;
									} else {
										(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v323, v324, v325) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v326 = any(&v323);
								if v326 {
									v329 = clt_r(v324, splat(v181 as u32));
									v330 = and_r(v323, v329);
									v331 = any(&v330);
									if v331 {
										'b50: {
											v335 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v324));
											v336 = add_r(v335, splat(12u32 as u32));
											v339 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v330, v336), 1);
											v340 = ceq_r(v339, splat(0u32 as u32));
											v341 = v340;
											v342 = and_r(v330, v341);
											v343 = add_r(v335, splat(4u32 as u32));
											v346 = ld_u32(base_on(&v342, 0u64.wrapping_add((v180 as u64))), ix_on(v342, v343), 1);
											v349 = bsl_r(v330, and_r(v340, cgt_r(v346, splat(0u32 as u32))), v325);
											v350 = v349;
											v351 = and_r(v330, v350);
											v352 = any(&v351);
											if v352 {
												v355 = (words1(v324)[first(&v351)] as u32);
												v356 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v351, v180, v181, v187, v355);
												v357 = bsl_r(v351, splat(if v356 { u32::MAX } else { 0 }), v349);
												v360 = v357;
												break 'b50;
											} else {
												v360 = v349;
												break 'b50;
											}
										}
										'b62: {
											v361 = v360;
											v362 = and_r(v330, v361);
											v363 = any(&v362);
											if v363 {
												v365 = add_r(v335, splat(8u32 as u32));
												v367 = add64(splat64(v180 as u64), cat_w(v365, R([vdupq_n_u32(0); 1])));
												v368 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v362, v365), 1);
												{ let i = words1(v365); stj_u32(v362, orr_r(v368, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v373 = bic_r(v330, v156);
										v374 = any(&v373);
										if v374 {
											v377 = bsl_r(v373, add_r(v324, splat(1u32 as u32)), v324);
											(v323, v324, v325) = (v373, v377, v349);
											continue 'l31;
										} else {
											(v380, v381) = (v157, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v380, v381) = (v157, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v380, v381) = (v157, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v382 = any(&v380);
									if v382 {
										v385 = clt_r(v381, splat(v181 as u32));
										v386 = and_r(v380, v385);
										v387 = any(&v386);
										if v387 {
											'b63: {
												v391 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v381));
												v392 = add_r(v391, splat(8u32 as u32));
												v395 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v386, v392), 1);
												v398 = cne_r(and_r(v395, splat(8u32 as u32)), splat(0u32 as u32));
												v399 = and_r(v386, v398);
												v400 = any(&v399);
												if v400 {
													v403 = add_r(v391, splat(12u32 as u32));
													{ let i = words1(v403); stj_u32(v399, splat(9u32 as u32), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v409 = bic_r(v386, v156);
											v410 = any(&v409);
											if v410 {
												v413 = bsl_r(v409, add_r(v381, splat(1u32 as u32)), v381);
												(v380, v381) = (v409, v413);
												continue 'l42;
											} else {
												(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v425 = any(&v416);
										if v425 {
											v434 = clt_r(v417, splat(v181 as u32));
											v435 = and_r(v416, v434);
											v436 = any(&v435);
											if v436 {
												'b76: {
													v440 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v417));
													v443 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v440), 1);
													v444 = add_r(v440, splat(4u32 as u32));
													v447 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v444), 1);
													v448 = add_r(v440, splat(12u32 as u32));
													v451 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v435, v448), 1);
													v453 = cne_r(v451, splat(0u32 as u32));
													v454 = and_r(v435, v453);
													v455 = bic_r(v435, v454);
													v456 = bic_r(v455, v156);
													v457 = any(&v456);
													if v457 {
														v460 = (words1(v417)[first(&v456)] as u32);
														v461 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v456, v180, v181, v187, v460);
														(v474, v475, v476, v477, v478, v479, v480, v481, v482) = (v456, splat(0u32 as u32), v418, v419, v420, v421, v422, v423, v424);
														'l75: loop {
															v483 = any(&v474);
															if v483 {
																v486 = clt_r(v475, v447);
																v487 = and_r(v474, v486);
																v488 = any(&v487);
																if v488 {
																	'b95: {
																		v493 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), add_r(v443, v475)));
																		v496 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v487, v493), 1);
																		v497 = add_r(v496, splat(20u32 as u32));
																		v500 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v487, v497), 1);
																		v502 = ceq_r(v500, splat(0u32 as u32));
																		v503 = and_r(v487, v502);
																		v504 = bsl_r(v503, splat(0u32 as u32), v476);
																		v505 = bic_r(v487, v503);
																		v507 = ceq_r(v500, splat(2u32 as u32));
																		v508 = and_r(v505, v507);
																		v509 = bsl_r(v508, splat(3u32 as u32), v504);
																		v510 = orr_r(v503, v508);
																		v511 = bic_r(v505, v510);
																		v512 = add_r(v496, splat(16u32 as u32));
																		v515 = ld_u32(base_on(&v511, 0u64.wrapping_add((v180 as u64))), ix_on(v511, v512), 1);
																		v517 = ceq_r(v515, splat(4294967295u32 as u32));
																		v518 = and_r(v511, v517);
																		v519 = bic_r(v511, v517);
																		v521 = bsl_r(v519, splat(2u32 as u32), bsl_r(v518, splat(1u32 as u32), v477));
																		v522 = bsl_r(v511, v521, v509);
																		if v461 {
																			v526 = bsl_r(v487, ceq_r(v522, splat(3u32 as u32)), splat(if v461 { u32::MAX } else { 0 }));
																			v529 = v526;
																			break 'b95;
																		} else {
																			v529 = splat(if v461 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v530 = v529;
																		v531 = and_r(v487, v530);
																		v532 = bic_r(v487, v531);
																		v533 = bic_r(v532, v156);
																		v534 = any(&v533);
																		if v534 {
																			'b113: {
																				v537 = ceq_r(v522, splat(0u32 as u32));
																				v538 = and_r(v533, v537);
																				v539 = bic_r(v533, v537);
																				v541 = bsl_r(v538, add_r(v478, splat(1u32 as u32)), v478);
																				v543 = ceq_r(v522, splat(1u32 as u32));
																				v544 = and_r(v539, v543);
																				v545 = bic_r(v539, v543);
																				v547 = bsl_r(v544, add_r(v479, splat(1u32 as u32)), v479);
																				v548 = ceq_r(v522, splat(2u32 as u32));
																				v549 = v548;
																				v550 = and_r(v545, v549);
																				v551 = bic_r(v545, v549);
																				v553 = bsl_r(v550, add_r(v480, splat(1u32 as u32)), v480);
																				v555 = bsl_r(v551, add_r(v481, splat(1u32 as u32)), v481);
																				v556 = and_r(v533, v549);
																				v557 = any(&v556);
																				if v557 {
																					'b120: {
																						v569 = add_r(add_r(v496, splat(48u32 as u32)), splat(4u32 as u32));
																						v572 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v556, v569), 1);
																						v573 = add_r(v496, splat(8u32 as u32));
																						v576 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v556, v573), 1);
																						v577 = ceq_r(v572, v576);
																						v578 = v577;
																						v579 = bic_r(v556, v578);
																						v580 = any(&v579);
																						if v580 {
																							v589 = (words1(v572)[first(&v579)] as u32);
																							v590 = (words1(v576)[first(&v579)] as u32);
																							v591 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v579, v180, v181, v187, v589, v590);
																							v592 = bsl_r(v579, splat(if v591 { u32::MAX } else { 0 }), v577);
																							v595 = v592;
																							break 'b120;
																						} else {
																							v595 = v577;
																							break 'b120;
																						}
																					}
																					v596 = bsl_r(v556, v595, v548);
																					v583 = v596;
																					break 'b113;
																				} else {
																					v583 = v548;
																					break 'b113;
																				}
																			}
																			v584 = v583;
																			v585 = and_r(v533, v584);
																			v587 = bsl_r(v585, add_r(v482, splat(1u32 as u32)), v482);
																			(v560, v561, v562, v563, v564) = (v541, v547, v553, v555, v587);
																			break 'b106;
																		} else {
																			(v560, v561, v562, v563, v564) = (v478, v479, v480, v481, v482);
																			break 'b106;
																		}
																	}
																	v565 = bic_r(v487, v156);
																	v566 = any(&v565);
																	if v566 {
																		v599 = bsl_r(v565, add_r(v475, splat(1u32 as u32)), v475);
																		(v474, v475, v476, v477, v478, v479, v480, v481, v482) = (v565, v599, v522, v521, v560, v561, v562, v563, v564);
																		continue 'l75;
																	} else {
																		(v464, v465, v466, v467, v468, v469, v470) = (v522, v521, v560, v561, v562, v563, v564);
																		break 'b76;
																	}
																} else {
																	(v464, v465, v466, v467, v468, v469, v470) = (v476, v477, v478, v479, v480, v481, v482);
																	break 'b76;
																}
															} else {
																(v464, v465, v466, v467, v468, v469, v470) = (v476, v477, v478, v479, v480, v481, v482);
																break 'b76;
															}
														}
													} else {
														(v464, v465, v466, v467, v468, v469, v470) = (v418, v419, v420, v421, v422, v423, v424);
														break 'b76;
													}
												}
												v471 = bic_r(v435, v156);
												v472 = any(&v471);
												if v472 {
													v603 = bsl_r(v471, add_r(v417, splat(1u32 as u32)), v417);
													(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v471, v603, v464, v465, v466, v467, v468, v469, v470);
													continue 'l53;
												} else {
													(v427, v428, v429, v430, v431) = (v466, v467, v468, v470, v469);
													break 'b66;
												}
											} else {
												(v427, v428, v429, v430, v431) = (v420, v421, v422, v424, v423);
												break 'b66;
											}
										} else {
											(v427, v428, v429, v430, v431) = (v420, v421, v422, v424, v423);
											break 'b66;
										}
									}
									if v158 {
										v607 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v427));
										v609 = add_r(v607, mul_r(splat(4u32 as u32), v428));
										v611 = add_r(v609, mul_r(splat(4u32 as u32), v429));
										(v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v157, splat(0u32 as u32), splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v430, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v632 = any(&v614);
												if v632 {
													v643 = clt_r(v615, splat(v181 as u32));
													v644 = and_r(v614, v643);
													v645 = any(&v644);
													if v645 {
														'b96: {
															v649 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v615));
															v652 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v649), 1);
															v653 = add_r(v649, splat(4u32 as u32));
															v656 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v653), 1);
															v657 = add_r(v649, splat(12u32 as u32));
															v660 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v644, v657), 1);
															v662 = cne_r(v660, splat(0u32 as u32));
															v663 = and_r(v644, v662);
															v664 = any(&v663);
															if v664 {
																v668 = bsl_r(v663, add_r(v616, splat(1u32 as u32)), v616);
																v669 = fla(cx.fp as u64 + 20144, 208);
																v670 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v671 = fla(cx.fp as u64 + 45568, 176);
																cpy(at((cx.fp as u64 + 45568), iota(0), 176), [(v94 as u64); 16], &v663, 176);
																v673 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v670, v615);
																v674 = fla(cx.fp as u64 + 51968, 80);
																ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v673);
																v676 = fla(cx.fp as u64 + 64000, 80);
																cpyb((cx.fp as u64 + 51968), (cx.fp as u64 + 64000), &v663, 80);
																v678 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v674, v615, splat(0u32 as u32));
																v679 = bsl_w(v663, v678, v617);
																v680 = lo::<1, 2>(v679);
																v681 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																cpy(at((cx.fp as u64 + 45568), iota(0), 176), [(v94 as u64); 16], &v663, 176);
																v683 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v681, v615);
																ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v671, v683);
																cpyb((cx.fp as u64 + 51968), (cx.fp as u64 + 64000), &v663, 80);
																v686 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v663, v674, v615, splat(1u32 as u32));
																v687 = bsl_w(v663, v686, v618);
																v688 = lo::<1, 2>(v687);
																v689 = ceq_r(v619, splat(0u32 as u32));
																v691 = orr_r(v689, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v680.0[r]), vreinterpretq_s32_u32(v620.0[r])))));
																v692 = ceq_r(v680, v620);
																v696 = orr_r(v691, and_r(v692, clt_r(v688, v621)));
																v697 = and_r(v663, v696);
																v698 = bsl_r(v697, v680, v620);
																v699 = bsl_r(v697, v688, v621);
																v700 = bsl_r(v697, v660, v619);
																(v703, v704, v705, v706, v707, v708, v709) = (v663, v668, v679, v687, v700, v698, v699);
																break 'b96;
															} else {
																(v703, v704, v705, v706, v707, v708, v709) = (v60, v616, v617, v618, v619, v620, v621);
																break 'b96;
															}
														}
														'b108: {
															v710 = bic_r(v644, v703);
															v711 = bic_r(v710, v156);
															v712 = any(&v711);
															if v712 {
																v714 = (words1(v615)[first(&v711)] as u32);
																v715 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v711, v180, v181, v187, v714);
																(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v711, splat(0u32 as u32), v622, v623, v624, v625, v626, v627, v628, v629, v630, v631);
																'l107: loop {
																	v743 = any(&v731);
																	if v743 {
																		v746 = clt_r(v732, v656);
																		v747 = and_r(v731, v746);
																		v748 = any(&v747);
																		if v748 {
																			'b125: {
																				v751 = add_r(v652, v732);
																				v753 = add_r(splat(v187 as u32), mul_r(splat(4u32 as u32), v751));
																				v756 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v753), 1);
																				v757 = add_r(v756, splat(24u32 as u32));
																				v760 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v757), 1);
																				v761 = add_r(v756, splat(48u32 as u32));
																				v762 = add_r(v756, splat(20u32 as u32));
																				v765 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v747, v762), 1);
																				v767 = ceq_r(v765, splat(0u32 as u32));
																				v768 = and_r(v747, v767);
																				v769 = bsl_r(v768, splat(0u32 as u32), v733);
																				v770 = bic_r(v747, v768);
																				v772 = ceq_r(v765, splat(2u32 as u32));
																				v773 = and_r(v770, v772);
																				v774 = bsl_r(v773, splat(3u32 as u32), v769);
																				v775 = orr_r(v768, v773);
																				v776 = bic_r(v770, v775);
																				v777 = add_r(v756, splat(16u32 as u32));
																				v780 = ld_u32(base_on(&v776, 0u64.wrapping_add((v180 as u64))), ix_on(v776, v777), 1);
																				v782 = ceq_r(v780, splat(4294967295u32 as u32));
																				v783 = and_r(v776, v782);
																				v784 = bic_r(v776, v782);
																				v786 = bsl_r(v784, splat(2u32 as u32), bsl_r(v783, splat(1u32 as u32), v734));
																				v787 = bsl_r(v776, v786, v774);
																				if v715 {
																					v791 = bsl_r(v747, ceq_r(v787, splat(3u32 as u32)), splat(if v715 { u32::MAX } else { 0 }));
																					v794 = v791;
																					break 'b125;
																				} else {
																					v794 = splat(if v715 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v795 = v794;
																				v796 = and_r(v747, v795);
																				v797 = bic_r(v747, v796);
																				v798 = bic_r(v797, v156);
																				v799 = any(&v798);
																				if v799 {
																					v801 = add_r(v756, splat(8u32 as u32));
																					v803 = add64(splat64(v180 as u64), cat_w(v801, R([vdupq_n_u32(0); 1])));
																					v804 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v801), 1);
																					(v818, v819, v820) = (v798, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v821 = any(&v818);
																							if v821 {
																								v849 = clt_r(v819, splat(8u32 as u32));
																								v852 = and_r(v849, ceq_r(v820, splat(4294967295u32 as u32)));
																								v853 = and_r(v818, v852);
																								v854 = any(&v853);
																								if v854 {
																									v857 = cne_r(v804, splat(0u32 as u32));
																									v858 = v857;
																									v859 = and_r(v853, v858);
																									v862 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v819)));
																									v865 = ld_u32(base_on(&v859, 0u64.wrapping_add((v180 as u64))), ix_on(v859, v862), 1);
																									v868 = and_r(v857, ceq_r(v865, v804));
																									v869 = and_r(v853, v868);
																									v870 = bsl_r(v869, v819, v820);
																									v871 = bic_r(v853, v156);
																									v872 = any(&v871);
																									if v872 {
																										v876 = bsl_r(v871, add_r(v819, splat(1u32 as u32)), v819);
																										(v818, v819, v820) = (v871, v876, v870);
																										continue 'l128;
																									} else {
																										v823 = v870;
																										break 'b136;
																									}
																								} else {
																									v823 = v820;
																									break 'b136;
																								}
																							} else {
																								v823 = v820;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v824 = add_r(v756, splat(44u32 as u32));
																							{ let i = words1(v824); stj_u32(v798, v823, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v828 = ceq_r(v823, splat(4294967295u32 as u32));
																							v829 = ceq_r(v787, splat(0u32 as u32));
																							v831 = and_r(v828, v829);
																							v832 = and_r(v798, v831);
																							v834 = bsl_r(v832, add_r(v735, splat(1u32 as u32)), v735);
																							v835 = add_r(v756, splat(28u32 as u32));
																							v837 = add64(splat64(v180 as u64), cat_w(v835, R([vdupq_n_u32(0); 1])));
																							v838 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v835), 1);
																							v840 = cgt_r(v838, v736);
																							v841 = and_r(v798, v840);
																							v842 = ld_u32(base_on(&v841, 0u64.wrapping_add((v180 as u64))), ix_on(v841, v835), 1);
																							v843 = bsl_r(v841, v842, v736);
																							v844 = v829;
																							v845 = and_r(v798, v844);
																							v846 = bic_r(v798, v844);
																							v847 = any(&v845);
																							if v847 {
																								v880 = bsl_r(v845, add_r(v737, splat(1u32 as u32)), v737);
																								v882 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v737));
																								{ let i = words1(v882); stj_u32(v845, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v888 = v880;
																								break 'b141;
																							} else {
																								v888 = v737;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v889 = any(&v846);
																							if v889 {
																								'b147: {
																									v892 = ceq_r(v787, splat(1u32 as u32));
																									v893 = and_r(v846, v892);
																									v894 = bic_r(v846, v892);
																									v895 = any(&v893);
																									if v895 {
																										v904 = bsl_r(v893, add_r(v738, splat(1u32 as u32)), v738);
																										v906 = add_r(v607, mul_r(splat(4u32 as u32), v738));
																										{ let i = words1(v906); stj_u32(v893, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v912 = v904;
																										break 'b147;
																									} else {
																										v912 = v738;
																										break 'b147;
																									}
																								}
																								v913 = any(&v894);
																								if v913 {
																									'b160: {
																										v915 = ceq_r(v787, splat(2u32 as u32));
																										v916 = v915;
																										v917 = and_r(v894, v916);
																										v918 = any(&v917);
																										if v918 {
																											'b165: {
																												v921 = add_r(v761, splat(4u32 as u32));
																												v924 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v917, v921), 1);
																												v925 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v917, v801), 1);
																												v926 = ceq_r(v924, v925);
																												v927 = v926;
																												v928 = bic_r(v917, v927);
																												v929 = any(&v928);
																												if v929 {
																													v938 = (words1(v924)[first(&v928)] as u32);
																													v939 = (words1(v925)[first(&v928)] as u32);
																													v940 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v928, v180, v181, v187, v938, v939);
																													v941 = bsl_r(v928, splat(if v940 { u32::MAX } else { 0 }), v926);
																													v944 = v941;
																													break 'b165;
																												} else {
																													v944 = v926;
																													break 'b165;
																												}
																											}
																											v945 = bsl_r(v917, v944, v915);
																											v932 = v945;
																											break 'b160;
																										} else {
																											v932 = v915;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v933 = v932;
																										v934 = and_r(v894, v933);
																										v935 = bic_r(v894, v933);
																										v936 = any(&v934);
																										if v936 {
																											v948 = bsl_r(v934, add_r(v739, splat(1u32 as u32)), v739);
																											v950 = add_r(v609, mul_r(splat(4u32 as u32), v739));
																											{ let i = words1(v950); stj_u32(v934, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v956 = v948;
																											break 'b169;
																										} else {
																											v956 = v739;
																											break 'b169;
																										}
																									}
																									v957 = any(&v935);
																									if v957 {
																										'b176: {
																											v959 = and_r(v935, v916);
																											v960 = bic_r(v935, v916);
																											v961 = any(&v959);
																											if v961 {
																												v965 = bsl_r(v959, add_r(v740, splat(1u32 as u32)), v740);
																												v967 = add_r(v609, mul_r(splat(4u32 as u32), v740));
																												{ let i = words1(v967); stj_u32(v959, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v973 = v965;
																												break 'b176;
																											} else {
																												v973 = v740;
																												break 'b176;
																											}
																										}
																										v974 = any(&v960);
																										if v974 {
																											v977 = bsl_r(v960, add_r(v741, splat(1u32 as u32)), v741);
																											v979 = add_r(v611, mul_r(splat(4u32 as u32), v741));
																											{ let i = words1(v979); stj_u32(v960, v751, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v898, v899, v900, v901) = (v912, v956, v973, v977);
																											break 'b146;
																										} else {
																											(v898, v899, v900, v901) = (v912, v956, v973, v741);
																											break 'b146;
																										}
																									} else {
																										(v898, v899, v900, v901) = (v912, v956, v740, v741);
																										break 'b146;
																									}
																								} else {
																									(v898, v899, v900, v901) = (v912, v739, v740, v741);
																									break 'b146;
																								}
																							} else {
																								(v898, v899, v900, v901) = (v738, v739, v740, v741);
																								break 'b146;
																							}
																						}
																						(v985, v986, v987, v988) = (v798, splat(0u32 as u32), v761, v742);
																						'l148: loop {
																							'b157: {
																								v989 = any(&v985);
																								if v989 {
																									v995 = clt_r(v986, v760);
																									v996 = and_r(v985, v995);
																									v997 = any(&v996);
																									if v997 {
																										'b168: {
																											v1002 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v987), 1);
																											v1003 = add_r(v987, splat(4u32 as u32));
																											v1006 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1003), 1);
																											v1007 = add_r(v987, splat(8u32 as u32));
																											v1010 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1007), 1);
																											v1011 = add_r(v987, splat(12u32 as u32));
																											v1014 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1011), 1);
																											v1015 = add_r(v987, splat(28u32 as u32));
																											v1018 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v996, v1015), 1);
																											v1019 = cne_r(v1002, splat(5u32 as u32));
																											v1021 = and_r(v1019, cne_r(v1002, splat(7u32 as u32)));
																											v1024 = and_r(v1021, ceq_r(and_r(v1014, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1026 = and_r(v1024, cne_r(v1018, splat(0u32 as u32)));
																											v1027 = v1026;
																											v1028 = and_r(v996, v1027);
																											v1029 = any(&v1028);
																											if v1029 {
																												v1033 = orr_r(v1010, R(core::array::from_fn(|r| vshlq_u32(v1018.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1034 = (words1(v1006)[first(&v1028)] as u32);
																												v1035 = (words1(v1033)[first(&v1028)] as u32);
																												v1036 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1028, v180, v183, v185, v1034, v1035);
																												v1037 = bsl_r(v1028, splat(if v1036 { u32::MAX } else { 0 }), v1026);
																												v1040 = v1037;
																												break 'b168;
																											} else {
																												v1040 = v1026;
																												break 'b168;
																											}
																										}
																										v1041 = v1040;
																										v1042 = and_r(v996, v1041);
																										v1044 = bsl_r(v1042, add_r(v988, splat(1u32 as u32)), v988);
																										v1049 = bsl_r(v996, add_r(v987, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1010)))), v987);
																										v1050 = bic_r(v996, v156);
																										v1051 = any(&v1050);
																										if v1051 {
																											v1054 = bsl_r(v1050, add_r(v986, splat(1u32 as u32)), v986);
																											(v985, v986, v987, v988) = (v1050, v1054, v1049, v1044);
																											continue 'l148;
																										} else {
																											(v991, v992) = (v1049, v1044);
																											break 'b157;
																										}
																									} else {
																										(v991, v992) = (v987, v988);
																										break 'b157;
																									}
																								} else {
																									(v991, v992) = (v987, v988);
																									break 'b157;
																								}
																							}
																							if v715 {
																								v1057 = add_r(v991, splat(12u32 as u32));
																								v1059 = add64(splat64(v180 as u64), cat_w(v1057, R([vdupq_n_u32(0); 1])));
																								v1060 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v798, v1057), 1);
																								{ let i = words1(v1057); stj_u32(v798, orr_r(v1060, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v807, v808, v809, v810, v811, v812, v813, v814) = (v834, v843, v888, v898, v899, v900, v901, v992);
																								break 'b129;
																							} else {
																								(v807, v808, v809, v810, v811, v812, v813, v814) = (v834, v843, v888, v898, v899, v900, v901, v992);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v807, v808, v809, v810, v811, v812, v813, v814) = (v735, v736, v737, v738, v739, v740, v741, v742);
																					break 'b129;
																				}
																			}
																			v815 = bic_r(v747, v156);
																			v816 = any(&v815);
																			if v816 {
																				v1066 = bsl_r(v815, add_r(v732, splat(1u32 as u32)), v732);
																				(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v815, v1066, v787, v786, v807, v808, v809, v810, v811, v812, v813, v814);
																				continue 'l107;
																			} else {
																				(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v787, v786, v807, v808, v809, v810, v811, v812, v813, v814);
																				break 'b108;
																			}
																		} else {
																			(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																			break 'b108;
																		}
																	} else {
																		(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																		break 'b108;
																	}
																}
															} else {
																(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v622, v623, v624, v625, v626, v627, v628, v629, v630, v631);
																break 'b108;
															}
														}
														v728 = bic_r(v644, v156);
														v729 = any(&v728);
														if v729 {
															v1070 = bsl_r(v728, add_r(v615, splat(1u32 as u32)), v615);
															(v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v728, v1070, v704, v705, v706, v707, v708, v709, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
															continue 'l77;
														} else {
															(v634, v635, v636, v637, v638, v639, v640) = (v727, v704, v721, v720, v707, v708, v709);
															break 'b88;
														}
													} else {
														(v634, v635, v636, v637, v638, v639, v640) = (v631, v616, v625, v624, v619, v620, v621);
														break 'b88;
													}
												} else {
													(v634, v635, v636, v637, v638, v639, v640) = (v631, v616, v625, v624, v619, v620, v621);
													break 'b88;
												}
											}
											if v158 {
												'b103: {
													(((v180.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v634)[last(&v157)] as u32));
													(((v180.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v635)[last(&v157)] as u32));
													(((v180.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v636)[last(&v157)] as u32));
													(((v180.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v427)[last(&v157)] as u32));
													(((v188 as u64)) as *mut u32).write_unaligned(v189);
													(((v180.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v428)[last(&v157)] as u32));
													(((v180.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v607)[last(&v157)] as u32));
													(((v180.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v157)] as u32));
													(((v180.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v609)[last(&v157)] as u32));
													(((v180.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v431)[last(&v157)] as u32));
													(((v180.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v611)[last(&v157)] as u32));
													(((v180.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v637)[last(&v157)] as u32));
													(((v180.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v157)] as u32));
													v1099 = cne_r(v638, splat(0u32 as u32));
													v1100 = and_r(v157, v1099);
													v1101 = any(&v1100);
													if v1101 {
														(((v180.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v638)[last(&v1100)] as u32));
														(((v180.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v639)[last(&v1100)] as i32));
														(((v180.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v640)[last(&v1100)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1112 = v119.wrapping_add(408u64);
												v1114 = (((v180.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1112 as u64)) as *mut u32).write_unaligned(v1114.wrapping_sub(320u32));
												v1118 = cne_r(v635, splat(0u32 as u32));
												v1119 = and_r(v157, v1118);
												v1120 = any(&v1119);
												if v1120 {
													v1122 = v119.wrapping_add(360u64);
													(((v1122 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v638))[last(&v1119)] as u32));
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

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa544adacbb3deae(cx: Cx) {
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
	i5c03a44a44ed5e81(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa6ebe76bb7d75bf(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v16: u8;
	let mut v18: R<1>;
	let mut v19: u8;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v35: u8;
	let mut v39: u8;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v56: u8;
	let mut v57: u8;
	let mut v60: u64;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v80: u64;
	let mut v83: u64;
	v3 = k;
	v6 = 0u64;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = 0u8;
	(v18, v19, v20, v21, v22, v23) = (v3, v16, 0u32, 0u64, v6, v7);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(8u64);
			v25 = (((base_on(&v18, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((base_on(&v18, (a0.wrapping_add(12u64) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v25 >= v27)) {
				if any(&v18) { (((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8)); }
				v35 = if any(&v18) { 0u8 } else { v19 };
				v39 = v35;
				break 'b4;
			} else {
				v37 = any(&v18);
				if v37 {
					v50 = (((a0 as u64)) as *const u64).read_unaligned();
					v51 = (((v24 as u64)) as *const u32).read_unaligned();
					(((v24 as u64)) as *mut u32).write_unaligned(v51.wrapping_add(1u32));
					v56 = (((v50.wrapping_add(((v51 as u64))) as u64)) as *const u8).read_unaligned();
					v57 = if any(&v18) { v56 } else { v19 };
					v39 = v57;
					break 'b4;
				} else {
					v39 = v19;
					break 'b4;
				}
			}
		}
		'b9: {
			v40 = (v39 as u32);
			v42 = (((v40 & 127u32)) as u64);
			v45 = (v21 | v42.wrapping_shl(((v20 as u64)) as u32));
			v46 = if any(&v18) { v45 } else { v21 };
			if ((((v40 & 128u32)) == 0u32)) {
				v60 = if any(&v18) { v45 } else { v22 };
				v61 = orr_r(v23, v18);
				(v64, v65) = (v61, v60);
				break 'b9;
			} else {
				(v64, v65) = (v23, v22);
				break 'b9;
			}
		}
		'b14: {
			v66 = bic_r(v18, v64);
			v67 = any(&v66);
			if v67 {
				v70 = if any(&v66) { v20.wrapping_add(7u32) } else { v20 };
				if v67 {
					if ((v70 < 64u32)) {
						(v18, v19, v20, v21, v22, v23) = (v66, v39, v70, v46, v65, v64);
						continue 'l1;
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
		'b19: {
			v30 = bic_r(v3, v64);
			v31 = any(&v30);
			if v31 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v80 = if any(&v30) { 0u64 } else { v65 };
				v83 = v80;
				break 'b19;
			} else {
				v83 = v65;
				break 'b19;
			}
		}
		return v83;
	}
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaaae29bd6d60458(cx: Cx) {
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
	ic9e1fa7a1ee8326c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaafbeb9cc413de8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		if4e3f51396e6b45e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v11 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v35);
	v37 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
	v38 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
	v40 = lda_u32(add64(v37, splat64(12u64 as u64)), v2);
	v42 = clt_r(v40, v38);
	v43 = bic_r(v2, v42);
	return bsl_r(v43, splat(0u32 as u32), v38);
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab8d5d4344fb399(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		if4e3f51396e6b45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
	v36 = (((v16 as u64)) as *const u32).read_unaligned();
	v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v36);
	v38 = fla(cx.fp as u64 + 25088, 104);
	v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v41 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v40);
	v42 = fla(cx.fp as u64 + 32256, 64);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
	v44 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
	v47 = fla(cx.fp as u64 + 28416, 104);
	ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v41 as u64), v9, v46);
	v49 = fla(cx.fp as u64 + 57856, 104);
	cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
	v53 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v55 = lda_u32(add64(v53, splat64(8u64 as u64)), v2);
	v57 = cne_r(v55, splat(0u32 as u32));
	v58 = bic_r(v2, v57);
	v59 = fla(cx.fp as u64 + 25164, 104);
	v60 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
	v61 = mul_r(splat(2u32 as u32), v60);
	v62 = fla(cx.fp as u64 + 25180, 104);
	v63 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
	return bsl_r(v58, mul_r(v61, v63), splat(0u32 as u32));
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf88947174be900(cx: Cx) {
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
	i4b4451eb5bfd08ea(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaafa910476b439cd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v206: u32;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v217: u32;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v202: R<1>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u32;
	let mut v228: u64;
	let mut v229: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v241: u64;
	let mut v242: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v282: u64;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v367: u64;
	let mut v368: R<2>;
	let mut v369: u64;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v324: R<1>;
	let mut v326: R<2>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v337: bool;
	let mut v356: R<1>;
	let mut v339: u32;
	let mut v340: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v352: R<1>;
	v12 = k;
	v42 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64 + 7936);
	v63 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64 + 41984);
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
	{ let f = [(v63 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v62 as u64) as *mut u8, 176); }
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147, v148, v149) = (v125, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v150 = any(&v143);
						if v150 {
							v157 = clt_r(v144, splat(v136 as u32));
							v158 = and_r(v143, v157);
							v159 = any(&v158);
							if v159 {
								'b23: {
									v163 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v164 = bsl_r(v158, splat(v163 as u32), v145);
									v169 = bsl_r(v158, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v164, v144), splat(3u32 as u32)))), v146);
									v172 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v158, v169), 1);
									v175 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v176 = and_r(v158, v175);
									v177 = bic_r(v158, v176);
									v178 = bic_r(v177, v124);
									v179 = any(&v178);
									if v179 {
										v182 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v178, splat64(v131 as u64), splat64(v134 as u64), v144, v140);
										v183 = v182;
										v184 = and_r(v178, v183);
										v185 = bic_r(v178, v183);
										v186 = and_r(v172, splat(268435455u32 as u32));
										v188 = bsl_r(v184, add_r(v147, v186), v147);
										v190 = bsl_r(v185, add_r(v148, v186), v148);
										v192 = bsl_r(v185, add_r(v149, splat(1u32 as u32)), v149);
										(v195, v196, v197) = (v188, v190, v192);
										break 'b23;
									} else {
										(v195, v196, v197) = (v147, v148, v149);
										break 'b23;
									}
								}
								v198 = bic_r(v158, v124);
								v199 = any(&v198);
								if v199 {
									v202 = bsl_r(v198, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147, v148, v149) = (v198, v202, v164, v169, v195, v196, v197);
									continue 'l13;
								} else {
									(v152, v153, v154) = (v196, v195, v197);
									break 'b18;
								}
							} else {
								(v152, v153, v154) = (v148, v147, v149);
								break 'b18;
							}
						} else {
							(v152, v153, v154) = (v148, v147, v149);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v206 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v206 != 0u32)) {
								v217 = 0u32;
								break 'b28;
							} else {
								v212 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v212);
								v215 = (((v213.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v217 = v215;
								break 'b28;
							}
						}
						v218 = v76.wrapping_add(28u64);
						v219 = (((v218 as u64)) as *const u32).read_unaligned();
						v220 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v219);
						v222 = (((v220.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v223 = 4u32.wrapping_mul(v139);
						v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v223 as u32), add_r(splat(v217 as u32), v152))), R([vdupq_n_u32(0); 1])))[first(&v125)] as u64);
						v229 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v228);
						v231 = splat(if ((!v229)) { u32::MAX } else { 0 });
						v232 = and_r(v125, v231);
						v233 = orr_r(v124, v232);
						v234 = bic_r(v125, v233);
						v235 = any(&v234);
						if v235 {
							v241 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v223 as u32), add_r(splat(v222 as u32), v153))), R([vdupq_n_u32(0); 1])))[first(&v234)] as u64);
							v242 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v234, v87, 7u32, v241);
							v244 = splat(if ((!v242)) { u32::MAX } else { 0 });
							v245 = and_r(v234, v244);
							v246 = orr_r(v233, v245);
							v247 = bic_r(v234, v246);
							v248 = any(&v247);
							if v248 {
								v252 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v253 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v62, v252);
								v254 = (((v218 as u64)) as *const u32).read_unaligned();
								v255 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v62, v254);
								v257 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v258 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v62, v257);
								(v261, v262, v263, v264, v265, v266, v267, v268, v269, v270) = (v247, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v222 as u32), splat(v42 as u32), splat(v42 as u32), splat(v217 as u32));
								'l33: loop {
									'b38: {
										v271 = any(&v261);
										if v271 {
											v277 = clt_r(v262, splat(v136 as u32));
											v278 = and_r(v261, v277);
											v279 = any(&v278);
											if v279 {
												'b45: {
													v282 = v134.wrapping_add(324u64);
													v283 = (((v282 as u64)) as *const u32).read_unaligned();
													v284 = bsl_r(v278, splat(v283 as u32), v263);
													v289 = bsl_r(v278, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v284, v262), splat(3u32 as u32)))), v264);
													v292 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v278, v289), 1);
													v295 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v292.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
													v296 = and_r(v278, v295);
													v297 = bic_r(v278, v296);
													v298 = bic_r(v297, v246);
													v299 = any(&v298);
													if v299 {
														'b46: {
															v302 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v298, splat64(v131 as u64), splat64(v134 as u64), v262, v140);
															v303 = v302;
															v304 = and_r(v298, v303);
															v305 = bic_r(v298, v303);
															v306 = any(&v304);
															if v306 {
																v318 = (((v282 as u64)) as *const u32).read_unaligned();
																v319 = bsl_r(v304, splat(v318 as u32), v265);
																v324 = bsl_r(v304, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v319, v262), splat(3u32 as u32)))), v266);
																v326 = add64(splat64(v134 as u64), cat_w(v324, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v324); stj_u32(v304, orr_r(splat(805306368u32 as u32), v267), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v331 = bsl_r(v304, add_r(v267, and_r(v292, splat(268435455u32 as u32))), v267);
																(v334, v335, v336) = (v319, v324, v331);
																break 'b46;
															} else {
																(v334, v335, v336) = (v265, v266, v267);
																break 'b46;
															}
														}
														v337 = any(&v305);
														if v337 {
															v339 = (((v282 as u64)) as *const u32).read_unaligned();
															v340 = bsl_r(v305, splat(v339 as u32), v268);
															v345 = bsl_r(v305, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v340, v262), splat(3u32 as u32)))), v269);
															v347 = add64(splat64(v134 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v345); stj_u32(v305, orr_r(splat(805306368u32 as u32), v270), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v352 = bsl_r(v305, add_r(v270, and_r(v292, splat(268435455u32 as u32))), v270);
															(v309, v310, v311, v312, v313, v314) = (v334, v335, v336, v340, v345, v352);
															break 'b45;
														} else {
															(v309, v310, v311, v312, v313, v314) = (v334, v335, v336, v268, v269, v270);
															break 'b45;
														}
													} else {
														(v309, v310, v311, v312, v313, v314) = (v265, v266, v267, v268, v269, v270);
														break 'b45;
													}
												}
												v315 = bic_r(v278, v246);
												v316 = any(&v315);
												if v316 {
													v356 = bsl_r(v315, add_r(v262, splat(1u32 as u32)), v262);
													(v261, v262, v263, v264, v265, v266, v267, v268, v269, v270) = (v315, v356, v284, v289, v309, v310, v311, v312, v313, v314);
													continue 'l33;
												} else {
													(v273, v274) = (v314, v311);
													break 'b38;
												}
											} else {
												(v273, v274) = (v270, v267);
												break 'b38;
											}
										} else {
											(v273, v274) = (v270, v267);
											break 'b38;
										}
									}
									if v248 {
										(((v253.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v273)[last(&v247)] as u32));
										(((v253.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										(((v255.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v274)[last(&v247)] as u32));
										(((v255.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										v367 = v258.wrapping_add(336u64);
										v368 = cat_w(v154, R([vdupq_n_u32(0); 1]));
										v369 = (((v367 as u64)) as *const u64).read_unaligned();
										(((v367 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v369 as u64), v368))[last(&v247)] as u64));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab10bb0ea032eda4(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	v6 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v15 = false;
	(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v6, splat(a1 as u32), splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v10 as u32), v11, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v17);
			if v26 {
				v32 = cne_r(v18, splat(4294967295u32 as u32));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v33, a0, v18);
						v39 = lda_u32(add64(v37, splat64(328u64 as u64)), v33);
						v41 = bsl_r(v33, ceq_r(v39, splat(810440018u32 as u32)), v19);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v48 = ida90f15f9afd2baf(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v44, v37);
							v50 = bsl_r(v44, add_r(v20, v48), v21);
							v51 = orr_r(v22, v44);
							(v54, v55) = (v51, v50);
							break 'b9;
						} else {
							(v54, v55) = (v22, v21);
							break 'b9;
						}
					}
					v56 = bic_r(v33, v54);
					v57 = any(&v56);
					if v57 {
						v60 = lda_u32(add64(v37, splat64(336u64 as u64)), v56);
						v62 = lda_u32(add64(v37, splat64(332u64 as u64)), v56);
						v64 = clt_r(v60, v62);
						v65 = and_r(v56, v64);
						v66 = bic_r(v56, v64);
						v68 = bsl_r(v66, v62, bsl_r(v65, v60, v23));
						v69 = bsl_r(v56, v68, v24);
						v71 = bsl_r(v56, add_r(v20, v69), v20);
						v73 = lda_u32(add64(v37, splat64(64u64 as u64)), v56);
						v74 = ceq_r(v73, splat(809911634u32 as u32));
						v75 = v74;
						v76 = and_r(v56, v75);
						v78 = lda_u32(add64(v37, splat64(68u64 as u64)), v76);
						v81 = and_r(v74, cgt_r(v78, splat(0u32 as u32)));
						v82 = and_r(v56, v81);
						v83 = bic_r(v56, v81);
						v85 = lda_u32(add64(v37, splat64(72u64 as u64)), v82);
						v87 = bsl_r(v83, splat(4294967295u32 as u32), bsl_r(v82, v85, v25));
						v88 = bsl_r(v56, v87, v18);
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v88, v41, v71, v55, v54, v68, v69, v87);
						continue 'l1;
					} else {
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v18, v41, v20, v55, v54, v23, v24, v25);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = bic_r(v6, v22);
		return bsl_r(v28, v20, v21);
	}
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab15371d32a369ec(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = iab615aa08b383605(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5036fa44ecc8c4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v16: i64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v92: R<1>;
	let mut v121: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v16 = 0i64;
	v18 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v27 = v20.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
	(v29, v30, v31) = (v1, splat(v27 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v54 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v55 = and_r(v29, v54);
				v56 = any(&v55);
				if v56 {
					v60 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v63 = add_r(add_r(splat(v22 as u32), mul_r(v60, splat(v24 as u32))), splat(60u32 as u32));
					v66 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v55, v63), 1);
					v68 = cle_r(v66, a2);
					v69 = and_r(v55, v68);
					v70 = bic_r(v55, v68);
					v71 = bsl_r(v69, v60, v31);
					v72 = bsl_r(v70, v60, v30);
					(v29, v30, v31) = (v55, v72, v71);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = mul_r(v31, splat(128u32 as u32));
			v35 = add_r(v34, splat(128u32 as u32));
			v37 = clt_r(splat(v20 as u32), v35);
			v38 = bic_r(v1, v37);
			v39 = bsl_r(v38, v35, splat(v20 as u32));
			v42 = add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v24 as u32))), splat(60u32 as u32));
			v45 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v1, v42), 1);
			v47 = cgt_r(v34, splat(0u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v47);
			v50 = any(&v48);
			if v50 {
				v76 = i7b69f02ebacfefa2(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v48, a0, a1, sub_r(v34, splat(1u32 as u32)));
				v79 = v76;
				break 'b9;
			} else {
				v79 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v80 = bsl_w(v49, splat64((0i64 as i64) as u64), v79);
		(v82, v83, v84, v85, v86, v87) = (v1, v34, v80, v45, splat(v7 as u32), v11);
		'l10: loop {
			'b15: {
				v88 = any(&v82);
				if v88 {
					v96 = clt_r(v83, v39);
					v97 = and_r(v82, v96);
					v98 = any(&v97);
					if v98 {
						v101 = i7b69f02ebacfefa2(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v97, a0, a1, v83);
						v102 = ceq_r(v83, splat(0u32 as u32));
						v105 = orr_r(v102, ne64(v101, v84));
						v106 = and_r(v97, v105);
						v108 = ceq_r(v85, a2);
						v109 = and_r(v106, v108);
						v110 = bsl_r(v109, v83, v86);
						v111 = orr_r(v87, v109);
						v112 = bic_r(v106, v111);
						v114 = bsl_r(v112, add_r(v85, splat(1u32 as u32)), v85);
						v115 = bic_r(v97, v111);
						v116 = bsl_w(v115, v101, v84);
						v117 = any(&v115);
						if v117 {
							v121 = bsl_r(v115, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83, v84, v85, v86, v87) = (v115, v121, v116, v114, v110, v111);
							continue 'l10;
						} else {
							(v90, v91) = (v111, v110);
							break 'b15;
						}
					} else {
						(v90, v91) = (v87, v86);
						break 'b15;
					}
				} else {
					(v90, v91) = (v87, v86);
					break 'b15;
				}
			}
			v92 = bic_r(v1, v90);
			return bsl_r(v92, v39, v91);
		}
	}
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5130c6c7bdf47a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = i22c1c3052a9a329b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab615aa08b383605(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab723989ebc2d32e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v30: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	'b3: {
		v1 = k;
		v6 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v9, a1, a2);
			v30 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 7680, 80);
				v17 = fla(cx.fp as u64 + 7168, 4);
				v18 = fla(cx.fp as u64 + 7424, 1);
				v19 = fla(cx.fp as u64 + 10240, 80);
				i70261f6504c9f3df(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, splat64(a0 as u64), a1, v17, v18);
				v21 = fla(cx.fp as u64 + 29184, 80);
				cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 29184), &v1, 80);
				cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 10240), &v1, 80);
				v24 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(16 * r))));
					v33 = ib3a3ad45f879f80f(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v26, a0, v11, v32);
					v34 = fla(cx.fp as u64 + 19712, 80);
					i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v26, a0, v33);
					v36 = fla(cx.fp as u64 + 31744, 80);
					cpyb((cx.fp as u64 + 19712), (cx.fp as u64 + 31744), &v26, 80);
					v38 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v26, v34, v32, a2);
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v6 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(16 * r))));
				v45 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v27, v16, v44, a2);
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabee3c4699e7eecc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		if4e3f51396e6b45e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v3, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 39424, 64);
		cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v3, 64);
		v41 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v3);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v49 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v51 = lda_u32(add64(v49, splat64(20u64 as u64)), v46);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v46, 64);
			v53 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v46);
			v57 = cgt_r(v51, v55);
			v58 = bic_r(v46, v57);
			v59 = bsl_r(v58, v55, v51);
			v60 = fla(cx.fp as u64 + 25088, 216);
			i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
			v62 = fla(cx.fp as u64 + 54784, 216);
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v46, 216);
			v64 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
			v65 = fla(cx.fp as u64 + 32000, 216);
			i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
			cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v46, 216);
			v69 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v70 = add_r(v64, v69);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v46, 64);
			v72 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v74 = lda_u32(add64(v72, splat64(4u64 as u64)), v46);
			v75 = mul_r(v70, v74);
			v77 = cgt_r(v59, v75);
			v78 = bic_r(v46, v77);
			v80 = bsl_r(v46, bsl_r(v78, v75, v59), splat(0u32 as u32));
			v83 = v80;
			break 'b6;
		} else {
			v83 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v83;
}

