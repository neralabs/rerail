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
pub(super) unsafe fn i4ab6bda0ed348258(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v26: R<1>;
	let mut v56: u32;
	let mut v58: R<1>;
	let mut v69: bool;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v144: R<1>;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v156: R<2>;
	let mut v160: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v248: bool;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v233: u32;
	let mut v234: bool;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v309: bool;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: u32;
	let mut v283: u32;
	let mut v284: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v366: bool;
	let mut v294: R<1>;
	let mut v338: u32;
	let mut v339: u32;
	let mut v340: bool;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v409: bool;
	let mut v303: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v387: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v361: R<1>;
	let mut v397: R<1>;
	let mut v444: u32;
	let mut v445: u32;
	let mut v446: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v468: bool;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v615: bool;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v589: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v511: R<1>;
	let mut v514: R<1>;
	let mut v650: R<1>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v997: u64;
	let mut v998: u32;
	let mut v999: u32;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v681: u32;
	let mut v682: u32;
	let mut v683: bool;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v1038: u64;
	let mut v1040: u32;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: bool;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v568: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v709: bool;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v1048: u64;
	let mut v574: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v577: bool;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v585: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: bool;
	let mut v994: R<1>;
	let mut v582: R<1>;
	let mut v717: R<1>;
	let mut v719: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v757: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v767: R<1>;
	let mut v769: R<2>;
	let mut v770: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v786: bool;
	let mut v780: R<1>;
	let mut v781: bool;
	let mut v814: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v788: R<1>;
	let mut v990: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v827: R<1>;
	let mut v830: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v789: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v802: R<2>;
	let mut v803: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v841: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v877: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v878: bool;
	let mut v954: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: bool;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v956: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v897: R<1>;
	let mut v964: R<1>;
	let mut v967: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v903: u32;
	let mut v904: u32;
	let mut v905: u32;
	let mut v906: bool;
	let mut v907: R<1>;
	let mut v910: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v978: R<1>;
	let mut v981: R<1>;
	let mut v983: R<2>;
	let mut v984: R<1>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: bool;
	let mut v931: R<1>;
	let mut v933: R<1>;
	let mut v939: R<1>;
	let mut v940: bool;
	let mut v943: R<1>;
	let mut v945: R<1>;
	v26 = k;
	v56 = 0u32;
	v58 = R([vdupq_n_u32(0); 1]);
	v69 = false;
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (cx.fp as u64 + 7936);
	v89 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v91 = (cx.fp as u64 + 60928);
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v26, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v26, v133);
		v135 = bic_r(v26, v134);
		v136 = any(&v135);
		if v136 {
			'b13: {
				v147 = fla(cx.fp as u64 + 19968, 216);
				v148 = fla(cx.fp as u64 + 26880, 216);
				v150 = splat(if ((v105 == v105)) { u32::MAX } else { 0 });
				v151 = bic_r(v135, v150);
				v152 = any(&v151);
				if v152 {
					i862537cc68cb9a89(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, splat64(v88 as u64), splat64(v105 as u64));
					v156 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v135, 216);
					break 'b13;
				} else {
					i79d6097bbbc7b6ed(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v88, v105);
					v160 = (cx.fp as u64 + 58880);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v160 as u64); 8], &v135, 216);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v135, 216);
			v165 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v166 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v88, v165);
			v167 = if4db0f213e6a9bad(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, splat64(v88 as u64), splat64(v105 as u64));
			v169 = (((v166.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v170 = v166.wrapping_add(504u64);
			v171 = (((v170 as u64)) as *const u32).read_unaligned();
			(v173, v174, v175) = (v135, splat(0u32 as u32), splat(v56 as u32));
			'l14: loop {
				'b19: {
					v176 = any(&v173);
					if v176 {
						v179 = clt_r(v174, v167);
						v180 = and_r(v173, v179);
						v181 = any(&v180);
						if v181 {
							'b26: {
								v185 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v174));
								v188 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v180, v185), 1);
								v189 = add_r(v185, splat(4u32 as u32));
								v192 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v180, v189), 1);
								v193 = add_r(v185, splat(12u32 as u32));
								v196 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v180, v193), 1);
								v197 = ceq_r(v196, splat(0u32 as u32));
								v200 = and_r(v197, cgt_r(v192, splat(0u32 as u32)));
								v201 = and_r(v180, v200);
								v202 = any(&v201);
								if v202 {
									'b30: {
										v206 = add_r(splat(v169 as u32), mul_r(splat(4u32 as u32), v188));
										v209 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v201, v206), 1);
										v210 = add_r(v209, splat(20u32 as u32));
										v213 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v201, v210), 1);
										v214 = cne_r(v213, splat(0u32 as u32));
										v215 = v214;
										v216 = and_r(v201, v215);
										v217 = any(&v216);
										if v217 {
											v233 = (words1(v209)[first(&v216)] as u32);
											v234 = ia42fbeb918715b69(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v216, v166, v233);
											v235 = bsl_r(v216, splat(if v234 { u32::MAX } else { 0 }), v214);
											v238 = v235;
											break 'b30;
										} else {
											v238 = v214;
											break 'b30;
										}
									}
									v239 = bsl_r(v201, v238, splat(if false { u32::MAX } else { 0 }));
									v220 = v239;
									break 'b26;
								} else {
									v220 = splat(if false { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							v221 = add_r(v185, splat(8u32 as u32));
							v223 = add64(splat64(v166 as u64), cat_w(v221, R([vdupq_n_u32(0); 1])));
							v224 = v220;
							v225 = and_r(v180, v224);
							v226 = bic_r(v180, v224);
							v228 = bsl_r(v226, splat(0u32 as u32), bsl_r(v225, splat(1u32 as u32), v175));
							{ let i = words1(v221); stj_u32(v180, v228, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v230 = bic_r(v180, v134);
							v231 = any(&v230);
							if v231 {
								v242 = bsl_r(v230, add_r(v174, splat(1u32 as u32)), v174);
								(v173, v174, v175) = (v230, v242, v228);
								continue 'l14;
							} else {
								(v245, v246, v247) = (v135, splat(0u32 as u32), splat(v56 as u32));
								break 'b19;
							}
						} else {
							(v245, v246, v247) = (v135, splat(0u32 as u32), splat(v56 as u32));
							break 'b19;
						}
					} else {
						(v245, v246, v247) = (v135, splat(0u32 as u32), splat(v56 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b29: {
						v248 = any(&v245);
						if v248 {
							v251 = clt_r(v246, v167);
							v252 = and_r(v245, v251);
							v253 = any(&v252);
							if v253 {
								'b37: {
									v257 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v246));
									v258 = add_r(v257, splat(8u32 as u32));
									v260 = add64(splat64(v166 as u64), cat_w(v258, R([vdupq_n_u32(0); 1])));
									v261 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v252, v258), 1);
									v263 = cne_r(and_r(v261, splat(1u32 as u32)), splat(0u32 as u32));
									v264 = v263;
									v265 = and_r(v252, v264);
									v266 = any(&v265);
									if v266 {
										v271 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v265, v257), 1);
										v273 = add_r(splat(v169 as u32), mul_r(splat(4u32 as u32), v271));
										v276 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v265, v273), 1);
										v277 = add_r(v276, splat(8u32 as u32));
										v280 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v265, v277), 1);
										v281 = bsl_r(v265, v280, v247);
										v282 = (words1(v167)[first(&v265)] as u32);
										v283 = (words1(v281)[first(&v265)] as u32);
										v284 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v265, v166, v282, v169, v283, v283);
										v285 = bsl_r(v265, splat(if v284 { u32::MAX } else { 0 }), v263);
										(v288, v289) = (v285, v281);
										break 'b37;
									} else {
										(v288, v289) = (v263, v247);
										break 'b37;
									}
								}
								'b47: {
									v290 = v288;
									v291 = and_r(v252, v290);
									v292 = any(&v291);
									if v292 {
										v294 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v291, v258), 1);
										{ let i = words1(v258); stj_u32(v291, orr_r(v294, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v299 = bic_r(v252, v134);
								v300 = any(&v299);
								if v300 {
									v303 = bsl_r(v299, add_r(v246, splat(1u32 as u32)), v246);
									(v245, v246, v247) = (v299, v303, v289);
									continue 'l19;
								} else {
									(v306, v307, v308) = (v135, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
									break 'b29;
								}
							} else {
								(v306, v307, v308) = (v135, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
								break 'b29;
							}
						} else {
							(v306, v307, v308) = (v135, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
							break 'b29;
						}
					}
					'l29: loop {
						'b40: {
							v309 = any(&v306);
							if v309 {
								v312 = clt_r(v307, v167);
								v313 = and_r(v306, v312);
								v314 = any(&v313);
								if v314 {
									'b48: {
										v318 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v307));
										v319 = add_r(v318, splat(12u32 as u32));
										v322 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v313, v319), 1);
										v323 = ceq_r(v322, splat(0u32 as u32));
										v324 = v323;
										v325 = and_r(v313, v324);
										v326 = add_r(v318, splat(4u32 as u32));
										v329 = ld_u32(base_on(&v325, 0u64.wrapping_add((v166 as u64))), ix_on(v325, v326), 1);
										v332 = bsl_r(v313, and_r(v323, cgt_r(v329, splat(0u32 as u32))), v308);
										v333 = v332;
										v334 = and_r(v313, v333);
										v335 = any(&v334);
										if v335 {
											v338 = (words1(v167)[first(&v334)] as u32);
											v339 = (words1(v307)[first(&v334)] as u32);
											v340 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v334, v166, v338, v169, v339);
											v341 = bsl_r(v334, splat(if v340 { u32::MAX } else { 0 }), v332);
											v344 = v341;
											break 'b48;
										} else {
											v344 = v332;
											break 'b48;
										}
									}
									'b60: {
										v345 = v344;
										v346 = and_r(v313, v345);
										v347 = any(&v346);
										if v347 {
											v349 = add_r(v318, splat(8u32 as u32));
											v351 = add64(splat64(v166 as u64), cat_w(v349, R([vdupq_n_u32(0); 1])));
											v352 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v346, v349), 1);
											{ let i = words1(v349); stj_u32(v346, orr_r(v352, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b60;
										} else {
											break 'b60;
										}
									}
									v357 = bic_r(v313, v134);
									v358 = any(&v357);
									if v358 {
										v361 = bsl_r(v357, add_r(v307, splat(1u32 as u32)), v307);
										(v306, v307, v308) = (v357, v361, v332);
										continue 'l29;
									} else {
										(v364, v365) = (v135, splat(0u32 as u32));
										break 'b40;
									}
								} else {
									(v364, v365) = (v135, splat(0u32 as u32));
									break 'b40;
								}
							} else {
								(v364, v365) = (v135, splat(0u32 as u32));
								break 'b40;
							}
						}
						'l40: loop {
							'b51: {
								v366 = any(&v364);
								if v366 {
									v369 = clt_r(v365, v167);
									v370 = and_r(v364, v369);
									v371 = any(&v370);
									if v371 {
										'b61: {
											v375 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v365));
											v376 = add_r(v375, splat(8u32 as u32));
											v379 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v370, v376), 1);
											v382 = cne_r(and_r(v379, splat(8u32 as u32)), splat(0u32 as u32));
											v383 = and_r(v370, v382);
											v384 = any(&v383);
											if v384 {
												v387 = add_r(v375, splat(12u32 as u32));
												{ let i = words1(v387); stj_u32(v383, splat(9u32 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b61;
											} else {
												break 'b61;
											}
										}
										v393 = bic_r(v370, v134);
										v394 = any(&v393);
										if v394 {
											v397 = bsl_r(v393, add_r(v365, splat(1u32 as u32)), v365);
											(v364, v365) = (v393, v397);
											continue 'l40;
										} else {
											(v400, v401, v402, v403, v404, v405, v406, v407, v408) = (v135, splat(0u32 as u32), splat(v56 as u32), splat(v56 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b51;
										}
									} else {
										(v400, v401, v402, v403, v404, v405, v406, v407, v408) = (v135, splat(0u32 as u32), splat(v56 as u32), splat(v56 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b51;
									}
								} else {
									(v400, v401, v402, v403, v404, v405, v406, v407, v408) = (v135, splat(0u32 as u32), splat(v56 as u32), splat(v56 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									break 'b51;
								}
							}
							'l51: loop {
								'b64: {
									v409 = any(&v400);
									if v409 {
										v418 = clt_r(v401, v167);
										v419 = and_r(v400, v418);
										v420 = any(&v419);
										if v420 {
											'b74: {
												v424 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v401));
												v427 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v419, v424), 1);
												v428 = add_r(v424, splat(4u32 as u32));
												v431 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v419, v428), 1);
												v432 = add_r(v424, splat(12u32 as u32));
												v435 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v419, v432), 1);
												v437 = cne_r(v435, splat(0u32 as u32));
												v438 = and_r(v419, v437);
												v439 = bic_r(v419, v438);
												v440 = bic_r(v439, v134);
												v441 = any(&v440);
												if v441 {
													v444 = (words1(v167)[first(&v440)] as u32);
													v445 = (words1(v401)[first(&v440)] as u32);
													v446 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v440, v166, v444, v169, v445);
													(v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v440, splat(0u32 as u32), v402, v403, v404, v405, v406, v407, v408);
													'l73: loop {
														v468 = any(&v459);
														if v468 {
															v471 = clt_r(v460, v431);
															v472 = and_r(v459, v471);
															v473 = any(&v472);
															if v473 {
																'b93: {
																	v478 = add_r(splat(v169 as u32), mul_r(splat(4u32 as u32), add_r(v427, v460)));
																	v481 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v472, v478), 1);
																	v482 = add_r(v481, splat(20u32 as u32));
																	v485 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v472, v482), 1);
																	v487 = ceq_r(v485, splat(0u32 as u32));
																	v488 = and_r(v472, v487);
																	v489 = bsl_r(v488, splat(0u32 as u32), v461);
																	v490 = bic_r(v472, v488);
																	v492 = ceq_r(v485, splat(2u32 as u32));
																	v493 = and_r(v490, v492);
																	v494 = bsl_r(v493, splat(3u32 as u32), v489);
																	v495 = orr_r(v488, v493);
																	v496 = bic_r(v490, v495);
																	v497 = add_r(v481, splat(16u32 as u32));
																	v500 = ld_u32(base_on(&v496, 0u64.wrapping_add((v166 as u64))), ix_on(v496, v497), 1);
																	v502 = ceq_r(v500, splat(4294967295u32 as u32));
																	v503 = and_r(v496, v502);
																	v504 = bic_r(v496, v502);
																	v506 = bsl_r(v504, splat(2u32 as u32), bsl_r(v503, splat(1u32 as u32), v462));
																	v507 = bsl_r(v496, v506, v494);
																	if v446 {
																		v511 = bsl_r(v472, ceq_r(v507, splat(3u32 as u32)), splat(if v446 { u32::MAX } else { 0 }));
																		v514 = v511;
																		break 'b93;
																	} else {
																		v514 = splat(if v446 { u32::MAX } else { 0 });
																		break 'b93;
																	}
																}
																'b104: {
																	v515 = v514;
																	v516 = and_r(v472, v515);
																	v517 = bic_r(v472, v516);
																	v518 = bic_r(v517, v134);
																	v519 = any(&v518);
																	if v519 {
																		'b111: {
																			v522 = ceq_r(v507, splat(0u32 as u32));
																			v523 = and_r(v518, v522);
																			v524 = bic_r(v518, v522);
																			v526 = bsl_r(v523, add_r(v463, splat(1u32 as u32)), v463);
																			v528 = ceq_r(v507, splat(1u32 as u32));
																			v529 = and_r(v524, v528);
																			v530 = bic_r(v524, v528);
																			v532 = bsl_r(v529, add_r(v464, splat(1u32 as u32)), v464);
																			v533 = ceq_r(v507, splat(2u32 as u32));
																			v534 = v533;
																			v535 = and_r(v530, v534);
																			v536 = bic_r(v530, v534);
																			v538 = bsl_r(v535, add_r(v465, splat(1u32 as u32)), v465);
																			v540 = bsl_r(v536, add_r(v466, splat(1u32 as u32)), v466);
																			v541 = and_r(v518, v534);
																			v542 = any(&v541);
																			if v542 {
																				'b118: {
																					v554 = add_r(add_r(v481, splat(48u32 as u32)), splat(4u32 as u32));
																					v557 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v541, v554), 1);
																					v558 = add_r(v481, splat(8u32 as u32));
																					v561 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v541, v558), 1);
																					v562 = ceq_r(v557, v561);
																					v563 = v562;
																					v564 = bic_r(v541, v563);
																					v565 = any(&v564);
																					if v565 {
																						v574 = (words1(v167)[first(&v564)] as u32);
																						v575 = (words1(v557)[first(&v564)] as u32);
																						v576 = (words1(v561)[first(&v564)] as u32);
																						v577 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v564, v166, v574, v169, v575, v576);
																						v578 = bsl_r(v564, splat(if v577 { u32::MAX } else { 0 }), v562);
																						v581 = v578;
																						break 'b118;
																					} else {
																						v581 = v562;
																						break 'b118;
																					}
																				}
																				v582 = bsl_r(v541, v581, v533);
																				v568 = v582;
																				break 'b111;
																			} else {
																				v568 = v533;
																				break 'b111;
																			}
																		}
																		v569 = v568;
																		v570 = and_r(v518, v569);
																		v572 = bsl_r(v570, add_r(v467, splat(1u32 as u32)), v467);
																		(v545, v546, v547, v548, v549) = (v526, v532, v538, v540, v572);
																		break 'b104;
																	} else {
																		(v545, v546, v547, v548, v549) = (v463, v464, v465, v466, v467);
																		break 'b104;
																	}
																}
																v550 = bic_r(v472, v134);
																v551 = any(&v550);
																if v551 {
																	v585 = bsl_r(v550, add_r(v460, splat(1u32 as u32)), v460);
																	(v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v550, v585, v507, v506, v545, v546, v547, v548, v549);
																	continue 'l73;
																} else {
																	(v449, v450, v451, v452, v453, v454, v455) = (v507, v506, v545, v546, v547, v548, v549);
																	break 'b74;
																}
															} else {
																(v449, v450, v451, v452, v453, v454, v455) = (v461, v462, v463, v464, v465, v466, v467);
																break 'b74;
															}
														} else {
															(v449, v450, v451, v452, v453, v454, v455) = (v461, v462, v463, v464, v465, v466, v467);
															break 'b74;
														}
													}
												} else {
													(v449, v450, v451, v452, v453, v454, v455) = (v402, v403, v404, v405, v406, v407, v408);
													break 'b74;
												}
											}
											v456 = bic_r(v419, v134);
											v457 = any(&v456);
											if v457 {
												v589 = bsl_r(v456, add_r(v401, splat(1u32 as u32)), v401);
												(v400, v401, v402, v403, v404, v405, v406, v407, v408) = (v456, v589, v449, v450, v451, v452, v453, v454, v455);
												continue 'l51;
											} else {
												(v411, v412, v413, v414, v415) = (v451, v452, v453, v455, v454);
												break 'b64;
											}
										} else {
											(v411, v412, v413, v414, v415) = (v404, v405, v406, v408, v407);
											break 'b64;
										}
									} else {
										(v411, v412, v413, v414, v415) = (v404, v405, v406, v408, v407);
										break 'b64;
									}
								}
								if v136 {
									v593 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v411));
									v595 = add_r(v593, mul_r(splat(4u32 as u32), v412));
									v597 = add_r(v595, mul_r(splat(4u32 as u32), v413));
									(v600, v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614) = (v135, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v56 as u32), splat(v56 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v414, splat(0u32 as u32));
									'l75: loop {
										'b86: {
											v615 = any(&v600);
											if v615 {
												v625 = clt_r(v601, v167);
												v626 = and_r(v600, v625);
												v627 = any(&v626);
												if v627 {
													'b94: {
														v631 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v601));
														v634 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v626, v631), 1);
														v635 = add_r(v631, splat(4u32 as u32));
														v638 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v626, v635), 1);
														v639 = add_r(v631, splat(12u32 as u32));
														v642 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v626, v639), 1);
														v644 = cne_r(v642, splat(0u32 as u32));
														v645 = and_r(v626, v644);
														v646 = any(&v645);
														if v646 {
															v650 = bsl_r(v645, add_r(v602, splat(1u32 as u32)), v602);
															v651 = fla(cx.fp as u64 + 20144, 216);
															v652 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
															v653 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v645, v88, v652, v601, 0u32);
															v654 = lo::<1, 2>(v653);
															v655 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
															v656 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v645, v88, v655, v601, 1u32);
															v657 = lo::<1, 2>(v656);
															v658 = ceq_r(v603, splat(0u32 as u32));
															v660 = orr_r(v658, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v654.0[r]), vreinterpretq_s32_u32(v604.0[r])))));
															v661 = ceq_r(v654, v604);
															v665 = orr_r(v660, and_r(v661, clt_r(v657, v605)));
															v666 = and_r(v645, v665);
															v667 = bsl_r(v666, v654, v604);
															v668 = bsl_r(v666, v657, v605);
															v669 = bsl_r(v666, v642, v603);
															(v672, v673, v674, v675, v676) = (v645, v650, v669, v667, v668);
															break 'b94;
														} else {
															(v672, v673, v674, v675, v676) = (v58, v602, v603, v604, v605);
															break 'b94;
														}
													}
													'b106: {
														v677 = bic_r(v626, v672);
														v678 = bic_r(v677, v134);
														v679 = any(&v678);
														if v679 {
															v681 = (words1(v167)[first(&v678)] as u32);
															v682 = (words1(v601)[first(&v678)] as u32);
															v683 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v678, v166, v681, v169, v682);
															(v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708) = (v678, splat(0u32 as u32), v606, v607, v608, v609, v610, v611, v612, v613, v614);
															'l105: loop {
																v709 = any(&v698);
																if v709 {
																	v712 = clt_r(v699, v638);
																	v713 = and_r(v698, v712);
																	v714 = any(&v713);
																	if v714 {
																		'b123: {
																			v717 = add_r(v634, v699);
																			v719 = add_r(splat(v169 as u32), mul_r(splat(4u32 as u32), v717));
																			v722 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v713, v719), 1);
																			v723 = add_r(v722, splat(24u32 as u32));
																			v726 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v713, v723), 1);
																			v727 = add_r(v722, splat(48u32 as u32));
																			v728 = add_r(v722, splat(20u32 as u32));
																			v731 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v713, v728), 1);
																			v733 = ceq_r(v731, splat(0u32 as u32));
																			v734 = and_r(v713, v733);
																			v735 = bsl_r(v734, splat(0u32 as u32), v700);
																			v736 = bic_r(v713, v734);
																			v738 = ceq_r(v731, splat(2u32 as u32));
																			v739 = and_r(v736, v738);
																			v740 = bsl_r(v739, splat(3u32 as u32), v735);
																			v741 = orr_r(v734, v739);
																			v742 = bic_r(v736, v741);
																			v743 = add_r(v722, splat(16u32 as u32));
																			v746 = ld_u32(base_on(&v742, 0u64.wrapping_add((v166 as u64))), ix_on(v742, v743), 1);
																			v748 = ceq_r(v746, splat(4294967295u32 as u32));
																			v749 = and_r(v742, v748);
																			v750 = bic_r(v742, v748);
																			v752 = bsl_r(v750, splat(2u32 as u32), bsl_r(v749, splat(1u32 as u32), v701));
																			v753 = bsl_r(v742, v752, v740);
																			if v683 {
																				v757 = bsl_r(v713, ceq_r(v753, splat(3u32 as u32)), splat(if v683 { u32::MAX } else { 0 }));
																				v760 = v757;
																				break 'b123;
																			} else {
																				v760 = splat(if v683 { u32::MAX } else { 0 });
																				break 'b123;
																			}
																		}
																		'b127: {
																			v761 = v760;
																			v762 = and_r(v713, v761);
																			v763 = bic_r(v713, v762);
																			v764 = bic_r(v763, v134);
																			v765 = any(&v764);
																			if v765 {
																				v767 = add_r(v722, splat(8u32 as u32));
																				v769 = add64(splat64(v166 as u64), cat_w(v767, R([vdupq_n_u32(0); 1])));
																				v770 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v764, v767), 1);
																				(v783, v784, v785) = (v764, splat(0u32 as u32), splat(4294967295u32 as u32));
																				'l126: loop {
																					'b134: {
																						v786 = any(&v783);
																						if v786 {
																							v814 = clt_r(v784, splat(8u32 as u32));
																							v817 = and_r(v814, ceq_r(v785, splat(4294967295u32 as u32)));
																							v818 = and_r(v783, v817);
																							v819 = any(&v818);
																							if v819 {
																								v822 = cne_r(v770, splat(0u32 as u32));
																								v823 = v822;
																								v824 = and_r(v818, v823);
																								v827 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v784)));
																								v830 = ld_u32(base_on(&v824, 0u64.wrapping_add((v166 as u64))), ix_on(v824, v827), 1);
																								v833 = and_r(v822, ceq_r(v830, v770));
																								v834 = and_r(v818, v833);
																								v835 = bsl_r(v834, v784, v785);
																								v836 = bic_r(v818, v134);
																								v837 = any(&v836);
																								if v837 {
																									v841 = bsl_r(v836, add_r(v784, splat(1u32 as u32)), v784);
																									(v783, v784, v785) = (v836, v841, v835);
																									continue 'l126;
																								} else {
																									v788 = v835;
																									break 'b134;
																								}
																							} else {
																								v788 = v785;
																								break 'b134;
																							}
																						} else {
																							v788 = v785;
																							break 'b134;
																						}
																					}
																					'b139: {
																						v789 = add_r(v722, splat(44u32 as u32));
																						{ let i = words1(v789); stj_u32(v764, v788, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v793 = ceq_r(v788, splat(4294967295u32 as u32));
																						v794 = ceq_r(v753, splat(0u32 as u32));
																						v796 = and_r(v793, v794);
																						v797 = and_r(v764, v796);
																						v799 = bsl_r(v797, add_r(v702, splat(1u32 as u32)), v702);
																						v800 = add_r(v722, splat(28u32 as u32));
																						v802 = add64(splat64(v166 as u64), cat_w(v800, R([vdupq_n_u32(0); 1])));
																						v803 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v764, v800), 1);
																						v805 = cgt_r(v803, v703);
																						v806 = and_r(v764, v805);
																						v807 = ld_u32(base_on(&v806, 0u64.wrapping_add((v166 as u64))), ix_on(v806, v800), 1);
																						v808 = bsl_r(v806, v807, v703);
																						v809 = v794;
																						v810 = and_r(v764, v809);
																						v811 = bic_r(v764, v809);
																						v812 = any(&v810);
																						if v812 {
																							v845 = bsl_r(v810, add_r(v704, splat(1u32 as u32)), v704);
																							v847 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v704));
																							{ let i = words1(v847); stj_u32(v810, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v853 = v845;
																							break 'b139;
																						} else {
																							v853 = v704;
																							break 'b139;
																						}
																					}
																					'b144: {
																						v854 = any(&v811);
																						if v854 {
																							'b145: {
																								v857 = ceq_r(v753, splat(1u32 as u32));
																								v858 = and_r(v811, v857);
																								v859 = bic_r(v811, v857);
																								v860 = any(&v858);
																								if v860 {
																									v869 = bsl_r(v858, add_r(v705, splat(1u32 as u32)), v705);
																									v871 = add_r(v593, mul_r(splat(4u32 as u32), v705));
																									{ let i = words1(v871); stj_u32(v858, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v877 = v869;
																									break 'b145;
																								} else {
																									v877 = v705;
																									break 'b145;
																								}
																							}
																							v878 = any(&v859);
																							if v878 {
																								'b158: {
																									v880 = ceq_r(v753, splat(2u32 as u32));
																									v881 = v880;
																									v882 = and_r(v859, v881);
																									v883 = any(&v882);
																									if v883 {
																										'b163: {
																											v886 = add_r(v727, splat(4u32 as u32));
																											v889 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v882, v886), 1);
																											v890 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v882, v767), 1);
																											v891 = ceq_r(v889, v890);
																											v892 = v891;
																											v893 = bic_r(v882, v892);
																											v894 = any(&v893);
																											if v894 {
																												v903 = (words1(v167)[first(&v893)] as u32);
																												v904 = (words1(v889)[first(&v893)] as u32);
																												v905 = (words1(v890)[first(&v893)] as u32);
																												v906 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v893, v166, v903, v169, v904, v905);
																												v907 = bsl_r(v893, splat(if v906 { u32::MAX } else { 0 }), v891);
																												v910 = v907;
																												break 'b163;
																											} else {
																												v910 = v891;
																												break 'b163;
																											}
																										}
																										v911 = bsl_r(v882, v910, v880);
																										v897 = v911;
																										break 'b158;
																									} else {
																										v897 = v880;
																										break 'b158;
																									}
																								}
																								'b166: {
																									v898 = v897;
																									v899 = and_r(v859, v898);
																									v900 = bic_r(v859, v898);
																									v901 = any(&v899);
																									if v901 {
																										v914 = bsl_r(v899, add_r(v706, splat(1u32 as u32)), v706);
																										v916 = add_r(v595, mul_r(splat(4u32 as u32), v706));
																										{ let i = words1(v916); stj_u32(v899, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v922 = v914;
																										break 'b166;
																									} else {
																										v922 = v706;
																										break 'b166;
																									}
																								}
																								v923 = any(&v900);
																								if v923 {
																									'b171: {
																										v925 = and_r(v900, v881);
																										v926 = bic_r(v900, v881);
																										v927 = any(&v925);
																										if v927 {
																											v931 = bsl_r(v925, add_r(v707, splat(1u32 as u32)), v707);
																											v933 = add_r(v595, mul_r(splat(4u32 as u32), v707));
																											{ let i = words1(v933); stj_u32(v925, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v939 = v931;
																											break 'b171;
																										} else {
																											v939 = v707;
																											break 'b171;
																										}
																									}
																									v940 = any(&v926);
																									if v940 {
																										v943 = bsl_r(v926, add_r(v708, splat(1u32 as u32)), v708);
																										v945 = add_r(v597, mul_r(splat(4u32 as u32), v708));
																										{ let i = words1(v945); stj_u32(v926, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v863, v864, v865, v866) = (v877, v922, v939, v943);
																										break 'b144;
																									} else {
																										(v863, v864, v865, v866) = (v877, v922, v939, v708);
																										break 'b144;
																									}
																								} else {
																									(v863, v864, v865, v866) = (v877, v922, v707, v708);
																									break 'b144;
																								}
																							} else {
																								(v863, v864, v865, v866) = (v877, v706, v707, v708);
																								break 'b144;
																							}
																						} else {
																							(v863, v864, v865, v866) = (v705, v706, v707, v708);
																							break 'b144;
																						}
																					}
																					(v951, v952, v953) = (v764, splat(0u32 as u32), v727);
																					'l146: loop {
																						'b155: {
																							v954 = any(&v951);
																							if v954 {
																								v959 = clt_r(v952, v726);
																								v960 = and_r(v951, v959);
																								v961 = any(&v960);
																								if v961 {
																									v964 = add_r(v953, splat(8u32 as u32));
																									v967 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v960, v964), 1);
																									v972 = bsl_r(v960, add_r(v953, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v967)))), v953);
																									v973 = bic_r(v960, v134);
																									v974 = any(&v973);
																									if v974 {
																										v978 = bsl_r(v973, add_r(v952, splat(1u32 as u32)), v952);
																										(v951, v952, v953) = (v973, v978, v972);
																										continue 'l146;
																									} else {
																										v956 = v972;
																										break 'b155;
																									}
																								} else {
																									v956 = v953;
																									break 'b155;
																								}
																							} else {
																								v956 = v953;
																								break 'b155;
																							}
																						}
																						if v683 {
																							v981 = add_r(v956, splat(12u32 as u32));
																							v983 = add64(splat64(v166 as u64), cat_w(v981, R([vdupq_n_u32(0); 1])));
																							v984 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v764, v981), 1);
																							{ let i = words1(v981); stj_u32(v764, orr_r(v984, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v773, v774, v775, v776, v777, v778, v779) = (v799, v808, v853, v863, v864, v865, v866);
																							break 'b127;
																						} else {
																							(v773, v774, v775, v776, v777, v778, v779) = (v799, v808, v853, v863, v864, v865, v866);
																							break 'b127;
																						}
																					}
																				}
																			} else {
																				(v773, v774, v775, v776, v777, v778, v779) = (v702, v703, v704, v705, v706, v707, v708);
																				break 'b127;
																			}
																		}
																		v780 = bic_r(v713, v134);
																		v781 = any(&v780);
																		if v781 {
																			v990 = bsl_r(v780, add_r(v699, splat(1u32 as u32)), v699);
																			(v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708) = (v780, v990, v753, v752, v773, v774, v775, v776, v777, v778, v779);
																			continue 'l105;
																		} else {
																			(v686, v687, v688, v689, v690, v691, v692, v693, v694) = (v753, v752, v773, v774, v775, v776, v777, v778, v779);
																			break 'b106;
																		}
																	} else {
																		(v686, v687, v688, v689, v690, v691, v692, v693, v694) = (v700, v701, v702, v703, v704, v705, v706, v707, v708);
																		break 'b106;
																	}
																} else {
																	(v686, v687, v688, v689, v690, v691, v692, v693, v694) = (v700, v701, v702, v703, v704, v705, v706, v707, v708);
																	break 'b106;
																}
															}
														} else {
															(v686, v687, v688, v689, v690, v691, v692, v693, v694) = (v606, v607, v608, v609, v610, v611, v612, v613, v614);
															break 'b106;
														}
													}
													v695 = bic_r(v626, v134);
													v696 = any(&v695);
													if v696 {
														v994 = bsl_r(v695, add_r(v601, splat(1u32 as u32)), v601);
														(v600, v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614) = (v695, v994, v673, v674, v675, v676, v686, v687, v688, v689, v690, v691, v692, v693, v694);
														continue 'l75;
													} else {
														(v617, v618, v619, v620, v621, v622) = (v673, v689, v688, v674, v675, v676);
														break 'b86;
													}
												} else {
													(v617, v618, v619, v620, v621, v622) = (v602, v609, v608, v603, v604, v605);
													break 'b86;
												}
											} else {
												(v617, v618, v619, v620, v621, v622) = (v602, v609, v608, v603, v604, v605);
												break 'b86;
											}
										}
										if v136 {
											'b101: {
												v997 = v166.wrapping_add(476u64);
												v998 = (words1(v167)[first(&v135)] as u32);
												v999 = iee62dced5573902f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v166, v998);
												(((v997 as u64)) as *mut u32).write_unaligned(v999);
												(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v617)[last(&v135)] as u32));
												(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v618)[last(&v135)] as u32));
												(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v411)[last(&v135)] as u32));
												(((v170 as u64)) as *mut u32).write_unaligned(v171);
												(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v412)[last(&v135)] as u32));
												(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v593)[last(&v135)] as u32));
												(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v413)[last(&v135)] as u32));
												(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v135)] as u32));
												(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v135)] as u32));
												(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v597)[last(&v135)] as u32));
												(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v619)[last(&v135)] as u32));
												(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v414)[last(&v135)] as u32));
												v1025 = cne_r(v620, splat(0u32 as u32));
												v1026 = and_r(v135, v1025);
												v1027 = any(&v1026);
												if v1027 {
													(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v620)[last(&v1026)] as u32));
													(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v621)[last(&v1026)] as i32));
													(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v622)[last(&v1026)] as u32));
													break 'b101;
												} else {
													break 'b101;
												}
											}
											v1038 = v113.wrapping_add(412u64);
											v1040 = (((v166.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
											(((v1038 as u64)) as *mut u32).write_unaligned(v1040.wrapping_sub(320u32));
											v1044 = cne_r(v617, splat(0u32 as u32));
											v1045 = and_r(v135, v1044);
											v1046 = any(&v1045);
											if v1046 {
												v1048 = v113.wrapping_add(360u64);
												(((v1048 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v620))[last(&v1045)] as u32));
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

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ad350da0a667c6e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v257: R<2>;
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
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v306: R<2>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 101376);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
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
					v127 = fla(cx.fp as u64 + 19968, 216);
					v128 = fla(cx.fp as u64 + 26880, 216);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v124, v53, v129, v130, true);
					v132 = fla(cx.fp as u64 + 104448, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v124, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v124, 216);
					v135 = fla(cx.fp as u64 + 33792, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20180, 216);
					v140 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v141 = fla(cx.fp as u64 + 35840, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 87552, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 87552, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 38144, 104);
					v162 = lda_u32(add64(v76, splat64(12u64 as u64)), v124);
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 84480, 64);
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 41472, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 110592, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110592), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 110592, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110592), iota(0), 104), &v124, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
					v192 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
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
						cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v203, 64);
						v208 = fla(cx.fp as u64 + 86528, 16);
						v209 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u64(v203, v209, |j| (((cx.fp as u64 + 86528)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v211 = fla(cx.fp as u64 + 86536, 16);
						v212 = fla(cx.fp as u64 + 84504, 64);
						v213 = ld_u32(((cx.fp as u64 + 84504)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v213, |j| (((cx.fp as u64 + 86536)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v215 = fla(cx.fp as u64 + 86540, 16);
						v216 = fla(cx.fp as u64 + 84524, 64);
						v217 = ld_u32(((cx.fp as u64 + 84524)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v217, |j| (((cx.fp as u64 + 86540)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v219 = fla(cx.fp as u64 + 87040, 16);
						cpy(at((cx.fp as u64 + 87040), iota(0), 16), at((cx.fp as u64 + 86528), iota(0), 16), &v203, 16);
						v221 = fla(cx.fp as u64 + 45056, 16);
						cpy(at((cx.fp as u64 + 45056), iota(0), 16), at((cx.fp as u64 + 87040), iota(0), 16), &v203, 16);
						v223 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
						v224 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
						v225 = fla(cx.fp as u64 + 33808, 64);
						v226 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
						v227 = fla(cx.fp as u64 + 33812, 64);
						v228 = ld_u32(((cx.fp as u64 + 33812)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v203, 64);
						v230 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
						v232 = lda_u32(add64(v230, splat64(0u64 as u64)), v203);
						v233 = (((cx.fp as u64 + 33808).wrapping_add(first(&v203) as u64 * 64)) as *const u32).read_unaligned();
						i8715ba864b767bb5(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v203, v221, v223, 24u32, v224, v233, v228, v232, v95);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v237 = any(&v204);
				if v237 {
					'b23: {
						v239 = fla(cx.fp as u64 + 54784, 480);
						v240 = (l64(v127)[first(&v204)] as u64);
						v242 = eq64(v127, splat64(v240 as u64));
						v243 = bic_r(v204, v242);
						v244 = (l64(v159)[first(&v204)] as u64);
						v246 = eq64(v159, splat64(v244 as u64));
						v247 = bic_r(v204, v246);
						v248 = orr_r(v243, v247);
						v249 = any(&v248);
						if v249 {
							i1ded93c931ee16fd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v127, v159);
							v253 = fla(cx.fp as u64 + 121856, 480);
							cpy(at((cx.fp as u64 + 54784), iota(0), 480), at((cx.fp as u64 + 121856), iota(0), 480), &v204, 480);
							break 'b23;
						} else {
							i73854fd3e995eb4b(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v240, v244);
							v257 = fla(cx.fp as u64 + 121856, 480);
							cpy(at((cx.fp as u64 + 54784), iota(0), 480), at((cx.fp as u64 + 121856), iota(0), 480), &v204, 480);
							break 'b23;
						}
					}
					'b26: {
						v260 = fla(cx.fp as u64 + 45568, 288);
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
							i5f7a50897e3d520e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v160, v239, v159);
							v274 = fla(cx.fp as u64 + 112640, 288);
							cpy(at((cx.fp as u64 + 45568), iota(0), 288), at((cx.fp as u64 + 112640), iota(0), 288), &v204, 288);
							break 'b26;
						} else {
							if1be9154bd37cd61(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v261, v265, v244);
							v278 = (cx.fp as u64 + 112640);
							cpy(at((cx.fp as u64 + 45568), iota(0), 288), [(v278 as u64); 8], &v204, 288);
							break 'b26;
						}
					}
					'b29: {
						v281 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
						v282 = ld_u64(((cx.fp as u64 + 38144)) as *const u8, iota(0), 104);
						v283 = fla(cx.fp as u64 + 38168, 104);
						v284 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
						v285 = fla(cx.fp as u64 + 38172, 104);
						v286 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
						v287 = fla(cx.fp as u64 + 70144, 216);
						v288 = any(&v243);
						if v288 {
							icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v127);
							v291 = fla(cx.fp as u64 + 100352, 216);
							cpy(at((cx.fp as u64 + 70144), iota(0), 216), at((cx.fp as u64 + 100352), iota(0), 216), &v204, 216);
							break 'b29;
						} else {
							icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v240);
							v295 = fla(cx.fp as u64 + 100352, 216);
							cpy(at((cx.fp as u64 + 70144), iota(0), 216), at((cx.fp as u64 + 100352), iota(0), 216), &v204, 216);
							break 'b29;
						}
					}
					'b32: {
						v298 = ld_u32(((cx.fp as u64 + 70144)) as *const u8, iota(0), 216);
						v299 = fla(cx.fp as u64 + 77056, 216);
						if v288 {
							icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v127);
							v302 = fla(cx.fp as u64 + 100352, 216);
							cpy(at((cx.fp as u64 + 77056), iota(0), 216), at((cx.fp as u64 + 100352), iota(0), 216), &v204, 216);
							break 'b32;
						} else {
							icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v240);
							v306 = fla(cx.fp as u64 + 100352, 216);
							cpy(at((cx.fp as u64 + 77056), iota(0), 216), at((cx.fp as u64 + 100352), iota(0), 216), &v204, 216);
							break 'b32;
						}
					}
					v310 = ld_u32(((cx.fp as u64 + 77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v311 = add_r(v298, v310);
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v204, 64);
					v313 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v315 = lda_u32(add64(v313, splat64(4u64 as u64)), v204);
					v316 = mul_r(v311, v315);
					i6624071eef07b4ce(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v204, v260, v281, 32u32, v282, v284, v286, v316, sub_r(v95, v200));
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
		i48ea651819d0ef5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `text_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b87baa63414af86(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: R<1>;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v64: u32;
	let mut v166: R<1>;
	let mut v164: R<1>;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: R<1>;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 92u32, a2);
							v41 = splat(v101 as u32);
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 34u32, a2);
															(v111, v112) = (v12, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v11);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v11);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v11);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v11);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v11);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, splat(v11 as u32));
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v12, v144);
													break 'b28;
												} else {
													v41 = splat(v112 as u32);
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v12, v148);
												break 'b30;
											} else {
												v41 = splat(v116 as u32);
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v12, v152);
											break 'b29;
										} else {
											v41 = splat(v120 as u32);
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v12, v156);
										break 'b31;
									} else {
										v41 = splat(v124 as u32);
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = i1f75e03b2b16dc33(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = splat(4294967295u32 as u32);
											break 'b51;
										} else {
											v164 = i932933706886ed91(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, splat(v159 as u32), a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = bsl_r(v127, v166, splat(v128 as u32));
									(v131, v132) = (v12, v167);
									break 'b32;
								} else {
									v41 = splat(v128 as u32);
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = i659dbfae35648758(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v131, 92u32, a2);
								v173 = bsl_r(v131, splat(v172 as u32), v132);
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = splat(v55 as u32);
								break 'b3;
							}
						} else {
							v41 = splat(v55 as u32);
							break 'b3;
						}
					} else {
						v41 = splat(v55 as u32);
						break 'b3;
					}
				}
			} else {
				v41 = splat(v55 as u32);
				break 'b3;
			}
		}
	}
	return v41;
}

/// `enc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b89d7d9074421e0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v24: u32;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v10.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(v14.wrapping_add(a1).wrapping_mul(v16).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
	return v24.checked_rem(v16).unwrap_or(0);
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b953f0061a90d1f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b963df603fad889(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i0070e54b84773150(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i548cb13e0e2a9cc9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b99a18e56604ab6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v50: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v117: R<1>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v183: u64;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u64;
	let mut v199: bool;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v248: R<1>;
	v10 = k;
	v50 = 0u64;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64 + 7936);
	v61 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64 + 43520);
	{ let f = [(v63 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v60 as u64) as *mut u8, 176); }
	v66 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a5, a3, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v88 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v93 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v88, splat(v93 as u32));
			v95 = v94;
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v100 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v101 = (v100 != 0u32);
					if v101 {
						v116 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v114 = bsl_r(v96, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
						v116 = v114;
						break 'b8;
					}
				}
				v117 = bsl_r(v96, v116, v94);
				v104 = v117;
				break 'b7;
			} else {
				v104 = v94;
				break 'b7;
			}
		}
		v105 = v104;
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			v120 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v107, v60, v120);
			v123 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v107, v60, v123);
			v126 = (((v124.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v126 as u32), v88), splat(3u32 as u32))));
			v133 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v107, v130), 1);
			v134 = (((v77 as u64)) as *const u32).read_unaligned();
			v137 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v138 = and_r(v107, v137);
			v139 = orr_r(v106, v138);
			v140 = bic_r(v107, v139);
			v141 = any(&v140);
			if v141 {
				v144 = v74.wrapping_add(20u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v140, v60, v145);
				v147 = i05b49dd6d433665e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v140, splat64(v121 as u64), splat64(v146 as u64), splat64(v124 as u64), v88, v134, 3u32);
				v149 = ceq_r(v147, splat(4294967295u32 as u32));
				v150 = and_r(v140, v149);
				v151 = orr_r(v139, v150);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					'b17: {
						v156 = fla(cx.fp as u64 + 21248, 48);
						v157 = v74.wrapping_add(24u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v158);
						v161 = (((v74.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v161);
						v164 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v166 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v167 = fla(cx.fp as u64 + 22784, 48);
						v169 = splat(if ((v159 == v159)) { u32::MAX } else { 0 });
						v170 = bic_r(v152, v169);
						v172 = splat(if ((v162 == v162)) { u32::MAX } else { 0 });
						v173 = bic_r(v152, v172);
						v174 = orr_r(v170, v173);
						v175 = any(&v174);
						if v175 {
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v74, splat64(v159 as u64), splat64(v162 as u64), 8u32, v164, v166);
							v179 = fla(cx.fp as u64 + 29696, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 29696), iota(0), 48), &v152, 48);
							break 'b17;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v74, v159, v162, 8u32, v164, v166);
							v183 = (cx.fp as u64 + 29696);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v183 as u64); 8], &v152, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v152, 48);
						v187 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, splat64(v121 as u64), splat64(v124 as u64), v88, v134);
						v188 = v187;
						v189 = and_r(v152, v188);
						v190 = bic_r(v152, v188);
						v191 = any(&v189);
						if v191 {
							v194 = (((v74.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v189, v60, v194);
							v198 = v195;
							break 'b20;
						} else {
							v198 = v50;
							break 'b20;
						}
					}
					'b23: {
						v199 = any(&v190);
						if v199 {
							v202 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v190, v60, v202);
							v204 = bsl_w(v190, splat64(v203 as u64), splat64(v198 as u64));
							v207 = v204;
							break 'b23;
						} else {
							v207 = splat64(v198 as u64);
							break 'b23;
						}
					}
					v208 = and_r(v133, splat(268435455u32 as u32));
					v209 = v74.wrapping_add(8u64);
					v210 = (((v209 as u64)) as *const u32).read_unaligned();
					v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v210);
					v212 = v74.wrapping_add(12u64);
					v213 = (((v212 as u64)) as *const u32).read_unaligned();
					v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v213);
					v215 = (((v144 as u64)) as *const u32).read_unaligned();
					v216 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v215);
					v217 = (((v157 as u64)) as *const u32).read_unaligned();
					v218 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v217);
					v219 = i7a5b172ebfdc81d0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, splat64(v60 as u64), splat64(v121 as u64), splat64(v211 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), v156, splat64(v124 as u64), v88, v147, 3u32);
					v220 = (((v209 as u64)) as *const u32).read_unaligned();
					v221 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v220);
					v222 = (((v212 as u64)) as *const u32).read_unaligned();
					v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v222);
					v224 = (((v144 as u64)) as *const u32).read_unaligned();
					v225 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v224);
					v226 = (((v157 as u64)) as *const u32).read_unaligned();
					v227 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, v60, v226);
					v228 = i46866eddeeec4edb(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v152, splat64(v60 as u64), splat64(v121 as u64), splat64(v221 as u64), splat64(v223 as u64), splat64(v225 as u64), splat64(v227 as u64), v156, splat64(v124 as u64), v88, v147, 3u32, v207, v208);
					v229 = add_r(v208, v228);
					(v231, v232) = (v152, v229);
					'l24: loop {
						v233 = any(&v231);
						if v233 {
							v237 = clt_r(v232, add_r(v208, v219));
							v238 = and_r(v231, v237);
							v239 = any(&v238);
							if v239 {
								i1f0b86cc40d4eab9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v238, v207, v232);
								v243 = bic_r(v238, v151);
								v244 = any(&v243);
								if v244 {
									v248 = bsl_r(v243, add_r(v232, splat(1u32 as u32)), v232);
									(v231, v232) = (v243, v248);
									continue 'l24;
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
		} else {
			return ;
		}
	}
}

/// `wv_ours`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ba4235fdcf87c4a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b5: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = (((v13 as u64)) as *const u32).read_unaligned();
				v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a3), splat(0u32 as u32))));
				v35 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v25, v32), 1);
				v36 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v35, a4);
				v37 = (a5 == 6u32);
				if v37 {
					v47 = splat(if v37 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v43 = i40409016b43e81e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v36);
					v45 = bsl_r(v25, cne_r(v43, splat(a5 as u32)), splat(if v37 { u32::MAX } else { 0 }));
					v47 = v45;
					break 'b6;
				}
			}
			'b9: {
				v48 = v47;
				v49 = bic_r(v25, v48);
				v50 = any(&v49);
				if v50 {
					v52 = (((v13 as u64)) as *const u32).read_unaligned();
					v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a3), splat(0u32 as u32))));
					v59 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v49, v56), 1);
					v60 = i2517d294bafcf67e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v49, a0, a1, v59);
					v62 = bsl_r(v49, ceq_r(v60, R([vdupq_n_u32(0); 1])), v47);
					v65 = v62;
					break 'b9;
				} else {
					v65 = v47;
					break 'b9;
				}
			}
			v66 = v65;
			v67 = and_r(v25, v66);
			v68 = orr_r(v24, v67);
			v69 = bic_r(v25, v68);
			v70 = bsl_r(v69, v36, splat(4294967295u32 as u32));
			v40 = v70;
			break 'b5;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v40;
}

/// `ch_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4be9bf740062c178(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v28: u32;
	let mut v33: R<1>;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20, v21) = (v2, 0u32, v11, v6);
			'l3: loop {
				'b7: {
					v28 = (((base_on(&v18, (a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v19)))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v28 == 6u32)) {
						v38 = if any(&v18) { true } else { v20 };
						v39 = orr_r(v21, v18);
						(v42, v43) = (v39, v38);
						break 'b7;
					} else {
						(v42, v43) = (v21, v20);
						break 'b7;
					}
				}
				v44 = bic_r(v18, v42);
				v45 = any(&v44);
				if v45 {
					v48 = if any(&v44) { v19.wrapping_add(1u32) } else { v19 };
					if v45 {
						v51 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v48 < v51)) {
							(v18, v19, v20, v21) = (v44, v48, v43, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v42, v43);
							break 'b4;
						}
					} else {
						(v31, v32) = (v42, v43);
						break 'b4;
					}
				} else {
					(v31, v32) = (v42, v43);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v6, v11);
			break 'b4;
		}
	}
	v33 = bic_r(v2, v31);
	return (if any(&v33) { false } else { v32 });
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bfa6c82f6047862(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i7bc1d1e399ed33f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c32c05c609ba45e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v11 = (l64(a1)[first(&v1)] as u64);
	v13 = eq64(a1, splat64(v11 as u64));
	v14 = bic_r(v1, v13);
	v15 = any(&v14);
	if v15 {
		'b5: {
			v17 = lda_u32(a1, v1);
			v18 = add_r(splat(0u32 as u32), v17);
			{ let i = words1(v18); stj_u32(v1, splat(a2 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v23 = lda_u32(a1, v1);
			v25 = add_r(splat(64u32 as u32), mul_r(splat(3u32 as u32), v23));
			v28 = add64(splat64(a0 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v32 = cne_r(v30, splat(0u32 as u32));
			v33 = bic_r(v1, v32);
			v34 = any(&v33);
			if v34 {
				v41 = bsl_r(v33, splat(a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0) as u32), splat(a2 as u32));
				v44 = v41;
				break 'b5;
			} else {
				v44 = splat(a2 as u32);
				break 'b5;
			}
		}
		{ let i = words1(v25); stj_u32(v1, v44, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v46 = lda_u32(a1, v1);
		v49 = add_r(add_r(splat(64u32 as u32), mul_r(splat(3u32 as u32), v46)), splat(1u32 as u32));
		{ let i = words1(v49); stj_u32(v1, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v54 = lda_u32(a1, v1);
		v57 = add_r(add_r(splat(64u32 as u32), mul_r(splat(3u32 as u32), v54)), splat(2u32 as u32));
		{ let i = words1(v57); stj_u32(v1, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	} else {
		iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v11, a2);
		return ;
	}
}

/// `one_chunk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c72cdd3d56186bc(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

