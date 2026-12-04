//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i221413b0bafbe94e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v26: R<2>;
	let mut v56: u32;
	let mut v58: R<2>;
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
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v144: R<2>;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v156: R<4>;
	let mut v160: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v248: bool;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v233: u32;
	let mut v234: bool;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v221: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v309: bool;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: u32;
	let mut v283: u32;
	let mut v284: bool;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v366: bool;
	let mut v294: R<2>;
	let mut v338: u32;
	let mut v339: u32;
	let mut v340: bool;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v409: bool;
	let mut v303: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v387: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v361: R<2>;
	let mut v397: R<2>;
	let mut v444: u32;
	let mut v445: u32;
	let mut v446: bool;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v468: bool;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v615: bool;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v589: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v650: R<2>;
	let mut v651: R<4>;
	let mut v652: R<2>;
	let mut v653: R<4>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<4>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v997: u64;
	let mut v998: u32;
	let mut v999: u32;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v681: u32;
	let mut v682: u32;
	let mut v683: bool;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v1038: u64;
	let mut v1040: u32;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: bool;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v568: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v709: bool;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v1048: u64;
	let mut v574: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v577: bool;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v585: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: bool;
	let mut v994: R<2>;
	let mut v582: R<2>;
	let mut v717: R<2>;
	let mut v719: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v757: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v767: R<2>;
	let mut v769: R<4>;
	let mut v770: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v786: bool;
	let mut v780: R<2>;
	let mut v781: bool;
	let mut v814: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v788: R<2>;
	let mut v990: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v827: R<2>;
	let mut v830: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v789: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v802: R<4>;
	let mut v803: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v841: R<2>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v869: R<2>;
	let mut v871: R<2>;
	let mut v877: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v878: bool;
	let mut v954: bool;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v956: R<2>;
	let mut v886: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: bool;
	let mut v897: R<2>;
	let mut v964: R<2>;
	let mut v967: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: bool;
	let mut v903: u32;
	let mut v904: u32;
	let mut v905: u32;
	let mut v906: bool;
	let mut v907: R<2>;
	let mut v910: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: bool;
	let mut v978: R<2>;
	let mut v981: R<2>;
	let mut v983: R<4>;
	let mut v984: R<2>;
	let mut v911: R<2>;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v931: R<2>;
	let mut v933: R<2>;
	let mut v939: R<2>;
	let mut v940: bool;
	let mut v943: R<2>;
	let mut v945: R<2>;
	v26 = k;
	v56 = 0u32;
	v58 = R([vdupq_n_u32(0); 2]);
	v69 = false;
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (cx.fp as u64 + 7936);
	v89 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v91 = (cx.fp as u64 + 60928);
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, v94);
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
					icc1c96fb7c114f1a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, splat64(v88 as u64), splat64(v105 as u64));
					v156 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v135, 216);
					break 'b13;
				} else {
					i74f2f68da8a17572(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v88, v105);
					v160 = (cx.fp as u64 + 58880);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v160 as u64); 8], &v135, 216);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v135, 216);
			v165 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v88, v165);
			v167 = i20cba64ea634c54d(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, splat64(v88 as u64), splat64(v105 as u64));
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
											v233 = (words2(v209)[first(&v216)] as u32);
											v234 = i3ede2ae22d452afb(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v216, v166, v233);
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
							v223 = add64(splat64(v166 as u64), cat_w(v221, R([vdupq_n_u32(0); 2])));
							v224 = v220;
							v225 = and_r(v180, v224);
							v226 = bic_r(v180, v224);
							v228 = bsl_r(v226, splat(0u32 as u32), bsl_r(v225, splat(1u32 as u32), v175));
							{ let i = words2(v221); stj_u32(v180, v228, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									v260 = add64(splat64(v166 as u64), cat_w(v258, R([vdupq_n_u32(0); 2])));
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
										v282 = (words2(v167)[first(&v265)] as u32);
										v283 = (words2(v281)[first(&v265)] as u32);
										v284 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v265, v166, v282, v169, v283, v283);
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
										{ let i = words2(v258); stj_u32(v291, orr_r(v294, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v338 = (words2(v167)[first(&v334)] as u32);
											v339 = (words2(v307)[first(&v334)] as u32);
											v340 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v334, v166, v338, v169, v339);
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
											v351 = add64(splat64(v166 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
											v352 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v346, v349), 1);
											{ let i = words2(v349); stj_u32(v346, orr_r(v352, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												{ let i = words2(v387); stj_u32(v383, splat(9u32 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v444 = (words2(v167)[first(&v440)] as u32);
													v445 = (words2(v401)[first(&v440)] as u32);
													v446 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v440, v166, v444, v169, v445);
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
																						v574 = (words2(v167)[first(&v564)] as u32);
																						v575 = (words2(v557)[first(&v564)] as u32);
																						v576 = (words2(v561)[first(&v564)] as u32);
																						v577 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v564, v166, v574, v169, v575, v576);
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
															v653 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v645, v88, v652, v601, 0u32);
															v654 = lo::<2, 4>(v653);
															v655 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
															v656 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v645, v88, v655, v601, 1u32);
															v657 = lo::<2, 4>(v656);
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
															v681 = (words2(v167)[first(&v678)] as u32);
															v682 = (words2(v601)[first(&v678)] as u32);
															v683 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v678, v166, v681, v169, v682);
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
																				v769 = add64(splat64(v166 as u64), cat_w(v767, R([vdupq_n_u32(0); 2])));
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
																						{ let i = words2(v789); stj_u32(v764, v788, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v793 = ceq_r(v788, splat(4294967295u32 as u32));
																						v794 = ceq_r(v753, splat(0u32 as u32));
																						v796 = and_r(v793, v794);
																						v797 = and_r(v764, v796);
																						v799 = bsl_r(v797, add_r(v702, splat(1u32 as u32)), v702);
																						v800 = add_r(v722, splat(28u32 as u32));
																						v802 = add64(splat64(v166 as u64), cat_w(v800, R([vdupq_n_u32(0); 2])));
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
																							{ let i = words2(v847); stj_u32(v810, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									{ let i = words2(v871); stj_u32(v858, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												v903 = (words2(v167)[first(&v893)] as u32);
																												v904 = (words2(v889)[first(&v893)] as u32);
																												v905 = (words2(v890)[first(&v893)] as u32);
																												v906 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v893, v166, v903, v169, v904, v905);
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
																										{ let i = words2(v916); stj_u32(v899, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																											{ let i = words2(v933); stj_u32(v925, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																										{ let i = words2(v945); stj_u32(v926, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																							v983 = add64(splat64(v166 as u64), cat_w(v981, R([vdupq_n_u32(0); 2])));
																							v984 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v764, v981), 1);
																							{ let i = words2(v981); stj_u32(v764, orr_r(v984, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												v998 = (words2(v167)[first(&v135)] as u32);
												v999 = ib171b242c20e8e4a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v135, v166, v998);
												(((v997 as u64)) as *mut u32).write_unaligned(v999);
												(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v617)[last(&v135)] as u32));
												(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v618)[last(&v135)] as u32));
												(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v411)[last(&v135)] as u32));
												(((v170 as u64)) as *mut u32).write_unaligned(v171);
												(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v412)[last(&v135)] as u32));
												(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v593)[last(&v135)] as u32));
												(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v413)[last(&v135)] as u32));
												(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v595)[last(&v135)] as u32));
												(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v135)] as u32));
												(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v597)[last(&v135)] as u32));
												(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v619)[last(&v135)] as u32));
												(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v414)[last(&v135)] as u32));
												v1025 = cne_r(v620, splat(0u32 as u32));
												v1026 = and_r(v135, v1025);
												v1027 = any(&v1026);
												if v1027 {
													(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v620)[last(&v1026)] as u32));
													(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v621)[last(&v1026)] as i32));
													(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v622)[last(&v1026)] as u32));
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
												(((v1048 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v620))[last(&v1045)] as u32));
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

/// `clif_f16_parent`, called.
pub(super) unsafe fn i2242eaac34173ab7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v34: R<2>;
	'b4: {
		v3 = k;
		v8 = (l64(a0)[first(&v3)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = (l64(a1)[first(&v3)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v3)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i44aa9fca68e7f38a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
			(v30, v31) = (v3, v24);
			'l3: loop {
				'b9: {
					v32 = any(&v30);
					if v32 {
						v39 = ne64(and_r(v31, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v40 = and_r(v30, v39);
						v41 = any(&v40);
						if v41 {
							v45 = i44aa9fca68e7f38a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v40, a0, a1, a2, (lo::<2, 4>(v31)));
							v46 = bsl_w(v40, v45, v31);
							(v30, v31) = (v40, v46);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = lo::<2, 4>(v31);
				v28 = v34;
				break 'b4;
			}
		} else {
			v26 = i62f39eadaca80d8d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, v12, v17, a3);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `k0_pass_scan_items`'s chunk of every lane.
pub(super) unsafe fn i2255ae02e4cadeb9(cx: Cx) {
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
	ia0b4abaebc36db5d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_val`, called.
pub(super) unsafe fn i2259af933dade623(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v4: i64;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	'b5: {
		v0 = k;
		v4 = 0i64;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i0567b101fde3b9c6(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
				v20 = lda_u32(a1, v0);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v0, v22);
				v24 = bic_r(v0, v22);
				v25 = any(&v23);
				if v25 {
					v31 = add64(a1, splat64(8u64 as u64));
					v32 = lda_u32(v31, v23);
					v33 = lda_u32(v31, v23);
					v35 = i6719efd8cd3a9613(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, a0, a1, a2, cge_r(v33, splat(3u32 as u32)));
					v36 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, v32, v19, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v4 as u64);
					break 'b6;
				}
			}
			v40 = bsl_w(v24, v19, v39);
			v29 = v40;
			break 'b5;
		} else {
			v27 = iadb6b3ae2a9b5981(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `clif_f16_first_child`, called.
pub(super) unsafe fn i22a1031f15d7a460(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ibe19bb5475e2e981(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = iee5cbac98c578766(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `consolidate_encplan_items_inner`, called.
pub(super) unsafe fn i22c72ebf8436991a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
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
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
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
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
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
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i8d39285f987ce7d0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2822b0e7d63e4ebc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe fn i22ef49ac0b1442ce(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v68: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v102: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v121: R<2>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i0b12af8cc09235ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<2, 4>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = id7c7493e0227625b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v121 = bsl_r(v116, add_r(v98, splat(1u32 as u32)), v98);
									(v97, v98, v99) = (v116, v121, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<2, 4>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `anti_rows_clear_items_inner`, called.
pub(super) unsafe fn i22fa1052e0f97596(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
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
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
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
								v150 = i2497cebae41db9e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, splat(v150 as u32), v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `unheld_one`, called.
pub(super) unsafe fn i23341b9f623b560b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v19: i32;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v111: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v118: R<4>;
	let mut v119: i32;
	let mut v108: R<4>;
	let mut v128: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i32;
		v21 = i56c6c5838fdb2dd0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v23 = ceq_r(v21, R([vdupq_n_u32(0); 2]));
		v24 = and_r(v4, v23);
		v25 = bic_r(v4, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v25, a0, a1, a2, a5);
				v30 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v32 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v30 < v32)) {
					(v40, v41, v42, v43, v44, v45, v46) = (v25, splat(0u32 as u32), splat(v30 as u32), splat(v19 as u32), splat(0u32 as u32), v24, v13);
					break 'b6;
				} else {
					(v40, v41, v42, v43, v44, v45, v46) = (v25, splat(0u32 as u32), splat(v32 as u32), splat(v19 as u32), splat(0u32 as u32), v24, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v47 = any(&v40);
					if v47 {
						v53 = clt_r(v41, v42);
						v54 = and_r(v40, v53);
						v55 = any(&v54);
						if v55 {
							'b16: {
								v59 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
								v60 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v54, splat64(a3 as u64), v59, splat(0u32 as u32));
								v62 = eq64(v60, v28);
								v63 = and_r(v54, v62);
								v64 = any(&v63);
								if v64 {
									v68 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v59);
									v74 = ld_u32((0u64.wrapping_add((v68 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v63, v69), 1);
									v75 = bsl_r(v63, v74, v43);
									v77 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v75.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v78 = and_r(v63, v77);
									v79 = bsl_r(v78, splat(0u32 as u32), v44);
									v80 = orr_r(v45, v78);
									v81 = bic_r(v63, v46);
									v82 = bic_r(v81, v80);
									v83 = orr_r(v46, v82);
									(v86, v87, v88, v89) = (v83, v80, v75, v79);
									break 'b16;
								} else {
									(v86, v87, v88, v89) = (v46, v45, v43, v44);
									break 'b16;
								}
							}
							v90 = bic_r(v54, v86);
							v91 = bic_r(v90, v87);
							v93 = lt64s(v60, v28);
							v94 = and_r(v91, v93);
							v95 = bic_r(v91, v93);
							v97 = bsl_r(v94, add_r(v59, splat(1u32 as u32)), v41);
							v98 = bsl_r(v95, v59, v42);
							(v40, v41, v42, v43, v44, v45, v46) = (v91, v97, v98, v88, v89, v87, v86);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v49 = bic_r(v25, v45);
				v50 = any(&v49);
				if v50 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v50 {
									if ((0u32 < a4)) {
										v107 = 0u32;
										'l25: loop {
											v108 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v49, a0, a1, a2, v107);
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v49, splat64(a6 as u64), a7, splat(v107 as u32), v108);
											if v50 {
												v128 = v107.wrapping_add(1u32);
												if v50 {
													if ((v128 < a4)) {
														v107 = v128;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v111 = ((-1i64 as i32) as u32);
							v113 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v114 = mul_r(splat(4u32 as u32), a7);
							v118 = add64(splat64(a6 as u64), add64(splat64(v113 as u64), cat_w(v114, R([vdupq_n_u32(0); 2]))));
							v119 = (v111 as i32);
							{ let i = words2(v114); stj_u32(v49, splat(v119 as u32), |j| ((0u64.wrapping_add((v113 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i81f6666f1501834d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v49, a6, a7, v119);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v105 = bsl_r(v49, splat(1u32 as u32), v44);
					v36 = v105;
					break 'b5;
				} else {
					v36 = v44;
					break 'b5;
				}
			}
		} else {
			v36 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `cache_open_open`'s chunk of every lane.
pub(super) unsafe fn i23524c09445927c5(cx: Cx) {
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
	i1ddb6a8014800974(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xvalue`, called.
pub(super) unsafe fn i235c77426b0d50bc(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v21: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v21 = 0i64;
		v24 = (l64(a0)[first(&v1)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = and_r(a1, splat(255u32 as u32));
				v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v33 = add64(a0, splat64(176u64 as u64));
				v34 = lda_u64(v33, v1);
				v35 = add64(a0, splat64(192u64 as u64));
				v36 = lda_u64(v35, v1);
				v37 = lda_u64(v35, v1);
				v38 = add64(a0, splat64(200u64 as u64));
				v39 = lda_u32(v38, v1);
				v41 = lda_u32(add64(v37, splat64(324u64 as u64)), v1);
				v48 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, v39), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v49 = idcc70a38816b095e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v34, v48, v30);
				v50 = add64(a0, splat64(184u64 as u64));
				v51 = lda_u64(v50, v1);
				v52 = lda_u64(v33, v1);
				v56 = lda_u32(add64(v52, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
				v57 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v51, v56);
				v58 = lda_u64(v33, v1);
				v60 = cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v62 = lda_u32(add64(v58, v60), v1);
				v66 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v1, v66);
				v68 = bic_r(v1, v66);
				v69 = any(&v67);
				if v69 {
					v75 = lda_u64(v50, v67);
					v77 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v67, v75, add64(a0, splat64(208u64 as u64)), v57);
					v80 = v77;
					break 'b6;
				} else {
					v80 = splat(v6 as u32);
					break 'b6;
				}
			}
			'b9: {
				v81 = bsl_r(v68, splat(4294967295u32 as u32), v80);
				v83 = cne_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v1, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = fla(cx.fp as u64 + 17920, 48);
					cpy(at((cx.fp as u64 + 17920), iota(0), 48), l64(v87), &v84, 48);
					v90 = ld_u64(((cx.fp as u64 + 17920)) as *const u8, iota(0), 48);
					v91 = fla(cx.fp as u64 + 17944, 48);
					v92 = ld_u32(((cx.fp as u64 + 17944)) as *const u8, iota(0), 48);
					v97 = lda_u32(add64(v90, mul64(cat_w(add_r(v92, v81), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
					v98 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v84, a0, v97);
					v99 = lda_u64(v35, v84);
					v100 = lda_u64(v35, v84);
					v101 = lda_u32(v38, v84);
					v102 = add_r(splat(4u32 as u32), v30);
					v104 = lda_u32(add64(v100, splat64(324u64 as u64)), v84);
					v111 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, v101), v102))), R([vdupq_n_u32(0); 2]))), v84);
					v112 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v84, v98, v111, v32);
					(v115, v116) = (v84, v112);
					break 'b9;
				} else {
					(v115, v116) = (v4, splat64(v21 as u64));
					break 'b9;
				}
			}
			v117 = bic_r(v1, v115);
			v118 = any(&v117);
			if v118 {
				'b14: {
					v120 = lda_u64(v35, v117);
					v121 = lda_u64(v35, v117);
					v122 = lda_u32(v38, v117);
					v124 = lda_u32(add64(v121, splat64(324u64 as u64)), v117);
					v131 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v117);
					v132 = v131;
					v133 = lda_u64(v33, v117);
					v135 = lda_u32(add64(v133, v60), v117);
					v138 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v139 = v138;
					v140 = and_r(v117, v139);
					v141 = any(&v140);
					if v141 {
						v144 = lda_u64(v33, v140);
						v146 = lda_u32(add64(v144, v60), v140);
						v150 = bsl_r(v140, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v138);
						v153 = v150;
						break 'b14;
					} else {
						v153 = v138;
						break 'b14;
					}
				}
				'b17: {
					v154 = v153;
					v155 = and_r(v117, v154);
					v157 = bsl_r(v155, sub_r(R([vdupq_n_u32(0); 2]), v132), v132);
					v158 = lda_u64(v35, v117);
					v159 = lda_u64(v35, v117);
					v160 = lda_u32(v38, v117);
					v161 = add_r(splat(4u32 as u32), v30);
					v163 = lda_u32(add64(v159, splat64(324u64 as u64)), v117);
					v170 = lda_u32(add64(v158, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v163, v160), v161))), R([vdupq_n_u32(0); 2]))), v117);
					v171 = lda_u64(v50, v117);
					v172 = add64(a0, splat64(208u64 as u64));
					v173 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v117, v171, v172, v57);
					v175 = cne_r(and_r(v170, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v175, cne_r(v173, splat(4294967295u32 as u32)));
					v179 = and_r(v117, v178);
					v180 = any(&v179);
					if v180 {
						v182 = i6eb1a00775c1b1a0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v179, a0, v172, v173, v170, v32);
						v183 = bsl_w(v179, v182, v116);
						v184 = orr_r(v115, v179);
						(v187, v188) = (v184, v183);
						break 'b17;
					} else {
						(v187, v188) = (v115, v116);
						break 'b17;
					}
				}
				v189 = bic_r(v117, v187);
				v190 = any(&v189);
				if v190 {
					v192 = lda_u64(v33, v189);
					v194 = lda_u32(add64(v192, v60), v189);
					v197 = ie953ac538a852a99(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v189, a0, v57, and_r(R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v157);
					v198 = lda_u64(v50, v189);
					v199 = id4c26f86e95fced7(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v189, a0, v198, v57, v197, v170, v32);
					v200 = bsl_w(v189, v199, v188);
					v73 = v200;
					break 'b5;
				} else {
					v73 = v188;
					break 'b5;
				}
			} else {
				v73 = v116;
				break 'b5;
			}
		} else {
			v71 = i891f14eefd8cbf5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `text_same`, called.
pub(super) unsafe fn i23691a8d076db70d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v48: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla(cx.fp as u64 + 1536, 40);
			v22 = fla(cx.fp as u64 + 8448, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a0), &v1, 24);
			v24 = fla(cx.fp as u64 + 8472, 40);
			v26 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			{ let i = words2(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v28 = fla(cx.fp as u64 + 8476, 40);
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v30 = fla(cx.fp as u64 + 8480, 40);
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v32 = fla(cx.fp as u64 + 8484, 40);
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v34 = fla(cx.fp as u64 + 9728, 40);
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v36 = fla(cx.fp as u64 + 2816, 40);
			cpy(at((cx.fp as u64 + 2816), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 1536), iota(0), 40), at((cx.fp as u64 + 2816), iota(0), 40), &v1, 40);
			v39 = fla(cx.fp as u64 + 4096, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a1), &v1, 24);
			v42 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
			{ let i = words2(iota(0)); stj_u32(v1, v42, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v48 = fla(cx.fp as u64 + 5376, 40);
			cpy(at((cx.fp as u64 + 5376), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 4096), iota(0), 40), at((cx.fp as u64 + 5376), iota(0), 40), &v1, 40);
			(v56, v57, v58) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				v59 = i9b6fde6d183dd00c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v21);
				v60 = i9b6fde6d183dd00c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v39);
				v62 = cne_r(v59, v60);
				v63 = and_r(v56, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v57);
				v65 = orr_r(v58, v63);
				v66 = bic_r(v56, v65);
				v68 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v59.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v69 = and_r(v66, v68);
				v71 = bsl_r(v69, ceq_r(v59, splat((-1i64 as i32) as u32)), v64);
				v72 = orr_r(v65, v69);
				v73 = bic_r(v56, v72);
				v74 = any(&v73);
				if v74 {
					(v56, v57, v58) = (v73, v71, v72);
					continue 'l3;
				} else {
					v54 = v71;
					break 'b4;
				}
			}
		} else {
			v52 = ib8a44125149fc114(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14);
			v54 = v52;
			break 'b4;
		}
	}
	return v54;
}

