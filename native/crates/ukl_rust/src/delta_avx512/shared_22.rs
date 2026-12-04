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
pub(super) unsafe fn i323ba5f719750bb5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v91 = (cx.fp as u64 + 60928);
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v26)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v26)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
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
					i2e6f59fb60e74fe9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, splat64(v88 as u64), splat64(v105 as u64));
					v156 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v135, 216);
					break 'b13;
				} else {
					i63b75410a61f6d71(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v88, v105);
					v160 = (cx.fp as u64 + 58880);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v160 as u64); 16], &v135, 216);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v135, 216);
			v165 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v88, v165);
			v167 = ic955a0334a7bbdb3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, splat64(v88 as u64), splat64(v105 as u64));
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
											v234 = i7db1a49186c12eb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v216, v166, v233);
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
										v284 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v265, v166, v282, v169, v283, v283);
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
											v340 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v334, v166, v338, v169, v339);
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
													v446 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v440, v166, v444, v169, v445);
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
																						v577 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v564, v166, v574, v169, v575, v576);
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
															v653 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v645, v88, v652, v601, 0u32);
															v654 = lo::<1, 2>(v653);
															v655 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
															v656 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v645, v88, v655, v601, 1u32);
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
															v683 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v678, v166, v681, v169, v682);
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
																												v906 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v893, v166, v903, v169, v904, v905);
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
												v999 = ib8cde21de794421c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v166, v998);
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

/// `phase_gone`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3240ab3ca1a0d5bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v15.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v19;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	v32 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), a3));
	v35 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v32), 1);
	v36 = fla(cx.fp as u64 + 9728, 24);
	v37 = mul_r(splat(4u32 as u32), v35);
	v38 = add_r(splat(v21 as u32), v37);
	v41 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v38), 1);
	v42 = fla(cx.fp as u64 + 10496, 24);
	ia9d9429c8a750a62(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, a1, v41);
	v44 = fla(cx.fp as u64 + 15360, 24);
	cpy(at((cx.fp as u64 + 10496), iota(0), 24), at((cx.fp as u64 + 15360), iota(0), 24), &v2, 24);
	cpy(at((cx.fp as u64 + 9728), iota(0), 24), at((cx.fp as u64 + 10496), iota(0), 24), &v2, 24);
	v47 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
	v48 = sub_r(a3, v47);
	v49 = fla(cx.fp as u64 + 9744, 24);
	v50 = ld_u32(((cx.fp as u64 + 9744)) as *const u8, iota(0), 24);
	v52 = cge_r(v48, v50);
	v53 = and_r(v2, v52);
	v54 = bic_r(v2, v53);
	v55 = any(&v54);
	if v55 {
		v57 = a2.wrapping_add(352u64);
		v58 = (((v57 as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v60 = fla(cx.fp as u64 + 9748, 24);
		v61 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
		v62 = add_r(v61, v48);
		v63 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
		v64 = i2d29599ac530e469(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v54, a0, a1, v63);
		v65 = v59.wrapping_add(40u32);
		v67 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v54, a2, v65, v62, 0u32, v64);
		v68 = (((v57 as u64)) as *const u64).read_unaligned();
		v69 = (v68 as u32);
		v70 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
		v71 = add_r(v70, v48);
		v72 = add_r(splat(v23 as u32), v37);
		v75 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v54, v72), 1);
		v76 = v69.wrapping_add(40u32);
		v78 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v54, a2, v76, v71, 1u32, cat_w(v75, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `po_key_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32457596f59b8ec2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v32: R<1>;
	let mut v38: bool;
	let mut v40: u32;
	v1 = k;
	v11 = (l64(a0)[first(&v1)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v1, v13);
	v15 = any(&v14);
	if v15 {
		v20 = 0u32;
		'l3: loop {
			v24 = add64(a0, cat_w(add_r(add_r(a1, splat(24u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u8(v24, v1, splat(((v20 as u8)) as u32));
			sta_u8(add64(a0, cat_w(add_r(add_r(a1, splat(88u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 1]))), v1, splat(0u8 as u32));
			v32 = add_r(a1, splat(152u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(v32, splat(4u32.wrapping_mul(v20) as u32)), R([vdupq_n_u32(0); 1]))), v1, splat(0u32 as u32));
			v38 = any(&v1);
			if v38 {
				v40 = v20.wrapping_add(1u32);
				if v38 {
					if ((v40 < 64u32)) {
						v20 = v40;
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
		ib9e25adeb2ae4e5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
		return ;
	}
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3278a9f978bfe62d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v213: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: u64;
	let mut v270: u64;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: u32;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v362: bool;
	let mut v381: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v370: R<1>;
	let mut v372: R<2>;
	let mut v377: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (l64(a3)[first(&v13)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v13, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 41984);
		{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v13, v73);
		v75 = bic_r(v13, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(16u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				v140 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
				v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v140);
				v143 = lda_u32(add64(v88, splat64(4u64 as u64)), v136);
				v144 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v143);
				v146 = lda_u32(add64(v144, splat64(320u64 as u64)), v136);
				v148 = lda_u32(add64(v141, splat64(496u64 as u64)), v136);
				v149 = add_r(splat(4u32 as u32), v148);
				v150 = lda_u32(v94, v136);
				(v153, v154, v155, v156, v157, v158, v159) = (v136, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v160 = any(&v153);
						if v160 {
							v167 = clt_r(v154, v146);
							v168 = and_r(v153, v167);
							v169 = any(&v168);
							if v169 {
								'b20: {
									v173 = lda_u32(add64(v144, splat64(324u64 as u64)), v168);
									v174 = bsl_r(v168, v173, v155);
									v179 = bsl_r(v168, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v174, v154), splat(3u32 as u32)))), v156);
									v182 = lda_u32(add64(v144, cat_w(v179, R([vdupq_n_u32(0); 1]))), v168);
									v185 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v186 = and_r(v168, v185);
									v187 = bic_r(v168, v186);
									v188 = bic_r(v187, v135);
									v189 = any(&v188);
									if v189 {
										v192 = (words1(v150)[first(&v188)] as u32);
										v193 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v188, v141, v144, v154, v192);
										v194 = v193;
										v195 = and_r(v188, v194);
										v196 = bic_r(v188, v194);
										v197 = and_r(v182, splat(268435455u32 as u32));
										v199 = bsl_r(v195, add_r(v157, v197), v157);
										v201 = bsl_r(v196, add_r(v158, v197), v158);
										v203 = bsl_r(v196, add_r(v159, splat(1u32 as u32)), v159);
										(v206, v207, v208) = (v199, v201, v203);
										break 'b20;
									} else {
										(v206, v207, v208) = (v157, v158, v159);
										break 'b20;
									}
								}
								v209 = bic_r(v168, v135);
								v210 = any(&v209);
								if v210 {
									v213 = bsl_r(v209, add_r(v154, splat(1u32 as u32)), v154);
									(v153, v154, v155, v156, v157, v158, v159) = (v209, v213, v174, v179, v206, v207, v208);
									continue 'l10;
								} else {
									(v162, v163, v164) = (v207, v206, v208);
									break 'b15;
								}
							} else {
								(v162, v163, v164) = (v158, v157, v159);
								break 'b15;
							}
						} else {
							(v162, v163, v164) = (v158, v157, v159);
							break 'b15;
						}
					}
					if v137 {
						'b25: {
							v217 = lda_u32(add64(v94, splat64(4u64 as u64)), v136);
							v219 = cne_r(v217, splat(0u32 as u32));
							v220 = bic_r(v136, v219);
							v221 = any(&v220);
							if v221 {
								v225 = lda_u32(add64(v88, splat64(16u64 as u64)), v220);
								v226 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v220, v65, v225);
								v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v220);
								v229 = bsl_r(v220, v228, splat(0u32 as u32));
								v232 = v229;
								break 'b25;
							} else {
								v232 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v233 = add64(v88, splat64(28u64 as u64));
						v234 = lda_u32(v233, v136);
						v235 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v234);
						v237 = lda_u32(add64(v235, splat64(320u64 as u64)), v136);
						v238 = mul_r(splat(4u32 as u32), v149);
						v242 = cat_w(add_r(splat(384u32 as u32), mul_r(v238, add_r(v232, v162))), R([vdupq_n_u32(0); 1]));
						v243 = (l64(v104)[first(&v136)] as u64);
						v244 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v243, 4u32, v242);
						v246 = ceq_r(v244, R([vdupq_n_u32(0); 1]));
						v247 = and_r(v136, v246);
						v248 = orr_r(v135, v247);
						v249 = bic_r(v136, v248);
						v250 = any(&v249);
						if v250 {
							v255 = cat_w(add_r(splat(384u32 as u32), mul_r(v238, add_r(v237, v163))), R([vdupq_n_u32(0); 1]));
							v256 = (l64(v104)[first(&v249)] as u64);
							v257 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v256, 7u32, v255);
							v259 = ceq_r(v257, R([vdupq_n_u32(0); 1]));
							v260 = and_r(v249, v259);
							v261 = orr_r(v248, v260);
							v262 = bic_r(v249, v261);
							v263 = any(&v262);
							if v263 {
								v267 = lda_u32(add64(v88, splat64(68u64 as u64)), v262);
								v268 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v267);
								v269 = (l64(v141)[first(&v262)] as u64);
								v270 = (l64(v144)[first(&v262)] as u64);
								v271 = (l64(v268)[first(&v262)] as u64);
								v272 = (words1(v146)[first(&v262)] as u32);
								v273 = (words1(v150)[first(&v262)] as u32);
								i7fbfc811e7c848d5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v269, v270, v271, v272, v273, 2u32);
								v276 = lda_u32(add64(v88, splat64(16u64 as u64)), v262);
								v277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v276);
								v278 = lda_u32(v233, v262);
								v279 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v278);
								v281 = lda_u32(add64(v88, splat64(24u64 as u64)), v262);
								v282 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v281);
								(v285, v286, v287, v288, v289, v290, v291, v292, v293, v294) = (v262, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v237, splat(v43 as u32), splat(v43 as u32), v232);
								'l30: loop {
									'b35: {
										v295 = any(&v285);
										if v295 {
											v301 = clt_r(v286, v146);
											v302 = and_r(v285, v301);
											v303 = any(&v302);
											if v303 {
												'b42: {
													v306 = add64(v144, splat64(324u64 as u64));
													v307 = lda_u32(v306, v302);
													v308 = bsl_r(v302, v307, v287);
													v313 = bsl_r(v302, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v308, v286), splat(3u32 as u32)))), v288);
													v316 = lda_u32(add64(v144, cat_w(v313, R([vdupq_n_u32(0); 1]))), v302);
													v319 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v316.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
													v320 = and_r(v302, v319);
													v321 = bic_r(v302, v320);
													v322 = bic_r(v321, v261);
													v323 = any(&v322);
													if v323 {
														'b43: {
															v326 = (words1(v150)[first(&v322)] as u32);
															v327 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v322, v141, v144, v286, v326);
															v328 = v327;
															v329 = and_r(v322, v328);
															v330 = bic_r(v322, v328);
															v331 = any(&v329);
															if v331 {
																v343 = lda_u32(v306, v329);
																v344 = bsl_r(v329, v343, v289);
																v349 = bsl_r(v329, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v344, v286), splat(3u32 as u32)))), v290);
																v351 = add64(v144, cat_w(v349, R([vdupq_n_u32(0); 1])));
																sta_u32(v351, v329, orr_r(splat(536870912u32 as u32), v291));
																v356 = bsl_r(v329, add_r(v291, and_r(v316, splat(268435455u32 as u32))), v291);
																(v359, v360, v361) = (v344, v349, v356);
																break 'b43;
															} else {
																(v359, v360, v361) = (v289, v290, v291);
																break 'b43;
															}
														}
														v362 = any(&v330);
														if v362 {
															v364 = lda_u32(v306, v330);
															v365 = bsl_r(v330, v364, v292);
															v370 = bsl_r(v330, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v365, v286), splat(3u32 as u32)))), v293);
															v372 = add64(v144, cat_w(v370, R([vdupq_n_u32(0); 1])));
															sta_u32(v372, v330, orr_r(splat(536870912u32 as u32), v294));
															v377 = bsl_r(v330, add_r(v294, and_r(v316, splat(268435455u32 as u32))), v294);
															(v334, v335, v336, v337, v338, v339) = (v359, v360, v361, v365, v370, v377);
															break 'b42;
														} else {
															(v334, v335, v336, v337, v338, v339) = (v359, v360, v361, v292, v293, v294);
															break 'b42;
														}
													} else {
														(v334, v335, v336, v337, v338, v339) = (v289, v290, v291, v292, v293, v294);
														break 'b42;
													}
												}
												v340 = bic_r(v302, v261);
												v341 = any(&v340);
												if v341 {
													v381 = bsl_r(v340, add_r(v286, splat(1u32 as u32)), v286);
													(v285, v286, v287, v288, v289, v290, v291, v292, v293, v294) = (v340, v381, v308, v313, v334, v335, v336, v337, v338, v339);
													continue 'l30;
												} else {
													(v297, v298) = (v339, v336);
													break 'b35;
												}
											} else {
												(v297, v298) = (v294, v291);
												break 'b35;
											}
										} else {
											(v297, v298) = (v294, v291);
											break 'b35;
										}
									}
									if v263 {
										sta_u32(add64(v277, splat64(320u64 as u64)), v262, v297);
										sta_u32(add64(v277, splat64(324u64 as u64)), v262, v149);
										sta_u32(add64(v279, splat64(320u64 as u64)), v262, v298);
										sta_u32(add64(v279, splat64(324u64 as u64)), v262, v149);
										v392 = add64(v282, splat64(336u64 as u64));
										v393 = cat_w(v164, R([vdupq_n_u32(0); 1]));
										v394 = lda_u64(v392, v262);
										sta_u64(v392, v262, add64(v394, v393));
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
	} else {
		i5bb0f9bc07158cc2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i329570641bd1cc36(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v51: i64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v183: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v185: R<1>;
	let mut v197: u32;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: bool;
	let mut v210: R<1>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v215: u32;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v259: u64;
	let mut v260: R<1>;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v266: u32;
	let mut v234: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v256: R<1>;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v308: R<2>;
	let mut v352: R<1>;
	let mut v353: u32;
	let mut v354: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v337: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v479: u32;
	let mut v481: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: u64;
	let mut v490: i64;
	let mut v492: R<1>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: u32;
	let mut v499: u32;
	let mut v500: u32;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v460: u32;
	let mut v435: R<2>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v444: R<2>;
	let mut v448: u32;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v451: u32;
	let mut v452: u32;
	let mut v455: u64;
	let mut v456: u32;
	let mut v458: u32;
	let mut v471: u32;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v51 = 0i64;
		v54 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v94 = (cx.fp as u64 + 216576);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v13, v11, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v13, v11, v97);
			v105 = v9.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v10.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v12.wrapping_add(v114);
			v116 = v13.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v41.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b26: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b26;
					} else {
						v159 = 0u32;
						break 'b26;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			v163 = (cx.fp as u64 + 29184);
			{ let f = [(v108 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v163 as u64) as *mut u8, 16); }
			v166 = (((v105.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v91, v166);
			v169 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v91, v169);
			v171 = (((v163 as u64)) as *const u64).read_unaligned();
			v172 = (v171 as u32);
			v173 = fla(cx.fp as u64 + 30208, 5200);
			v174 = idb481faaf5ca28c2(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, splat64(v91 as u64), v172, v173);
			v176 = (((v167.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v177 = (v176 as u32);
			(v179, v180, v181, v182) = (v7, v89, splat64(v51 as u64), splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v183 = any(&v179);
					if v183 {
						v192 = clt_r(v180, splat(v177 as u32));
						v193 = and_r(v179, v192);
						v194 = any(&v193);
						if v194 {
							v197 = (words1(v174)[first(&v193)] as u32);
							v199 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v180));
							v202 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v193, v199), 1);
							v203 = bsl_w(v193, v202, v181);
							v204 = ia1f02ba1fec13baa(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v193, v173, v197, v203, 0u64, splat(0u32 as u32), (0i64 as i32));
							v206 = bsl_r(v193, add_r(v182, v204), v182);
							if v194 {
								v210 = bsl_r(v193, add_r(v180, splat(v90 as u32)), v180);
								(v179, v180, v181, v182) = (v193, v210, v203, v206);
								continue 'l25;
							} else {
								v185 = v206;
								break 'b31;
							}
						} else {
							v185 = v182;
							break 'b31;
						}
					} else {
						v185 = v182;
						break 'b31;
					}
				}
				'b36: {
					v186 = and_r(v89, splat(15));
					v187 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
					v188 = v90.checked_div(16u32).unwrap_or(0);
					v189 = (v188 <= 1u32);
					if v189 {
						v213 = { let v = words1(v185); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v220 = v213;
						break 'b36;
					} else {
						'b41: {
							v215 = { let v = words1(v185); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v217 = ceq_r(v186, splat(0u32 as u32));
							v218 = any(&v217);
							if v218 {
								{ let i = words1(v187); stj_u32(v217, splat(v215 as u32), |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v229 = fla(cx.fp as u64 + 201728, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
						(v232, v233) = (v7, v186);
						'l43: loop {
							'b52: {
								v234 = any(&v232);
								if v234 {
									v241 = clt_r(v233, splat(v188 as u32));
									v242 = and_r(v232, v241);
									v243 = any(&v242);
									if v243 {
										v249 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v242, v233), 4);
										v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stj_u32(v242, add_r(v250, v249), |j| (((cx.fp as u64 + 201728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v243 {
											v256 = bsl_r(v242, add_r(v233, splat(16u32 as u32)), v233);
											(v232, v233) = (v242, v256);
											continue 'l43;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
							v236 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
							v237 = { let v = words1(v236); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v220 = v237;
							break 'b36;
						}
					}
				}
				'b42: {
					if v120 {
						v259 = v42.wrapping_add(0u64);
						v260 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v119, v170, v220);
						(((v259 as u64)) as *mut u32).write_unaligned((words1(v260)[last(&v119)] as u32));
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v266 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v266 == 4294967295u32)) {
					return;
				} else {
					if ((0u32 < v177)) {
						(v272, v273, v274, v275, v276, v277, v278, v279, v280) = (0u32, splat64(v51 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat64(v51 as u64), 0u32);
						'l53: loop {
							'b58: {
								v281 = add_r(splat(v272 as u32), v89);
								v283 = clt_r(v281, splat(v177 as u32));
								v284 = bic_r(v7, v283);
								v285 = any(&v283);
								if v285 {
									v289 = (words1(v174)[first(&v283)] as u32);
									v291 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v281));
									v294 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v283, v291), 1);
									v295 = bsl_w(v283, v294, v273);
									v296 = ia1f02ba1fec13baa(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v283, v173, v289, v295, 0u64, splat(0u32 as u32), (0i64 as i32));
									v297 = bsl_r(v283, v296, v274);
									(v300, v301) = (v297, v295);
									break 'b58;
								} else {
									(v300, v301) = (v274, v273);
									break 'b58;
								}
							}
							'b67: {
								v302 = bsl_r(v284, splat(0u32 as u32), v300);
								v303 = fla(cx.fp as u64 + 198656, 8);
								if v189 {
									v305 = fla(cx.fp as u64 + 201728, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
									(v310, v311, v312) = (v302, 1u32, v275);
									'l61: loop {
										v313 = { let v = words1(v310); let l = words1(splat(v311 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v314 = iota(cx.lid0 % 32);
										v316 = cge_r(v314, splat(v311 as u32));
										v317 = bic_r(v7, v316);
										v319 = bsl_r(v317, v310, bsl_r(v316, v313, v312));
										v321 = cge_r(v186, splat(v311 as u32));
										v323 = bsl_r(v321, add_r(v310, v319), v310);
										v324 = v311.wrapping_shl(1u32 as u32);
										if ((v324 < 16u32)) {
											(v310, v311, v312) = (v323, v324, v319);
											continue 'l61;
										} else {
											v328 = { let v = words1(v323); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v328; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
											v330 = fla(cx.fp as u64 + 201472, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v323, v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v333 = fla(cx.fp as u64 + 201476, 8);
											v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
											v335 = (((cx.fp as u64 + 201728).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v335 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v337 = fla(cx.fp as u64 + 202752, 8);
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v7, 8);
											(v340, v341, v342, v343) = (v319, v276, v277, v278);
											break 'b67;
										}
									}
								} else {
									v308 = fla(cx.fp as u64 + 201728, 4);
									(v352, v353, v354) = (v302, 1u32, v276);
									'l62: loop {
										v355 = { let v = words1(v352); let l = words1(splat(v353 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v356 = iota(cx.lid0 % 32);
										v358 = cge_r(v356, splat(v353 as u32));
										v359 = bic_r(v7, v358);
										v361 = bsl_r(v359, v352, bsl_r(v358, v355, v354));
										v363 = cge_r(v186, splat(v353 as u32));
										v365 = bsl_r(v363, add_r(v352, v361), v352);
										v366 = v353.wrapping_shl(1u32 as u32);
										if ((v366 < 16u32)) {
											(v352, v353, v354) = (v365, v366, v361);
											continue 'l62;
										} else {
											'b72: {
												{ let v: R<1> = v365; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
												v372 = ceq_r(v186, splat(15u32 as u32));
												v373 = any(&v372);
												if v373 {
													v377 = add64(splat64(v41 as u64), mul64(cat_w(v187, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
													{ let i = words1(v187); stj_u32(v372, v378, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b72;
												} else {
													break 'b72;
												}
											}
											'b86: {
												if ((v188 <= 16u32)) {
													v386 = clt_r(v186, splat(v188 as u32));
													v387 = bic_r(v7, v386);
													v391 = ld_u32(base_on(&v386, 0u64.wrapping_add((v41 as u64))), ix_on(v386, v186), 4);
													v393 = bsl_r(v387, splat(0u32 as u32), bsl_r(v386, v391, v277));
													(v403, v404, v405) = (v393, 1u32, v278);
													'l78: loop {
														v406 = { let v = words1(v403); let l = words1(splat(v404 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v408 = cge_r(v356, splat(v404 as u32));
														v409 = bic_r(v7, v408);
														v411 = bsl_r(v409, v403, bsl_r(v408, v406, v405));
														v413 = cge_r(v186, splat(v404 as u32));
														v415 = bsl_r(v413, add_r(v403, v411), v403);
														v416 = v404.wrapping_shl(1u32 as u32);
														if ((v416 < 16u32)) {
															(v403, v404, v405) = (v415, v416, v411);
															continue 'l78;
														} else {
															v420 = fla(cx.fp as u64 + 201472, 8);
															v421 = sub_r(v415, v393);
															v423 = { let v = words1(v421); let l = words1(and_r(v187, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v424 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v423, v424), v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v428 = fla(cx.fp as u64 + 201476, 8);
															v429 = { let v = words1(v415); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v429, |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v396, v397) = (v393, v411);
															break 'b86;
														}
													}
												} else {
													'b85: {
														if v120 {
															'b89: {
																if v120 {
																	if ((0u32 < v188)) {
																		(v451, v452) = (0u32, 0u32);
																		'l90: loop {
																			v455 = v41.wrapping_add((((v451 as u64)).wrapping_mul(4u64)));
																			v456 = (((v455 as u64)) as *const u32).read_unaligned();
																			(((v455 as u64)) as *mut u32).write_unaligned(v452);
																			v458 = v452.wrapping_add(v456);
																			if v120 {
																				v471 = v451.wrapping_add(1u32);
																				if v120 {
																					if ((v471 < v188)) {
																						(v451, v452) = (v471, v458);
																						continue 'l90;
																					} else {
																						v460 = v458;
																						break 'b89;
																					}
																				} else {
																					v460 = v458;
																					break 'b89;
																				}
																			} else {
																				v460 = v458;
																				break 'b89;
																			}
																		}
																	} else {
																		v460 = 0u32;
																		break 'b89;
																	}
																} else {
																	v460 = 0u32;
																	break 'b89;
																}
															}
															(((v41.wrapping_add((((v188 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v460);
															break 'b85;
														} else {
															break 'b85;
														}
													}
													v435 = fla(cx.fp as u64 + 201472, 8);
													v439 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v187, 4);
													v440 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v439, v440), v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v444 = fla(cx.fp as u64 + 201476, 8);
													v448 = (((v41.wrapping_add((((v188 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v448 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v396, v397) = (v277, v278);
													break 'b86;
												}
											}
											v399 = fla(cx.fp as u64 + 201472, 8);
											v400 = fla(cx.fp as u64 + 202752, 8);
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v7, 8);
											(v340, v341, v342, v343) = (v275, v361, v396, v397);
											break 'b67;
										}
									}
								}
							}
							'b73: {
								v344 = fla(cx.fp as u64 + 202752, 8);
								v345 = fla(cx.fp as u64 + 198912, 8);
								cpy(at((cx.fp as u64 + 198912), iota(0), 8), at((cx.fp as u64 + 202752), iota(0), 8), &v7, 8);
								cpy(at((cx.fp as u64 + 198656), iota(0), 8), at((cx.fp as u64 + 198912), iota(0), 8), &v7, 8);
								v349 = cne_r(v302, splat(0u32 as u32));
								v350 = any(&v349);
								if v350 {
									v479 = (words1(v174)[first(&v349)] as u32);
									v481 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v281));
									v484 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v349, v481), 1);
									v485 = bsl_w(v349, v484, v279);
									v486 = v266.wrapping_add(v280);
									v487 = ld_u32(((cx.fp as u64 + 198656)) as *const u8, iota(0), 8);
									v488 = add_r(splat(v486 as u32), v487);
									v489 = (cx.fp as u64 + 29192);
									v490 = (((v489 as u64)) as *const i64).read_unaligned();
									v492 = ia1f02ba1fec13baa(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v349, v173, v479, v485, v170, v488, ((v490 as i32)));
									v495 = v485;
									break 'b73;
								} else {
									v495 = v279;
									break 'b73;
								}
							}
							v496 = fla(cx.fp as u64 + 198660, 8);
							v497 = ld_u32(((cx.fp as u64 + 198660)) as *const u8, iota(0), 8);
							v498 = (((cx.fp as u64 + 198660).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
							v499 = v280.wrapping_add(v498);
							v500 = v272.wrapping_add(v90);
							if ((v500 < v177)) {
								(v272, v273, v274, v275, v276, v277, v278, v279, v280) = (v500, v301, v302, v340, v341, v342, v343, v495, v499);
								continue 'l53;
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

