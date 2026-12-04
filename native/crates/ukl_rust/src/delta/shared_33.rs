//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i4af31f228a714341(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v71: bool;
	let mut v88: u64;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v123: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v178: R<4>;
	let mut v182: u64;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v275: bool;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: bool;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v284: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v338: bool;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v298: R<2>;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v312: u32;
	let mut v313: bool;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v397: bool;
	let mut v323: R<2>;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: u32;
	let mut v370: u32;
	let mut v371: bool;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v406: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v440: bool;
	let mut v332: R<2>;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v392: R<2>;
	let mut v428: R<2>;
	let mut v475: u64;
	let mut v476: u32;
	let mut v477: u32;
	let mut v478: u32;
	let mut v479: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v501: bool;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v651: bool;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v624: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v514: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v668: R<2>;
	let mut v671: R<2>;
	let mut v675: R<2>;
	let mut v679: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v687: R<2>;
	let mut v688: R<4>;
	let mut v689: R<2>;
	let mut v690: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<4>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: bool;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v722: bool;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v1125: R<4>;
	let mut v1127: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: bool;
	let mut v590: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v601: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v750: bool;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v1135: R<4>;
	let mut v607: u64;
	let mut v608: u32;
	let mut v609: u32;
	let mut v610: u32;
	let mut v611: u32;
	let mut v612: bool;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v620: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v1083: R<2>;
	let mut v617: R<2>;
	let mut v758: R<2>;
	let mut v763: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v772: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v787: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v798: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v810: R<4>;
	let mut v811: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v828: bool;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v830: R<2>;
	let mut v1079: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v844: R<4>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v883: R<2>;
	let mut v887: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v919: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v920: bool;
	let mut v999: bool;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: bool;
	let mut v939: R<2>;
	let mut v1012: R<2>;
	let mut v1016: R<2>;
	let mut v1020: R<2>;
	let mut v1024: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1031: R<2>;
	let mut v1034: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v945: u64;
	let mut v946: u32;
	let mut v947: u32;
	let mut v948: u32;
	let mut v949: u32;
	let mut v950: bool;
	let mut v951: R<2>;
	let mut v954: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: bool;
	let mut v1043: R<2>;
	let mut v1044: u64;
	let mut v1045: u32;
	let mut v1046: u32;
	let mut v1047: u32;
	let mut v1048: u32;
	let mut v1049: bool;
	let mut v1050: R<2>;
	let mut v1053: R<2>;
	let mut v1072: R<4>;
	let mut v1073: R<2>;
	let mut v955: R<2>;
	let mut v958: R<2>;
	let mut v966: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1057: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: bool;
	let mut v967: bool;
	let mut v1067: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: bool;
	let mut v975: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v987: R<2>;
	v28 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v59 = 0u32;
	v71 = false;
	v88 = (l64(a3)[first(&v28)] as u64);
	v90 = eq64(a3, splat64(v88 as u64));
	v91 = bic_r(v28, v90);
	v92 = any(&v91);
	if v92 {
		v94 = (cx.fp as u64 + 7936);
		v95 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v97 = (cx.fp as u64 + 62464);
		{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
		{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
		v100 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
		v102 = ceq_r(v100, splat(4294967295u32 as u32));
		v103 = and_r(v28, v102);
		v104 = bic_r(v28, v103);
		v105 = any(&v104);
		if v105 {
			'b7: {
				v109 = (words2(v100)[first(&v104)] as u32);
				v110 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v104, a5, a3, v109);
				v112 = lda_u32(add64(a3, splat64(12u64 as u64)), v104);
				v117 = bsl_w(v104, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v100, v112), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v119 = lda_u32(add64(a3, splat64(16u64 as u64)), v104);
				v123 = bsl_w(v104, add64(splat64(a2 as u64), cat_w(mul_r(v100, v119), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v129 = mul64(cat_w(mul_r(v100, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v131 = bsl_w(v104, add64(splat64(a4 as u64), v129), splat64(a4 as u64));
				v133 = bsl_w(v104, add64(splat64(a5 as u64), v129), splat64(a5 as u64));
				v136 = add_r(mul_r(sub_r(splat(a27 as u32), v110), splat(8u32 as u32)), a28);
				v137 = lda_u32(a3, v104);
				v142 = lda_u32(add64(v131, mul64(cat_w(add_r(splat(0u32 as u32), v137), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v104);
				v143 = cge_r(v136, v142);
				v144 = v143;
				v145 = bic_r(v104, v144);
				v146 = any(&v145);
				if v146 {
					v150 = lda_u32(add64(v133, splat64(360u64 as u64)), v145);
					v151 = cne_r(v150, splat(0u32 as u32));
					v152 = v151;
					v153 = bic_r(v145, v152);
					v155 = lda_u32(add64(v133, splat64(364u64 as u64)), v153);
					v158 = bsl_r(v145, orr_r(v151, cne_r(v155, splat(0u32 as u32))), v143);
					v161 = v158;
					break 'b7;
				} else {
					v161 = v143;
					break 'b7;
				}
			}
			v162 = v161;
			v163 = and_r(v104, v162);
			v164 = orr_r(v103, v163);
			v165 = bic_r(v104, v164);
			v166 = any(&v165);
			if v166 {
				'b12: {
					v168 = fla(cx.fp as u64 + 19968, 208);
					v169 = fla(cx.fp as u64 + 26624, 208);
					v170 = (l64(v123)[first(&v165)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v165, v172);
					v174 = any(&v173);
					if v174 {
						i143301b178990149(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, splat64(v94 as u64), v123);
						v178 = fla(cx.fp as u64 + 59904, 208);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v165, 208);
						break 'b12;
					} else {
						ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, v94, v170);
						v182 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v182 as u64); 8], &v165, 208);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v165, 208);
				v187 = lda_u32(add64(v117, splat64(40u64 as u64)), v165);
				v188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, v94, v187);
				v189 = ie3a1eb750193272e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, splat64(v94 as u64), v123);
				v191 = lda_u32(add64(v188, splat64(484u64 as u64)), v165);
				v193 = lda_u32(add64(v188, splat64(480u64 as u64)), v165);
				v195 = lda_u32(add64(v188, splat64(488u64 as u64)), v165);
				v196 = add64(v188, splat64(504u64 as u64));
				v197 = lda_u32(v196, v165);
				(v199, v200, v201) = (v165, splat(0u32 as u32), splat(v59 as u32));
				'l13: loop {
					'b18: {
						v202 = any(&v199);
						if v202 {
							v205 = clt_r(v200, v189);
							v206 = and_r(v199, v205);
							v207 = any(&v206);
							if v207 {
								'b25: {
									v211 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v200));
									v214 = lda_u32(add64(v188, cat_w(v211, R([vdupq_n_u32(0); 2]))), v206);
									v218 = lda_u32(add64(v188, cat_w(add_r(v211, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
									v222 = lda_u32(add64(v188, cat_w(add_r(v211, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
									v223 = ceq_r(v222, splat(0u32 as u32));
									v226 = and_r(v223, cgt_r(v218, splat(0u32 as u32)));
									v227 = and_r(v206, v226);
									v228 = any(&v227);
									if v228 {
										'b29: {
											v235 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v214)), R([vdupq_n_u32(0); 2]))), v227);
											v239 = lda_u32(add64(v188, cat_w(add_r(v235, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v227);
											v240 = cne_r(v239, splat(0u32 as u32));
											v241 = v240;
											v242 = and_r(v227, v241);
											v243 = any(&v242);
											if v243 {
												v259 = (l64(v188)[first(&v242)] as u64);
												v260 = (words2(v235)[first(&v242)] as u32);
												v261 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v242, v259, v260);
												v262 = bsl_r(v242, splat(if v261 { u32::MAX } else { 0 }), v240);
												v265 = v262;
												break 'b29;
											} else {
												v265 = v240;
												break 'b29;
											}
										}
										v266 = bsl_r(v227, v265, splat(if false { u32::MAX } else { 0 }));
										v246 = v266;
										break 'b25;
									} else {
										v246 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v249 = add64(v188, cat_w(add_r(v211, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v250 = v246;
								v251 = and_r(v206, v250);
								v252 = bic_r(v206, v250);
								v254 = bsl_r(v252, splat(0u32 as u32), bsl_r(v251, splat(1u32 as u32), v201));
								sta_u32(v249, v206, v254);
								v256 = bic_r(v206, v164);
								v257 = any(&v256);
								if v257 {
									v269 = bsl_r(v256, add_r(v200, splat(1u32 as u32)), v200);
									(v199, v200, v201) = (v256, v269, v254);
									continue 'l13;
								} else {
									(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
									break 'b18;
								}
							} else {
								(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
								break 'b18;
							}
						} else {
							(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v275 = any(&v272);
							if v275 {
								v278 = clt_r(v273, v189);
								v279 = and_r(v272, v278);
								v280 = any(&v279);
								if v280 {
									'b36: {
										v284 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v273));
										v287 = add64(v188, cat_w(add_r(v284, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
										v288 = lda_u32(v287, v279);
										v290 = cne_r(and_r(v288, splat(1u32 as u32)), splat(0u32 as u32));
										v291 = v290;
										v292 = and_r(v279, v291);
										v293 = any(&v292);
										if v293 {
											v298 = lda_u32(add64(v188, cat_w(v284, R([vdupq_n_u32(0); 2]))), v292);
											v303 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v298)), R([vdupq_n_u32(0); 2]))), v292);
											v307 = lda_u32(add64(v188, cat_w(add_r(v303, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v292);
											v308 = bsl_r(v292, v307, v274);
											v309 = (l64(v188)[first(&v292)] as u64);
											v310 = (words2(v189)[first(&v292)] as u32);
											v311 = (words2(v195)[first(&v292)] as u32);
											v312 = (words2(v308)[first(&v292)] as u32);
											v313 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v292, v309, v310, v311, v312, v312);
											v314 = bsl_r(v292, splat(if v313 { u32::MAX } else { 0 }), v290);
											(v317, v318) = (v314, v308);
											break 'b36;
										} else {
											(v317, v318) = (v290, v274);
											break 'b36;
										}
									}
									'b46: {
										v319 = v317;
										v320 = and_r(v279, v319);
										v321 = any(&v320);
										if v321 {
											v323 = lda_u32(v287, v320);
											sta_u32(v287, v320, orr_r(v323, splat(2u32 as u32)));
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v328 = bic_r(v279, v164);
									v329 = any(&v328);
									if v329 {
										v332 = bsl_r(v328, add_r(v273, splat(1u32 as u32)), v273);
										(v272, v273, v274) = (v328, v332, v318);
										continue 'l18;
									} else {
										(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v338 = any(&v335);
								if v338 {
									v341 = clt_r(v336, v189);
									v342 = and_r(v335, v341);
									v343 = any(&v342);
									if v343 {
										'b47: {
											v347 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v336));
											v351 = lda_u32(add64(v188, cat_w(add_r(v347, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v342);
											v352 = ceq_r(v351, splat(0u32 as u32));
											v353 = v352;
											v354 = and_r(v342, v353);
											v358 = lda_u32(add64(v188, cat_w(add_r(v347, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v354);
											v361 = bsl_r(v342, and_r(v352, cgt_r(v358, splat(0u32 as u32))), v337);
											v362 = v361;
											v363 = and_r(v342, v362);
											v364 = any(&v363);
											if v364 {
												v367 = (l64(v188)[first(&v363)] as u64);
												v368 = (words2(v189)[first(&v363)] as u32);
												v369 = (words2(v195)[first(&v363)] as u32);
												v370 = (words2(v336)[first(&v363)] as u32);
												v371 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v363, v367, v368, v369, v370);
												v372 = bsl_r(v363, splat(if v371 { u32::MAX } else { 0 }), v361);
												v375 = v372;
												break 'b47;
											} else {
												v375 = v361;
												break 'b47;
											}
										}
										'b59: {
											v376 = v375;
											v377 = and_r(v342, v376);
											v378 = any(&v377);
											if v378 {
												v382 = add64(v188, cat_w(add_r(v347, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
												v383 = lda_u32(v382, v377);
												sta_u32(v382, v377, orr_r(v383, splat(8u32 as u32)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v388 = bic_r(v342, v164);
										v389 = any(&v388);
										if v389 {
											v392 = bsl_r(v388, add_r(v336, splat(1u32 as u32)), v336);
											(v335, v336, v337) = (v388, v392, v361);
											continue 'l28;
										} else {
											(v395, v396) = (v165, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v395, v396) = (v165, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v395, v396) = (v165, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v397 = any(&v395);
									if v397 {
										v400 = clt_r(v396, v189);
										v401 = and_r(v395, v400);
										v402 = any(&v401);
										if v402 {
											'b60: {
												v406 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v396));
												v410 = lda_u32(add64(v188, cat_w(add_r(v406, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v401);
												v413 = cne_r(and_r(v410, splat(8u32 as u32)), splat(0u32 as u32));
												v414 = and_r(v401, v413);
												v415 = any(&v414);
												if v415 {
													sta_u32(add64(v188, cat_w(add_r(v406, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v414, splat(9u32 as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v424 = bic_r(v401, v164);
											v425 = any(&v424);
											if v425 {
												v428 = bsl_r(v424, add_r(v396, splat(1u32 as u32)), v396);
												(v395, v396) = (v424, v428);
												continue 'l39;
											} else {
												(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v440 = any(&v431);
										if v440 {
											v449 = clt_r(v432, v189);
											v450 = and_r(v431, v449);
											v451 = any(&v450);
											if v451 {
												'b73: {
													v455 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v432));
													v458 = lda_u32(add64(v188, cat_w(v455, R([vdupq_n_u32(0); 2]))), v450);
													v462 = lda_u32(add64(v188, cat_w(add_r(v455, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v450);
													v466 = lda_u32(add64(v188, cat_w(add_r(v455, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v450);
													v468 = cne_r(v466, splat(0u32 as u32));
													v469 = and_r(v450, v468);
													v470 = bic_r(v450, v469);
													v471 = bic_r(v470, v164);
													v472 = any(&v471);
													if v472 {
														v475 = (l64(v188)[first(&v471)] as u64);
														v476 = (words2(v189)[first(&v471)] as u32);
														v477 = (words2(v195)[first(&v471)] as u32);
														v478 = (words2(v432)[first(&v471)] as u32);
														v479 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v471, v475, v476, v477, v478);
														(v492, v493, v494, v495, v496, v497, v498, v499, v500) = (v471, splat(0u32 as u32), v433, v434, v435, v436, v437, v438, v439);
														'l72: loop {
															v501 = any(&v492);
															if v501 {
																v504 = clt_r(v493, v462);
																v505 = and_r(v492, v504);
																v506 = any(&v505);
																if v506 {
																	'b92: {
																		v514 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), add_r(v458, v493))), R([vdupq_n_u32(0); 2]))), v505);
																		v518 = lda_u32(add64(v188, cat_w(add_r(v514, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v505);
																		v520 = ceq_r(v518, splat(0u32 as u32));
																		v521 = and_r(v505, v520);
																		v522 = bsl_r(v521, splat(0u32 as u32), v494);
																		v523 = bic_r(v505, v521);
																		v525 = ceq_r(v518, splat(2u32 as u32));
																		v526 = and_r(v523, v525);
																		v527 = bsl_r(v526, splat(3u32 as u32), v522);
																		v528 = orr_r(v521, v526);
																		v529 = bic_r(v523, v528);
																		v533 = lda_u32(add64(v188, cat_w(add_r(v514, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v529);
																		v535 = ceq_r(v533, splat(4294967295u32 as u32));
																		v536 = and_r(v529, v535);
																		v537 = bic_r(v529, v535);
																		v539 = bsl_r(v537, splat(2u32 as u32), bsl_r(v536, splat(1u32 as u32), v495));
																		v540 = bsl_r(v529, v539, v527);
																		if v479 {
																			v544 = bsl_r(v505, ceq_r(v540, splat(3u32 as u32)), splat(if v479 { u32::MAX } else { 0 }));
																			v547 = v544;
																			break 'b92;
																		} else {
																			v547 = splat(if v479 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v548 = v547;
																		v549 = and_r(v505, v548);
																		v550 = bic_r(v505, v549);
																		v551 = bic_r(v550, v164);
																		v552 = any(&v551);
																		if v552 {
																			'b110: {
																				v555 = ceq_r(v540, splat(0u32 as u32));
																				v556 = and_r(v551, v555);
																				v557 = bic_r(v551, v555);
																				v559 = bsl_r(v556, add_r(v496, splat(1u32 as u32)), v496);
																				v561 = ceq_r(v540, splat(1u32 as u32));
																				v562 = and_r(v557, v561);
																				v563 = bic_r(v557, v561);
																				v565 = bsl_r(v562, add_r(v497, splat(1u32 as u32)), v497);
																				v566 = ceq_r(v540, splat(2u32 as u32));
																				v567 = v566;
																				v568 = and_r(v563, v567);
																				v569 = bic_r(v563, v567);
																				v571 = bsl_r(v568, add_r(v498, splat(1u32 as u32)), v498);
																				v573 = bsl_r(v569, add_r(v499, splat(1u32 as u32)), v499);
																				v574 = and_r(v551, v567);
																				v575 = any(&v574);
																				if v575 {
																					'b117: {
																						v590 = lda_u32(add64(v188, cat_w(add_r(add_r(v514, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v574);
																						v594 = lda_u32(add64(v188, cat_w(add_r(v514, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v574);
																						v595 = ceq_r(v590, v594);
																						v596 = v595;
																						v597 = bic_r(v574, v596);
																						v598 = any(&v597);
																						if v598 {
																							v607 = (l64(v188)[first(&v597)] as u64);
																							v608 = (words2(v189)[first(&v597)] as u32);
																							v609 = (words2(v195)[first(&v597)] as u32);
																							v610 = (words2(v590)[first(&v597)] as u32);
																							v611 = (words2(v594)[first(&v597)] as u32);
																							v612 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v597, v607, v608, v609, v610, v611);
																							v613 = bsl_r(v597, splat(if v612 { u32::MAX } else { 0 }), v595);
																							v616 = v613;
																							break 'b117;
																						} else {
																							v616 = v595;
																							break 'b117;
																						}
																					}
																					v617 = bsl_r(v574, v616, v566);
																					v601 = v617;
																					break 'b110;
																				} else {
																					v601 = v566;
																					break 'b110;
																				}
																			}
																			v602 = v601;
																			v603 = and_r(v551, v602);
																			v605 = bsl_r(v603, add_r(v500, splat(1u32 as u32)), v500);
																			(v578, v579, v580, v581, v582) = (v559, v565, v571, v573, v605);
																			break 'b103;
																		} else {
																			(v578, v579, v580, v581, v582) = (v496, v497, v498, v499, v500);
																			break 'b103;
																		}
																	}
																	v583 = bic_r(v505, v164);
																	v584 = any(&v583);
																	if v584 {
																		v620 = bsl_r(v583, add_r(v493, splat(1u32 as u32)), v493);
																		(v492, v493, v494, v495, v496, v497, v498, v499, v500) = (v583, v620, v540, v539, v578, v579, v580, v581, v582);
																		continue 'l72;
																	} else {
																		(v482, v483, v484, v485, v486, v487, v488) = (v540, v539, v578, v579, v580, v581, v582);
																		break 'b73;
																	}
																} else {
																	(v482, v483, v484, v485, v486, v487, v488) = (v494, v495, v496, v497, v498, v499, v500);
																	break 'b73;
																}
															} else {
																(v482, v483, v484, v485, v486, v487, v488) = (v494, v495, v496, v497, v498, v499, v500);
																break 'b73;
															}
														}
													} else {
														(v482, v483, v484, v485, v486, v487, v488) = (v433, v434, v435, v436, v437, v438, v439);
														break 'b73;
													}
												}
												v489 = bic_r(v450, v164);
												v490 = any(&v489);
												if v490 {
													v624 = bsl_r(v489, add_r(v432, splat(1u32 as u32)), v432);
													(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v489, v624, v482, v483, v484, v485, v486, v487, v488);
													continue 'l50;
												} else {
													(v442, v443, v444, v445, v446) = (v484, v485, v486, v488, v487);
													break 'b63;
												}
											} else {
												(v442, v443, v444, v445, v446) = (v435, v436, v437, v439, v438);
												break 'b63;
											}
										} else {
											(v442, v443, v444, v445, v446) = (v435, v436, v437, v439, v438);
											break 'b63;
										}
									}
									if v166 {
										v628 = add_r(v197, mul_r(splat(4u32 as u32), v442));
										v630 = add_r(v628, mul_r(splat(4u32 as u32), v443));
										v632 = add_r(v630, mul_r(splat(4u32 as u32), v444));
										(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650) = (v165, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v445, splat(0u32 as u32), splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v651 = any(&v635);
												if v651 {
													v662 = clt_r(v636, v189);
													v663 = and_r(v635, v662);
													v664 = any(&v663);
													if v664 {
														'b93: {
															v668 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v636));
															v671 = lda_u32(add64(v188, cat_w(v668, R([vdupq_n_u32(0); 2]))), v663);
															v675 = lda_u32(add64(v188, cat_w(add_r(v668, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v663);
															v679 = lda_u32(add64(v188, cat_w(add_r(v668, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v663);
															v681 = cne_r(v679, splat(0u32 as u32));
															v682 = and_r(v663, v681);
															v683 = any(&v682);
															if v683 {
																v687 = bsl_r(v682, add_r(v637, splat(1u32 as u32)), v637);
																v688 = fla(cx.fp as u64 + 20144, 208);
																v689 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v690 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v682, v94, v689, v636, 0u32);
																v691 = lo::<2, 4>(v690);
																v692 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v693 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v682, v94, v692, v636, 1u32);
																v694 = lo::<2, 4>(v693);
																v695 = ceq_r(v638, splat(0u32 as u32));
																v697 = orr_r(v695, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v691.0[r]), vreinterpretq_s32_u32(v639.0[r])))));
																v698 = ceq_r(v691, v639);
																v702 = orr_r(v697, and_r(v698, clt_r(v694, v640)));
																v703 = and_r(v682, v702);
																v704 = bsl_r(v703, v691, v639);
																v705 = bsl_r(v703, v694, v640);
																v706 = bsl_r(v703, v679, v638);
																(v709, v710, v711, v712, v713) = (v682, v687, v706, v704, v705);
																break 'b93;
															} else {
																(v709, v710, v711, v712, v713) = (v58, v637, v638, v639, v640);
																break 'b93;
															}
														}
														'b105: {
															v714 = bic_r(v663, v709);
															v715 = bic_r(v714, v164);
															v716 = any(&v715);
															if v716 {
																v718 = (l64(v188)[first(&v715)] as u64);
																v719 = (words2(v189)[first(&v715)] as u32);
																v720 = (words2(v195)[first(&v715)] as u32);
																v721 = (words2(v636)[first(&v715)] as u32);
																v722 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v715, v718, v719, v720, v721);
																(v738, v739, v740, v741, v742, v743, v744, v745, v746, v747, v748, v749) = (v715, splat(0u32 as u32), v641, v642, v643, v644, v645, v646, v647, v648, v649, v650);
																'l104: loop {
																	v750 = any(&v738);
																	if v750 {
																		v753 = clt_r(v739, v675);
																		v754 = and_r(v738, v753);
																		v755 = any(&v754);
																		if v755 {
																			'b122: {
																				v758 = add_r(v671, v739);
																				v763 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v758)), R([vdupq_n_u32(0); 2]))), v754);
																				v767 = lda_u32(add64(v188, cat_w(add_r(v763, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v754);
																				v768 = add_r(v763, splat(48u32 as u32));
																				v772 = lda_u32(add64(v188, cat_w(add_r(v763, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v754);
																				v774 = ceq_r(v772, splat(0u32 as u32));
																				v775 = and_r(v754, v774);
																				v776 = bsl_r(v775, splat(0u32 as u32), v740);
																				v777 = bic_r(v754, v775);
																				v779 = ceq_r(v772, splat(2u32 as u32));
																				v780 = and_r(v777, v779);
																				v781 = bsl_r(v780, splat(3u32 as u32), v776);
																				v782 = orr_r(v775, v780);
																				v783 = bic_r(v777, v782);
																				v787 = lda_u32(add64(v188, cat_w(add_r(v763, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v783);
																				v789 = ceq_r(v787, splat(4294967295u32 as u32));
																				v790 = and_r(v783, v789);
																				v791 = bic_r(v783, v789);
																				v793 = bsl_r(v791, splat(2u32 as u32), bsl_r(v790, splat(1u32 as u32), v741));
																				v794 = bsl_r(v783, v793, v781);
																				if v722 {
																					v798 = bsl_r(v754, ceq_r(v794, splat(3u32 as u32)), splat(if v722 { u32::MAX } else { 0 }));
																					v801 = v798;
																					break 'b122;
																				} else {
																					v801 = splat(if v722 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v802 = v801;
																				v803 = and_r(v754, v802);
																				v804 = bic_r(v754, v803);
																				v805 = bic_r(v804, v164);
																				v806 = any(&v805);
																				if v806 {
																					v810 = add64(v188, cat_w(add_r(v763, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																					v811 = lda_u32(v810, v805);
																					(v825, v826, v827) = (v805, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v828 = any(&v825);
																							if v828 {
																								v856 = clt_r(v826, splat(8u32 as u32));
																								v859 = and_r(v856, ceq_r(v827, splat(4294967295u32 as u32)));
																								v860 = and_r(v825, v859);
																								v861 = any(&v860);
																								if v861 {
																									v864 = cne_r(v811, splat(0u32 as u32));
																									v865 = v864;
																									v866 = and_r(v860, v865);
																									v872 = lda_u32(add64(v188, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v826))), R([vdupq_n_u32(0); 2]))), v866);
																									v875 = and_r(v864, ceq_r(v872, v811));
																									v876 = and_r(v860, v875);
																									v877 = bsl_r(v876, v826, v827);
																									v878 = bic_r(v860, v164);
																									v879 = any(&v878);
																									if v879 {
																										v883 = bsl_r(v878, add_r(v826, splat(1u32 as u32)), v826);
																										(v825, v826, v827) = (v878, v883, v877);
																										continue 'l125;
																									} else {
																										v830 = v877;
																										break 'b133;
																									}
																								} else {
																									v830 = v827;
																									break 'b133;
																								}
																							} else {
																								v830 = v827;
																								break 'b133;
																							}
																						}
																						'b138: {
																							sta_u32(add64(v188, cat_w(add_r(v763, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v805, v830);
																							v835 = ceq_r(v830, splat(4294967295u32 as u32));
																							v836 = ceq_r(v794, splat(0u32 as u32));
																							v838 = and_r(v835, v836);
																							v839 = and_r(v805, v838);
																							v841 = bsl_r(v839, add_r(v742, splat(1u32 as u32)), v742);
																							v844 = add64(v188, cat_w(add_r(v763, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
																							v845 = lda_u32(v844, v805);
																							v847 = cgt_r(v845, v743);
																							v848 = and_r(v805, v847);
																							v849 = lda_u32(v844, v848);
																							v850 = bsl_r(v848, v849, v743);
																							v851 = v836;
																							v852 = and_r(v805, v851);
																							v853 = bic_r(v805, v851);
																							v854 = any(&v852);
																							if v854 {
																								v887 = bsl_r(v852, add_r(v744, splat(1u32 as u32)), v744);
																								sta_u32(add64(v188, cat_w(add_r(v197, mul_r(splat(4u32 as u32), v744)), R([vdupq_n_u32(0); 2]))), v852, v758);
																								v895 = v887;
																								break 'b138;
																							} else {
																								v895 = v744;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v896 = any(&v853);
																							if v896 {
																								'b144: {
																									v899 = ceq_r(v794, splat(1u32 as u32));
																									v900 = and_r(v853, v899);
																									v901 = bic_r(v853, v899);
																									v902 = any(&v900);
																									if v902 {
																										v911 = bsl_r(v900, add_r(v745, splat(1u32 as u32)), v745);
																										sta_u32(add64(v188, cat_w(add_r(v628, mul_r(splat(4u32 as u32), v745)), R([vdupq_n_u32(0); 2]))), v900, v758);
																										v919 = v911;
																										break 'b144;
																									} else {
																										v919 = v745;
																										break 'b144;
																									}
																								}
																								v920 = any(&v901);
																								if v920 {
																									'b157: {
																										v922 = ceq_r(v794, splat(2u32 as u32));
																										v923 = v922;
																										v924 = and_r(v901, v923);
																										v925 = any(&v924);
																										if v925 {
																											'b162: {
																												v931 = lda_u32(add64(v188, cat_w(add_r(v768, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v924);
																												v932 = lda_u32(v810, v924);
																												v933 = ceq_r(v931, v932);
																												v934 = v933;
																												v935 = bic_r(v924, v934);
																												v936 = any(&v935);
																												if v936 {
																													v945 = (l64(v188)[first(&v935)] as u64);
																													v946 = (words2(v189)[first(&v935)] as u32);
																													v947 = (words2(v195)[first(&v935)] as u32);
																													v948 = (words2(v931)[first(&v935)] as u32);
																													v949 = (words2(v932)[first(&v935)] as u32);
																													v950 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v935, v945, v946, v947, v948, v949);
																													v951 = bsl_r(v935, splat(if v950 { u32::MAX } else { 0 }), v933);
																													v954 = v951;
																													break 'b162;
																												} else {
																													v954 = v933;
																													break 'b162;
																												}
																											}
																											v955 = bsl_r(v924, v954, v922);
																											v939 = v955;
																											break 'b157;
																										} else {
																											v939 = v922;
																											break 'b157;
																										}
																									}
																									'b166: {
																										v940 = v939;
																										v941 = and_r(v901, v940);
																										v942 = bic_r(v901, v940);
																										v943 = any(&v941);
																										if v943 {
																											v958 = bsl_r(v941, add_r(v746, splat(1u32 as u32)), v746);
																											sta_u32(add64(v188, cat_w(add_r(v630, mul_r(splat(4u32 as u32), v746)), R([vdupq_n_u32(0); 2]))), v941, v758);
																											v966 = v958;
																											break 'b166;
																										} else {
																											v966 = v746;
																											break 'b166;
																										}
																									}
																									v967 = any(&v942);
																									if v967 {
																										'b173: {
																											v969 = and_r(v942, v923);
																											v970 = bic_r(v942, v923);
																											v971 = any(&v969);
																											if v971 {
																												v975 = bsl_r(v969, add_r(v747, splat(1u32 as u32)), v747);
																												sta_u32(add64(v188, cat_w(add_r(v630, mul_r(splat(4u32 as u32), v747)), R([vdupq_n_u32(0); 2]))), v969, v758);
																												v983 = v975;
																												break 'b173;
																											} else {
																												v983 = v747;
																												break 'b173;
																											}
																										}
																										v984 = any(&v970);
																										if v984 {
																											v987 = bsl_r(v970, add_r(v748, splat(1u32 as u32)), v748);
																											sta_u32(add64(v188, cat_w(add_r(v632, mul_r(splat(4u32 as u32), v748)), R([vdupq_n_u32(0); 2]))), v970, v758);
																											(v905, v906, v907, v908) = (v919, v966, v983, v987);
																											break 'b143;
																										} else {
																											(v905, v906, v907, v908) = (v919, v966, v983, v748);
																											break 'b143;
																										}
																									} else {
																										(v905, v906, v907, v908) = (v919, v966, v747, v748);
																										break 'b143;
																									}
																								} else {
																									(v905, v906, v907, v908) = (v919, v746, v747, v748);
																									break 'b143;
																								}
																							} else {
																								(v905, v906, v907, v908) = (v745, v746, v747, v748);
																								break 'b143;
																							}
																						}
																						(v995, v996, v997, v998) = (v805, splat(0u32 as u32), v768, v749);
																						'l145: loop {
																							'b154: {
																								v999 = any(&v995);
																								if v999 {
																									v1005 = clt_r(v996, v767);
																									v1006 = and_r(v995, v1005);
																									v1007 = any(&v1006);
																									if v1007 {
																										'b165: {
																											v1012 = lda_u32(add64(v188, cat_w(v997, R([vdupq_n_u32(0); 2]))), v1006);
																											v1016 = lda_u32(add64(v188, cat_w(add_r(v997, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1006);
																											v1020 = lda_u32(add64(v188, cat_w(add_r(v997, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1006);
																											v1024 = lda_u32(add64(v188, cat_w(add_r(v997, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1006);
																											v1028 = lda_u32(add64(v188, cat_w(add_r(v997, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v1006);
																											v1029 = cne_r(v1012, splat(5u32 as u32));
																											v1031 = and_r(v1029, cne_r(v1012, splat(7u32 as u32)));
																											v1034 = and_r(v1031, ceq_r(and_r(v1024, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1036 = and_r(v1034, cne_r(v1028, splat(0u32 as u32)));
																											v1037 = v1036;
																											v1038 = and_r(v1006, v1037);
																											v1039 = any(&v1038);
																											if v1039 {
																												v1043 = orr_r(v1020, R(core::array::from_fn(|r| vshlq_u32(v1028.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1044 = (l64(v188)[first(&v1038)] as u64);
																												v1045 = (words2(v191)[first(&v1038)] as u32);
																												v1046 = (words2(v193)[first(&v1038)] as u32);
																												v1047 = (words2(v1016)[first(&v1038)] as u32);
																												v1048 = (words2(v1043)[first(&v1038)] as u32);
																												v1049 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1038, v1044, v1045, v1046, v1047, v1048);
																												v1050 = bsl_r(v1038, splat(if v1049 { u32::MAX } else { 0 }), v1036);
																												v1053 = v1050;
																												break 'b165;
																											} else {
																												v1053 = v1036;
																												break 'b165;
																											}
																										}
																										v1054 = v1053;
																										v1055 = and_r(v1006, v1054);
																										v1057 = bsl_r(v1055, add_r(v998, splat(1u32 as u32)), v998);
																										v1062 = bsl_r(v1006, add_r(v997, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1020)))), v997);
																										v1063 = bic_r(v1006, v164);
																										v1064 = any(&v1063);
																										if v1064 {
																											v1067 = bsl_r(v1063, add_r(v996, splat(1u32 as u32)), v996);
																											(v995, v996, v997, v998) = (v1063, v1067, v1062, v1057);
																											continue 'l145;
																										} else {
																											(v1001, v1002) = (v1062, v1057);
																											break 'b154;
																										}
																									} else {
																										(v1001, v1002) = (v997, v998);
																										break 'b154;
																									}
																								} else {
																									(v1001, v1002) = (v997, v998);
																									break 'b154;
																								}
																							}
																							if v722 {
																								v1072 = add64(v188, cat_w(add_r(v1001, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
																								v1073 = lda_u32(v1072, v805);
																								sta_u32(v1072, v805, orr_r(v1073, splat(16777216u32 as u32)));
																								(v814, v815, v816, v817, v818, v819, v820, v821) = (v841, v850, v895, v905, v906, v907, v908, v1002);
																								break 'b126;
																							} else {
																								(v814, v815, v816, v817, v818, v819, v820, v821) = (v841, v850, v895, v905, v906, v907, v908, v1002);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v814, v815, v816, v817, v818, v819, v820, v821) = (v742, v743, v744, v745, v746, v747, v748, v749);
																					break 'b126;
																				}
																			}
																			v822 = bic_r(v754, v164);
																			v823 = any(&v822);
																			if v823 {
																				v1079 = bsl_r(v822, add_r(v739, splat(1u32 as u32)), v739);
																				(v738, v739, v740, v741, v742, v743, v744, v745, v746, v747, v748, v749) = (v822, v1079, v794, v793, v814, v815, v816, v817, v818, v819, v820, v821);
																				continue 'l104;
																			} else {
																				(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v794, v793, v814, v815, v816, v817, v818, v819, v820, v821);
																				break 'b105;
																			}
																		} else {
																			(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v740, v741, v742, v743, v744, v745, v746, v747, v748, v749);
																			break 'b105;
																		}
																	} else {
																		(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v740, v741, v742, v743, v744, v745, v746, v747, v748, v749);
																		break 'b105;
																	}
																}
															} else {
																(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650);
																break 'b105;
															}
														}
														v735 = bic_r(v663, v164);
														v736 = any(&v735);
														if v736 {
															v1083 = bsl_r(v735, add_r(v636, splat(1u32 as u32)), v636);
															(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650) = (v735, v1083, v710, v711, v712, v713, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734);
															continue 'l74;
														} else {
															(v653, v654, v655, v656, v657, v658, v659) = (v734, v710, v728, v727, v711, v712, v713);
															break 'b85;
														}
													} else {
														(v653, v654, v655, v656, v657, v658, v659) = (v650, v637, v644, v643, v638, v639, v640);
														break 'b85;
													}
												} else {
													(v653, v654, v655, v656, v657, v658, v659) = (v650, v637, v644, v643, v638, v639, v640);
													break 'b85;
												}
											}
											if v166 {
												'b100: {
													sta_u32(add64(v188, splat64(476u64 as u64)), v165, v653);
													sta_u32(add64(v188, splat64(460u64 as u64)), v165, v654);
													sta_u32(add64(v188, splat64(496u64 as u64)), v165, v655);
													sta_u32(add64(v188, splat64(500u64 as u64)), v165, v442);
													sta_u32(v196, v165, v197);
													sta_u32(add64(v188, splat64(512u64 as u64)), v165, v443);
													sta_u32(add64(v188, splat64(516u64 as u64)), v165, v628);
													sta_u32(add64(v188, splat64(520u64 as u64)), v165, v444);
													sta_u32(add64(v188, splat64(524u64 as u64)), v165, v630);
													sta_u32(add64(v188, splat64(528u64 as u64)), v165, v446);
													sta_u32(add64(v188, splat64(532u64 as u64)), v165, v632);
													sta_u32(add64(v188, splat64(508u64 as u64)), v165, v656);
													sta_u32(add64(v188, splat64(536u64 as u64)), v165, v445);
													v1112 = cne_r(v657, splat(0u32 as u32));
													v1113 = and_r(v165, v1112);
													v1114 = any(&v1113);
													if v1114 {
														sta_u32(add64(v188, splat64(464u64 as u64)), v1113, v657);
														sta_u32(add64(v188, splat64(468u64 as u64)), v1113, v658);
														sta_u32(add64(v188, splat64(472u64 as u64)), v1113, v659);
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1125 = add64(v133, splat64(408u64 as u64));
												v1127 = lda_u32(add64(v188, splat64(492u64 as u64)), v165);
												sta_u32(v1125, v165, sub_r(v1127, splat(320u32 as u32)));
												v1131 = cne_r(v654, splat(0u32 as u32));
												v1132 = and_r(v165, v1131);
												v1133 = any(&v1132);
												if v1133 {
													v1135 = add64(v133, splat64(360u64 as u64));
													sta_u32(v1135, v1132, orr_r(splat(2147483648u32 as u32), v657));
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
	} else {
		i0bc123ae0db67ca4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v28, a0, a1, a2, v88, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn i4b4c037e1dba2bc5(cx: Cx) {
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
	ic5056256bbc2e23e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_rhead`, called.
pub(super) unsafe fn i4b7915481f5c7f8e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = fla(cx.fp as u64 + 9728, 48);
				cpy(at((cx.fp as u64 + 9728), iota(0), 48), [(v43 as u64); 8], &v40, 48);
				v46 = fla(cx.fp as u64 + 9760, 48);
				v47 = ld_u32(((cx.fp as u64 + 9760)) as *const u8, iota(0), 48);
				v48 = cle_r(v47, splat(1u32 as u32));
				v49 = v48;
				v50 = bic_r(v40, v49);
				v51 = fla(cx.fp as u64 + 9764, 48);
				v52 = ld_u32(((cx.fp as u64 + 9764)) as *const u8, iota(0), 48);
				v56 = ceq_r(orr_r(v48, ceq_r(v52, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v57, v65), 1);
					v69 = bsl_r(v57, v68, v39);
					v70 = orr_r(v38, v57);
					(v73, v74) = (v70, v69);
					break 'b9;
				} else {
					(v73, v74) = (v38, v39);
					break 'b9;
				}
			}
			v75 = bic_r(v40, v73);
			v76 = any(&v75);
			if v76 {
				v78 = i3808afbac743e7f1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v75, v17, a1, a2, a3);
				v79 = bsl_r(v75, v78, v74);
				v61 = v79;
				break 'b8;
			} else {
				v61 = v74;
				break 'b8;
			}
		} else {
			v61 = v39;
			break 'b8;
		}
	}
	return v61;
}

/// `runs_get`, called.
pub(super) unsafe fn i4b9a088fde59c692(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `ow_hash`, called.
pub(super) unsafe fn i4bc72a77ee4fbb82(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v16: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	v0 = k;
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(v11, v12, v13) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(v12, a3);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v27 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v20, v12), 4);
					v28 = i0e5e0bd49fbea5d3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, a0, a1, v27);
					v30 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, v9, 0u32, v13, v28);
					v31 = bsl_w(v20, v30, v13);
					if v21 {
						v35 = bsl_r(v20, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v20, v35, v31);
						continue 'l1;
					} else {
						v16 = v31;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `delta_first`, called.
pub(super) unsafe fn i4bd5df363171e283(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v37: u32;
	'b3: {
		v4 = k;
		v11 = (l64(a1)[first(&v4)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a1, splat64(8u64 as u64)), v4);
			v25 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v18, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v26 = lda_u32(a1, v4);
			v31 = add64(add64(v25, mul64(cat_w(mul_r(v26, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(add64(v31, splat64((((a2 as u64)).wrapping_mul(4u64)) as u64)), v4);
			v39 = v35;
			break 'b3;
		} else {
			v37 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v11, a2);
			v39 = splat(v37 as u32);
			break 'b3;
		}
	}
	return v39;
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe fn i4bd6fcee000642b9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	v1 = k;
	v10 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = ibffddd52e206e1a2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i986bb4d2486b0c8b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `merge_sort_items_n`, called.
pub(super) unsafe fn i4bee269690b5071c(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v59: u32;
	let mut v60: R<4>;
	let mut v61: R<2>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, false);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = i9257fc8bc44d53ae(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v20, v37, a5);
			v26 = v61;
			break 'b5;
		} else {
			v24 = ib26030c91a1ca90d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `k0_pass_keep_items_inner`, called.
pub(super) unsafe fn i4bf6945ad4487085(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `enc_sample`, called.
pub(super) unsafe fn i4c12b4d7bda3e790(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<2>;
	let mut v27: i64;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v38: R<4>;
	let mut v39: i64;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v71: u32;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: u32;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v114: u32;
	let mut v256: u32;
	let mut v83: u32;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v121: u32;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<4>;
	let mut v197: u64;
	let mut v201: R<4>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<4>;
	let mut v218: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: u64;
	let mut v231: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v243: u32;
	let mut v246: u32;
	let mut v251: u32;
	'b4: {
		v2 = k;
		v27 = 0i64;
		v28 = add64(a0, splat64(240u64 as u64));
		v29 = lda_u64(v28, v2);
		v30 = fla(cx.fp as u64 + 12544, 88);
		v31 = (cx.fp as u64 + 15360);
		v32 = (l64(v29)[first(&v2)] as u64);
		i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v32, a4);
		v34 = (cx.fp as u64 + 29696);
		{ let f = [(v34 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v31 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12544), iota(0), 88), [(v31 as u64); 8], &v2, 88);
		{ let i = words2(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v38 = fla(cx.fp as u64 + 12552, 88);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words2(iota(0)); stj_u64(v2, splat64(v39 as u64), |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v41 = fla(cx.fp as u64 + 12560, 88);
		v42 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
		{ let i = words2(iota(0)); stj_u64(v2, v42, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v44 = add64(v30, splat64(40u64 as u64));
		v45 = (cx.fp as u64 + 26112);
		(((v45 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v48 = (cx.fp as u64 + 26120);
		(((v48 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v50 = (cx.fp as u64 + 26624);
		{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v50 as u64) as *mut u8, 16); }
		v52 = (cx.fp as u64 + 18176);
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v52 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), [(v52 as u64); 8], &v2, 16);
		v55 = add64(v30, splat64(56u64 as u64));
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		(((v48 as u64)) as *mut i64).write_unaligned(v39);
		{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v50 as u64) as *mut u8, 16); }
		v59 = (cx.fp as u64 + 18688);
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v59 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), [(v59 as u64); 8], &v2, 16);
		v62 = fla(cx.fp as u64 + 12616, 88);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 12624, 88);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 12628, 88);
		v67 = i3a40ebde172c7f2e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words2(iota(0)); stj_u32(v2, v67, |j| (((cx.fp as u64 + 12628)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < a3)) {
			(v71, v72, v73, v74) = (0u32, splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64));
			'l3: loop {
				'b9: {
					v75 = v71.checked_div(128u32).unwrap_or(0);
					v76 = any(&v2);
					if v76 {
						'b10: {
							v107 = v75.wrapping_mul(128u32);
							v108 = v71.wrapping_add(256u32);
							v109 = (v108 < a3);
							if v109 {
								v114 = v108;
								break 'b10;
							} else {
								v114 = a3;
								break 'b10;
							}
						}
						if ((v107 < v114)) {
							(v83, v84, v85, v86) = (v75, v72, v73, v74);
							'l17: loop {
								'b22: {
									v87 = fla(cx.fp as u64 + 26112, 104);
									cpy(at((cx.fp as u64 + 26112), iota(0), 104), l64(v28), &v2, 104);
									v89 = fla(cx.fp as u64 + 26148, 104);
									v90 = ld_u32(((cx.fp as u64 + 26148)) as *const u8, iota(0), 104);
									v91 = fla(cx.fp as u64 + 26200, 104);
									v92 = ld_u32(((cx.fp as u64 + 26200)) as *const u8, iota(0), 104);
									v98 = add_r(v90, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v92), splat(v83 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
									v100 = a3.wrapping_sub(v83.wrapping_mul(128u32));
									if ((128u32 < v100)) {
										v121 = 128u32;
										break 'b22;
									} else {
										v121 = v100;
										break 'b22;
									}
								}
								'b25: {
									v124 = lda_u64(add64(v29, cat_w(v98, R([vdupq_n_u32(0); 2]))), v2);
									v128 = lda_u64(add64(v29, cat_w(add_r(v98, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									v129 = fla(cx.fp as u64 + 20736, 16);
									v133 = lda_u64(add64(v29, cat_w(add_r(v98, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									{ let i = words2(iota(0)); stj_u64(v2, v133, |j| (((cx.fp as u64 + 20736)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v135 = fla(cx.fp as u64 + 20744, 16);
									v139 = lda_u64(add64(v29, cat_w(add_r(v98, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									{ let i = words2(iota(0)); stj_u64(v2, v139, |j| (((cx.fp as u64 + 20744)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v141 = fla(cx.fp as u64 + 21248, 16);
									v145 = lda_u64(add64(v29, cat_w(add_r(v98, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									{ let i = words2(iota(0)); stj_u64(v2, v145, |j| (((cx.fp as u64 + 21248)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v147 = fla(cx.fp as u64 + 21256, 16);
									v151 = lda_u64(add64(v29, cat_w(add_r(v98, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									{ let i = words2(iota(0)); stj_u64(v2, v151, |j| (((cx.fp as u64 + 21256)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v153 = ld_u64(((cx.fp as u64 + 12544)) as *const u8, iota(0), 88);
									v155 = lt64s(v124, v153);
									v156 = and_r(v2, v155);
									v157 = bic_r(v2, v155);
									v158 = bsl_w(v156, v124, v84);
									v159 = ld_u64(((cx.fp as u64 + 12544)) as *const u8, iota(0), 88);
									v160 = bsl_w(v157, v159, v158);
									{ let i = words2(iota(0)); stj_u64(v2, v160, |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v162 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
									v164 = lt64s(v162, v128);
									v165 = and_r(v2, v164);
									v166 = bic_r(v2, v164);
									v167 = bsl_w(v165, v128, v85);
									v168 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
									v169 = bsl_w(v166, v168, v167);
									{ let i = words2(iota(0)); stj_u64(v2, v169, |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v171 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
									v173 = lt64s(v171, v124);
									v174 = and_r(v2, v173);
									v175 = bic_r(v2, v173);
									v176 = bsl_w(v174, v124, v86);
									v177 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
									v178 = bsl_w(v175, v177, v176);
									{ let i = words2(iota(0)); stj_u64(v2, v178, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v180 = fla(cx.fp as u64 + 21760, 16);
									v181 = (l64(v44)[first(&v2)] as u64);
									v183 = eq64(v44, splat64(v181 as u64));
									v184 = bic_r(v2, v183);
									v185 = (l64(v129)[first(&v2)] as u64);
									v187 = eq64(v129, splat64(v185 as u64));
									v188 = bic_r(v2, v187);
									v189 = orr_r(v184, v188);
									v190 = any(&v189);
									if v190 {
										i4f6132819c91a982(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v44, v129);
										v193 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 21760), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b25;
									} else {
										i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v181, v185);
										v197 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 21760), iota(0), 16), [(v197 as u64); 8], &v2, 16);
										break 'b25;
									}
								}
								'b28: {
									cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 21760), iota(0), 16), &v2, 16);
									v201 = fla(cx.fp as u64 + 22272, 16);
									v202 = (l64(v55)[first(&v2)] as u64);
									v204 = eq64(v55, splat64(v202 as u64));
									v205 = bic_r(v2, v204);
									v206 = (l64(v141)[first(&v2)] as u64);
									v208 = eq64(v141, splat64(v206 as u64));
									v209 = bic_r(v2, v208);
									v210 = orr_r(v205, v209);
									v211 = any(&v210);
									if v211 {
										i0cba071281cdb38e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v55, v141);
										v214 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22272), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b28;
									} else {
										if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v202, v206);
										v218 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22272), iota(0), 16), [(v218 as u64); 8], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22272), iota(0), 16), &v2, 16);
								v225 = lda_u32(add64(v29, cat_w(add_r(v98, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
								v226 = and_r(v225, splat(65535u32 as u32));
								v227 = ld_u32(((cx.fp as u64 + 12624)) as *const u8, iota(0), 88);
								{ let i = words2(iota(0)); stj_u32(v2, add_r(v227, v226), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v230 = (v121 as u64);
								v231 = v128;
								v233 = sub64(v231, v124);
								v234 = { let w0 = l64(v233); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
								v238 = mul64(splat64(v230 as u64), cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v234))), R([vdupq_n_u32(0); 2])));
								v239 = ld_u64(((cx.fp as u64 + 12616)) as *const u8, iota(0), 88);
								{ let i = words2(iota(0)); stj_u64(v2, add64(v239, v238), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								if v76 {
									v243 = v83.wrapping_add(1u32);
									if v76 {
										'b35: {
											v246 = v243.wrapping_mul(128u32);
											if v109 {
												v251 = v108;
												break 'b35;
											} else {
												v251 = a3;
												break 'b35;
											}
										}
										if ((v246 < v251)) {
											(v83, v84, v85, v86) = (v243, v160, v169, v178);
											continue 'l17;
										} else {
											(v103, v104, v105) = (v160, v169, v178);
											break 'b9;
										}
									} else {
										(v103, v104, v105) = (v160, v169, v178);
										break 'b9;
									}
								} else {
									(v103, v104, v105) = (v160, v169, v178);
									break 'b9;
								}
							}
						} else {
							(v103, v104, v105) = (v72, v73, v74);
							break 'b9;
						}
					} else {
						(v103, v104, v105) = (v72, v73, v74);
						break 'b9;
					}
				}
				if v76 {
					v256 = v71.wrapping_add(2048u32);
					if v76 {
						if ((v256 < a3)) {
							(v71, v72, v73, v74) = (v256, v103, v104, v105);
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = fla(cx.fp as u64 + 23040, 88);
	cpy(at((cx.fp as u64 + 23040), iota(0), 88), at((cx.fp as u64 + 12544), iota(0), 88), &v2, 88);
	return ;
}

/// `semi_change_clear_inner`, called.
pub(super) unsafe fn i4c35cd4d204df620(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v112: u64;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v182: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = v70.wrapping_add(60u64);
				v113 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v133 = clt_r(v81, splat(v131 as u32));
				v134 = and_r(v100, v133);
				v135 = any(&v134);
				if v135 {
					v137 = v67.wrapping_add(8u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
					v140 = (((v137 as u64)) as *const u32).read_unaligned();
					v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
					v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
					{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v151 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v151.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v157 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v157);
					v160 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v161 = 320u32.wrapping_add(v160);
					v163 = (((v158.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_sub(v163).checked_div(4u32).unwrap_or(0);
					v168 = v165;
					break 'b19;
				} else {
					v168 = 0u32;
					break 'b19;
				}
			}
			v170 = clt_r(v81, splat(v168 as u32));
			v171 = and_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = v67.wrapping_add(16u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v175);
				v177 = (((v174 as u64)) as *const u32).read_unaligned();
				v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v177);
				v180 = (((v178.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v182); stj_u32(v171, splat(0u32 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_names_items_inner`, called.
pub(super) unsafe fn i4c3fcb2d80041c1f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `chains_count_items_inner`, called.
pub(super) unsafe fn i4c549253ae3e4edd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	v6 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (l64(a3)[first(&v6)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b9: {
				v64 = lda_u32(a3, v59);
				v66 = ceq_r(v64, splat(0u32 as u32));
				v67 = and_r(v59, v66);
				v68 = any(&v67);
				if v68 {
					v71 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v67, 176);
					v73 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v67, v71);
					v75 = ne64(v73, splat64(0u64 as u64));
					v76 = and_r(v67, v75);
					v77 = any(&v76);
					if v77 {
						sta_u32(v73, v76, splat(0u32 as u32));
						(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v87 = any(&v83);
					if v87 {
						v92 = lda_u32(add64(a3, splat64(8u64 as u64)), v83);
						v94 = clt_r(v84, v92);
						v95 = and_r(v83, v94);
						v96 = any(&v95);
						if v96 {
							'b17: {
								v102 = mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v104 = mul64(cat_w(v102, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v105 = add64(splat64(a4 as u64), v104);
								v106 = add64(splat64(a5 as u64), v104);
								v107 = lda_u32(a3, v95);
								v112 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(32u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v95);
								v113 = cne_r(v112, splat(0u32 as u32));
								v114 = v113;
								v115 = and_r(v95, v114);
								v116 = any(&v115);
								if v116 {
									v120 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v115, v102), 4);
									v121 = cne_r(v120, splat(0u32 as u32));
									v122 = v121;
									v123 = bic_r(v115, v122);
									v125 = ld_u32(base_on(&v123, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v123, v102), 4);
									v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v85);
									v130 = bsl_r(v115, ceq_r(v128, R([vdupq_n_u32(0); 2])), v113);
									(v133, v134) = (v130, v128);
									break 'b17;
								} else {
									(v133, v134) = (v113, v85);
									break 'b17;
								}
							}
							'b20: {
								v135 = v133;
								v136 = and_r(v95, v135);
								v137 = any(&v136);
								if v137 {
									v139 = lda_u32(a3, v136);
									v143 = add64(v105, mul64(cat_w(add_r(splat(160u32 as u32), v139), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v144 = lda_u32(v143, v136);
									sta_u32(v143, v136, add_r(v144, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v149 = bic_r(v95, v135);
								if v137 {
									v152 = lda_u32(add64(a3, splat64(16u64 as u64)), v136);
									v155 = add64(splat64(a2 as u64), cat_w(mul_r(v84, v152), R([vdupq_n_u32(0); 2])));
									v156 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v136, 176);
									v158 = ib0e6a60eacf87b1b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v136, v156, v155);
									v159 = bsl_r(v136, v158, v86);
									v162 = v159;
									break 'b23;
								} else {
									v162 = v86;
									break 'b23;
								}
							}
							v163 = bsl_r(v149, splat(0u32 as u32), v162);
							v164 = (l64(v105)[first(&v95)] as u64);
							v165 = (words2(v163)[first(&v95)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v164, a3, v165);
							v167 = bic_r(v95, v58);
							v168 = any(&v167);
							if v168 {
								v171 = bsl_r(v167, add_r(v84, splat(1u32 as u32)), v84);
								(v83, v84, v85, v86) = (v167, v171, v134, v163);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5034e876b6fd0686(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_header_items`'s chunk of every lane.
pub(super) unsafe fn i4c8fd61aed969e7c(cx: Cx) {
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
	i02ee8fc8e5324ddc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_start`, called.
pub(super) unsafe fn i4ce751489fa33aca(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i3d0a3e7b189e81d3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i5a84240c1be7ce5b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ic76b3ac96bbe96f8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

