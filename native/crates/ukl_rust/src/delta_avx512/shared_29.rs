//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f469d0f3f00265d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: bool) -> R<1> {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v409: bool;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v198: u64;
	let mut v199: u64;
	let mut v203: u64;
	let mut v204: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v424: R<2>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v509: R<2>;
	let mut v510: u64;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v432: R<1>;
	let mut v538: u64;
	let mut v539: u64;
	let mut v543: u64;
	let mut v544: u64;
	let mut v518: R<2>;
	let mut v520: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v237: u64;
	let mut v238: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v444: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: u64;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v256: bool;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v577: u64;
	let mut v578: u64;
	let mut v582: u64;
	let mut v583: u64;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v465: R<1>;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v663: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v595: bool;
	let mut v666: R<2>;
	let mut v667: u64;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v664: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v674: u64;
	let mut v675: u64;
	let mut v679: u64;
	let mut v680: u64;
	let mut v693: bool;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v622: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v714: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v317: R<2>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v339: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v782: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v789: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v738: R<1>;
	let mut v797: R<2>;
	let mut v798: u64;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v805: u64;
	let mut v806: u64;
	let mut v810: u64;
	let mut v811: u64;
	let mut v820: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v835: bool;
	let mut v826: R<1>;
	let mut v827: bool;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v966: R<1>;
	let mut v967: u32;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: u64;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v971: bool;
	let mut v856: u64;
	let mut v857: u64;
	let mut v861: u64;
	let mut v862: u64;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v873: u32;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: bool;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v877: bool;
	let mut v992: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1005: R<1>;
	let mut v898: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: bool;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v1010: R<1>;
	let mut v1012: R<1>;
	let mut v1015: R<1>;
	let mut v909: R<1>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: bool;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v1020: R<1>;
	let mut v1022: R<1>;
	let mut v1025: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: bool;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v934: R<1>;
	let mut v1043: R<1>;
	let mut v1046: R<1>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1052: u32;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v952: R<1>;
	let mut v955: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v961: u32;
	'b5: {
		v3 = k;
		v18 = 0u32;
		v34 = (l64(a0)[first(&v3) & 15] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v3, v36);
		v38 = (l64(a4)[first(&v3) & 15] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v3, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = add64(a0, splat64(184u64 as u64));
				v46 = lda_u64(v45, v3);
				v47 = add64(a0, splat64(176u64 as u64));
				v48 = lda_u64(v47, v3);
				v52 = lda_u32_o(add64(v48, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v53 = i85726ac7d9e6a363(cx, fp.wrapping_add(39424), v3, v46, v52);
				if a6 {
					v59 = lda_u64(v47, v3);
					v63 = lda_u32_o(add64(v59, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
					v64 = sub_r(v63, splat(1u32 as u32));
					v67 = v64;
					break 'b6;
				} else {
					v67 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v69 = ceq_r(v53, splat(4294967295u32 as u32));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				'b13: {
					v74 = lda_u64(v47, v71);
					v76 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v78 = lda_u32_o(add64(v74, v76), v71);
					v82 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v78.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
					v83 = and_r(v71, v82);
					v84 = any(&v83);
					if v84 {
						'b16: {
							v87 = lda_u64(v47, v83);
							v89 = lda_u32_o(add64(v87, v76), v83);
							v91 = and_r(R([{ let r = 0usize; vshlq_u32(v89.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
							v92 = add64(a0, splat64(192u64 as u64));
							v93 = lda_u64(v92, v83);
							v94 = lda_u64(v92, v83);
							v96 = lda_u32_o(add64(v94, splat64(324u64 as u64)), v83);
							v103 = lda_u32_o(add64(v93, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v96, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v83);
							v105 = i80816d4a2262e308(cx, fp.wrapping_add(39424), v83, a0, a1, v53, v91, v103);
							v106 = lda_u64(v45, v83);
							v107 = add64(a0, splat64(200u64 as u64));
							v108 = i7f92ef7d32c74d8d(cx, fp.wrapping_add(39424), v83, v106, v107, v53);
							v110 = ceq_r(v105, splat(4294967295u32 as u32));
							v111 = and_r(v83, v110);
							v112 = any(&v111);
							if v112 {
								'b19: {
									v122 = cne_r(v108, splat(4294967295u32 as u32));
									v123 = and_r(v111, v122);
									v124 = bic_r(v111, v122);
									v125 = any(&v123);
									if v125 {
										v133 = id8d3125bc56f2385(cx, fp.wrapping_add(39424), v123, a0, a1, a2, v108, a3, a4, a5, splat(0u32 as u32));
										v136 = v133;
										break 'b19;
									} else {
										v136 = splat(v18 as u32);
										break 'b19;
									}
								}
								v138 = bsl_r(v111, bsl_r(v124, splat(0u32 as u32), v136), splat(0u32 as u32));
								v139 = orr_r(v70, v111);
								(v128, v129) = (v139, v138);
								break 'b16;
							} else {
								(v128, v129) = (v70, splat(0u32 as u32));
								break 'b16;
							}
						}
						v130 = bic_r(v83, v128);
						v131 = any(&v130);
						if v131 {
							v141 = lda_u64(v47, v130);
							v143 = lda_u32_o(add64(v141, v76), v130);
							v146 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
							v147 = lda_u64(v45, v130);
							v154 = lda_u32_o(add64(v147, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v130);
							v155 = ceq_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v146, v155);
							v158 = and_r(v130, v157);
							v159 = bsl_r(v158, splat(0u32 as u32), v129);
							v160 = orr_r(v128, v158);
							v161 = bic_r(v130, v160);
							v162 = any(&v161);
							if v162 {
								'b36: {
									v165 = v146;
									v166 = and_r(v161, v165);
									v167 = bic_r(v161, v165);
									v168 = any(&v166);
									if v168 {
										v171 = v155;
										v172 = bic_r(v166, v171);
										v173 = any(&v172);
										if v173 {
											'b50: {
												v190 = fla((fp as u64).wrapping_add(45312), 80);
												v191 = (l64(a0)[first(&v172) & 15] as u64);
												v193 = eq64(a0, splat64(v191 as u64));
												v194 = bic_r(v172, v193);
												v195 = any(&v194);
												if v195 {
													v198 = (fp as u64).wrapping_add(45312);
													v199 = (fp as u64).wrapping_add(57344);
													i23d9d4a003f669ea(cx, fp.wrapping_add(48640), v172, a0, v154, v198.wrapping_sub(v199));
													break 'b50;
												} else {
													v203 = (fp as u64).wrapping_add(45312);
													v204 = (fp as u64).wrapping_add(57344);
													i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v172, v191, v154, v203.wrapping_sub(v204));
													break 'b50;
												}
											}
											v209 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v210 = bsl_r(v172, v209, splat(0u32 as u32));
											v176 = v210;
											break 'b36;
										} else {
											v176 = splat(0u32 as u32);
											break 'b36;
										}
									} else {
										v176 = splat(v18 as u32);
										break 'b36;
									}
								}
								'b51: {
									v177 = bsl_r(v167, splat(0u32 as u32), v176);
									v178 = lda_u64(v45, v161);
									v179 = i7f92ef7d32c74d8d(cx, fp.wrapping_add(39424), v161, v178, v107, v53);
									v180 = lda_u64(v47, v161);
									v182 = lda_u32_o(add64(v180, v76), v161);
									v185 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v182.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
									v186 = v185;
									v187 = and_r(v161, v186);
									v188 = any(&v187);
									if v188 {
										v212 = lda_u64(v92, v187);
										v213 = lda_u64(v92, v187);
										v215 = lda_u32_o(add64(v213, splat64(324u64 as u64)), v187);
										v222 = lda_u32_o(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v215, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v187);
										v225 = bsl_r(v187, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v222.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v185);
										v228 = v225;
										break 'b51;
									} else {
										v228 = v185;
										break 'b51;
									}
								}
								'b63: {
									v229 = fla((fp as u64).wrapping_add(13568), 384);
									v230 = fla((fp as u64).wrapping_add(25856), 384);
									v231 = (l64(a0)[first(&v161) & 15] as u64);
									v233 = eq64(a0, splat64(v231 as u64));
									v234 = bic_r(v161, v233);
									v235 = any(&v234);
									if v235 {
										v237 = (fp as u64).wrapping_add(25856);
										v238 = (fp as u64).wrapping_add(75776);
										ia36f48400955b90b(cx, fp.wrapping_add(39424), v161, a0, a1, a2, v53, v105, v237.wrapping_sub(v238));
										break 'b63;
									} else {
										v242 = (fp as u64).wrapping_add(25856);
										v243 = (fp as u64).wrapping_add(75776);
										i5d8799be08efec6f(cx, fp.wrapping_add(39424), v161, v231, a1, a2, v53, v105, v242.wrapping_sub(v243));
										break 'b63;
									}
								}
								cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v161, 384);
								i835011a9901a8c30(cx, fp.wrapping_add(39424), v161, a0, a1, v229, a2, v53, v179);
								v249 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v161, v229);
								(v251, v252, v253, v254, v255) = (v161, v249, v160, splat(0u32 as u32), v159);
								'l69: loop {
									'b86: {
										v256 = any(&v251);
										if v256 {
											v265 = cne_r(v252, splat(4294967295u32 as u32));
											v266 = and_r(v251, v265);
											v267 = any(&v266);
											if v267 {
												'b102: {
													v270 = and_r(v266, v165);
													v271 = any(&v270);
													if v271 {
														'b111: {
															v274 = cge_r(v252, v177);
															v275 = v274;
															v276 = bic_r(v270, v275);
															v277 = any(&v276);
															if v277 {
																v287 = i0429adf2657bc7c1(cx, fp.wrapping_add(39424), v276, a0, v154, v252);
																v289 = bsl_r(v276, ceq_r(v287, R([vdupq_n_u32(0); 1])), v274);
																v292 = v289;
																break 'b111;
															} else {
																v292 = v274;
																break 'b111;
															}
														}
														v293 = bsl_r(v270, v292, v146);
														v280 = v293;
														break 'b102;
													} else {
														v280 = v146;
														break 'b102;
													}
												}
												'b122: {
													v281 = v280;
													v282 = and_r(v266, v281);
													v283 = bic_r(v266, v282);
													v284 = bic_r(v283, v253);
													v285 = any(&v284);
													if v285 {
														v295 = ic9c863c4601e0f39(cx, fp.wrapping_add(50688), v284, a0, a1, a2, v53, v105, v252, splat(4294967295u32 as u32));
														v297 = ceq_r(v295, R([vdupq_n_u32(0); 1]));
														v298 = and_r(v284, v297);
														v299 = orr_r(v282, v298);
														v300 = bic_r(v284, v299);
														v301 = bic_r(v300, v253);
														v302 = any(&v301);
														if v302 {
															'b137: {
																v311 = cne_r(v179, splat(4294967295u32 as u32));
																v312 = v311;
																v313 = and_r(v301, v312);
																v314 = any(&v313);
																if v314 {
																	v317 = lda_u64(v45, v313);
																	v318 = id118d24d7d35159b(cx, fp.wrapping_add(39424), v313, a0, v317, v107, v53, v179, v105, v252, v228);
																	v320 = bsl_r(v313, ceq_r(v318, R([vdupq_n_u32(0); 1])), v311);
																	v323 = v320;
																	break 'b137;
																} else {
																	v323 = v311;
																	break 'b137;
																}
															}
															v324 = v323;
															v325 = and_r(v301, v324);
															v326 = orr_r(v299, v325);
															v327 = bic_r(v301, v326);
															v328 = bic_r(v327, v253);
															v329 = any(&v328);
															if v329 {
																v331 = id4ee874fa72e3c6b(cx, fp.wrapping_add(39424), v328, a0, a1, a2, v252, splat((1i64 as i32) as u32), a4, a5, v254);
																v332 = bsl_r(v328, v331, v254);
																if a3 {
																	v335 = bsl_r(v328, v331, v255);
																	v336 = orr_r(v253, v328);
																	(v305, v306, v307) = (v336, v332, v335);
																	break 'b122;
																} else {
																	(v305, v306, v307) = (v253, v332, v255);
																	break 'b122;
																}
															} else {
																(v305, v306, v307) = (v253, v254, v255);
																break 'b122;
															}
														} else {
															(v305, v306, v307) = (v253, v254, v255);
															break 'b122;
														}
													} else {
														(v305, v306, v307) = (v253, v254, v255);
														break 'b122;
													}
												}
												v308 = bic_r(v266, v305);
												v309 = any(&v308);
												if v309 {
													v339 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v308, v229);
													(v251, v252, v253, v254, v255) = (v308, v339, v305, v306, v307);
													continue 'l69;
												} else {
													(v258, v259, v260) = (v305, v306, v307);
													break 'b86;
												}
											} else {
												(v258, v259, v260) = (v253, v254, v255);
												break 'b86;
											}
										} else {
											(v258, v259, v260) = (v253, v254, v255);
											break 'b86;
										}
									}
									v261 = bic_r(v161, v258);
									v262 = any(&v261);
									if v262 {
										'b114: {
											v343 = cne_r(v179, splat(4294967295u32 as u32));
											v344 = and_r(v261, v343);
											v345 = bic_r(v261, v343);
											v346 = any(&v344);
											if v346 {
												v349 = id8d3125bc56f2385(cx, fp.wrapping_add(39424), v344, a0, a1, a2, v179, a3, a4, a5, v259);
												v352 = v349;
												break 'b114;
											} else {
												v352 = splat(v18 as u32);
												break 'b114;
											}
										}
										v354 = bsl_r(v261, bsl_r(v345, v259, v352), v260);
										v355 = orr_r(v258, v261);
										(v115, v116, v117) = (v355, v354, v259);
										break 'b13;
									} else {
										(v115, v116, v117) = (v258, v260, v259);
										break 'b13;
									}
								}
							} else {
								(v115, v116, v117) = (v160, v159, splat(0u32 as u32));
								break 'b13;
							}
						} else {
							(v115, v116, v117) = (v128, v129, splat(0u32 as u32));
							break 'b13;
						}
					} else {
						(v115, v116, v117) = (v70, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					}
				}
				v118 = bic_r(v71, v115);
				v119 = any(&v118);
				if v119 {
					'b28: {
						v357 = lda_u64(v45, v118);
						v358 = add64(a0, splat64(200u64 as u64));
						v359 = ic90a20b75212083c(cx, fp.wrapping_add(39424), v118, v357, v358, v53);
						v361 = cne_r(v359, splat(4294967295u32 as u32));
						v362 = and_r(v118, v361);
						v363 = any(&v362);
						if v363 {
							v366 = fla((fp as u64).wrapping_add(39424), 56);
							cpy(at((fp as u64).wrapping_add(39424), iota(0), 56), l64(v358), &v362, 56);
							v368 = fla((fp as u64).wrapping_add(39432), 56);
							v369 = ld_u64(((fp as u64).wrapping_add(39432)) as *const u8, iota(0), 56);
							v374 = lda_u32_o(add64(v369, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v359)), R([vdupq_n_u32(0); 1]))), v362);
							v375 = iaf4bf476efe83c0f(cx, fp.wrapping_add(39424), v362, v358, v359);
							v377 = cge_r(v374, v375);
							v378 = and_r(v362, v377);
							v379 = bsl_r(v378, splat(0u32 as u32), v116);
							v380 = orr_r(v115, v378);
							v381 = bic_r(v362, v380);
							v382 = any(&v381);
							if v382 {
								v391 = fla((fp as u64).wrapping_add(45056), 56);
								cpy(at((fp as u64).wrapping_add(45056), iota(0), 56), l64(v358), &v381, 56);
								v393 = ld_u64(((fp as u64).wrapping_add(45056)) as *const u8, iota(0), 56);
								v394 = fla((fp as u64).wrapping_add(45088), 56);
								v395 = ld_u32(((fp as u64).wrapping_add(45088)) as *const u8, iota(0), 56);
								v400 = lda_u32_o(add64(v393, mul64(cat_w(add_r(v395, v359), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v381);
								v401 = i21b852d3c51def55(cx, fp.wrapping_add(47616), v381, a0, v400);
								(v404, v405, v406, v407, v408) = (v381, v374, v380, v117, v379);
								'l31: loop {
									'b47: {
										v409 = any(&v404);
										if v409 {
											v419 = clt_r(v405, v375);
											v420 = and_r(v404, v419);
											v421 = any(&v420);
											if v421 {
												'b59: {
													v424 = i926abaf4c454e21a(cx, fp.wrapping_add(39424), v420, a0);
													v426 = ne64(v424, splat64(0u64 as u64));
													v427 = and_r(v420, v426);
													v428 = any(&v427);
													if v428 {
														{ let mut b = bits(&v427); if b != 0 { let a = l64(add64(v424, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b59;
													} else {
														break 'b59;
													}
												}
												'b72: {
													v435 = ibc8bc5270656860a(cx, fp.wrapping_add(39424), v420, a0, a1, a2, v401, v405);
													v437 = ceq_r(v435, R([vdupq_n_u32(0); 1]));
													v438 = and_r(v420, v437);
													v439 = bic_r(v420, v438);
													v440 = bic_r(v439, v406);
													v441 = any(&v440);
													if v441 {
														v444 = lda_u64(add64(v401, splat64(600u64 as u64)), v440);
														v450 = lda_u32(add64(v401, add64(v444, mul64(splat64(4u64 as u64), cat_w(v405, R([vdupq_n_u32(0); 1]))))), v440);
														v451 = id4ee874fa72e3c6b(cx, fp.wrapping_add(39424), v440, a0, a1, a2, v405, v450, a4, a5, v407);
														v452 = bsl_r(v440, v451, v407);
														if a3 {
															v461 = bsl_r(v440, v451, v408);
															v462 = orr_r(v406, v440);
															(v455, v456, v457) = (v462, v452, v461);
															break 'b72;
														} else {
															(v455, v456, v457) = (v406, v452, v408);
															break 'b72;
														}
													} else {
														(v455, v456, v457) = (v406, v407, v408);
														break 'b72;
													}
												}
												v458 = bic_r(v420, v455);
												v459 = any(&v458);
												if v459 {
													v465 = add_r(v405, splat(1u32 as u32));
													(v404, v405, v406, v407, v408) = (v458, v465, v455, v456, v457);
													continue 'l31;
												} else {
													(v411, v412, v413) = (v455, v456, v457);
													break 'b47;
												}
											} else {
												(v411, v412, v413) = (v406, v407, v408);
												break 'b47;
											}
										} else {
											(v411, v412, v413) = (v406, v407, v408);
											break 'b47;
										}
									}
									v414 = bic_r(v381, v411);
									v415 = bsl_r(v414, v412, v413);
									v416 = orr_r(v411, v414);
									(v385, v386, v387) = (v416, v415, v412);
									break 'b28;
								}
							} else {
								(v385, v386, v387) = (v380, v379, v117);
								break 'b28;
							}
						} else {
							(v385, v386, v387) = (v115, v116, v117);
							break 'b28;
						}
					}
					v388 = bic_r(v118, v385);
					v389 = any(&v388);
					if v389 {
						v468 = fla((fp as u64).wrapping_add(39424), 56);
						cpy(at((fp as u64).wrapping_add(39424), iota(0), 56), l64(v358), &v388, 56);
						v470 = fla((fp as u64).wrapping_add(39464), 56);
						v471 = ld_u32(((fp as u64).wrapping_add(39464)) as *const u8, iota(0), 56);
						v472 = cle_r(v471, splat(1u32 as u32));
						v473 = v472;
						v474 = bic_r(v388, v473);
						v475 = fla((fp as u64).wrapping_add(39468), 56);
						v476 = ld_u32(((fp as u64).wrapping_add(39468)) as *const u8, iota(0), 56);
						v480 = ceq_r(orr_r(v472, ceq_r(v476, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v481 = and_r(v388, v480);
						v482 = bsl_r(v481, splat(0u32 as u32), v386);
						v483 = orr_r(v385, v481);
						v484 = bic_r(v388, v483);
						v485 = any(&v484);
						if v485 {
							'b56: {
								v488 = lda_u64(v45, v484);
								v489 = mul_r(splat(8u32 as u32), v53);
								v495 = lda_u32_o(add64(v488, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v489, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v484);
								v496 = lda_u64(v45, v484);
								v502 = lda_u32_o(add64(v496, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v489, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v484);
								v503 = ceq_r(v495, splat(4294967295u32 as u32));
								v504 = v503;
								v505 = bic_r(v484, v504);
								v506 = any(&v505);
								if v506 {
									'b60: {
										v509 = fla((fp as u64).wrapping_add(45312), 80);
										v510 = (l64(a0)[first(&v505) & 15] as u64);
										v512 = eq64(a0, splat64(v510 as u64));
										v513 = bic_r(v505, v512);
										v514 = any(&v513);
										if v514 {
											v538 = (fp as u64).wrapping_add(45312);
											v539 = (fp as u64).wrapping_add(57344);
											i23d9d4a003f669ea(cx, fp.wrapping_add(48640), v505, a0, v495, v538.wrapping_sub(v539));
											break 'b60;
										} else {
											v543 = (fp as u64).wrapping_add(45312);
											v544 = (fp as u64).wrapping_add(57344);
											i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v505, v510, v495, v543.wrapping_sub(v544));
											break 'b60;
										}
									}
									v549 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v550 = bsl_r(v505, v549, splat(0u32 as u32));
									v517 = v550;
									break 'b56;
								} else {
									v517 = splat(0u32 as u32);
									break 'b56;
								}
							}
							'b68: {
								v518 = lda_u64(v47, v484);
								v520 = lda_u32_o(add64(v518, v76), v484);
								v524 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v520.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v525 = bic_r(v484, v524);
								v527 = bsl_r(v525, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v528 = iaff2791fccf95b1b(cx, fp.wrapping_add(39424), v484, a0, a1);
								v529 = v527;
								v530 = i08a51532e410e2d2(cx, fp.wrapping_add(39424), v484, v358, v529, v528);
								v531 = sub_r(R([vdupq_n_u32(0); 1]), v529);
								v532 = i08a51532e410e2d2(cx, fp.wrapping_add(39424), v484, v358, v531, v528);
								v534 = ceq_r(v502, splat(4294967295u32 as u32));
								v535 = and_r(v484, v534);
								v536 = any(&v535);
								if v536 {
									v554 = orr_r(v503, ceq_r(v532, R([vdupq_n_u32(0); 1])));
									v555 = and_r(v535, v554);
									v556 = bsl_r(v555, splat(0u32 as u32), v482);
									v557 = orr_r(v483, v555);
									v558 = bic_r(v535, v557);
									v559 = any(&v558);
									if v559 {
										'b81: {
											v568 = fla((fp as u64).wrapping_add(13824), 384);
											v569 = fla((fp as u64).wrapping_add(26112), 384);
											v570 = (l64(a0)[first(&v558) & 15] as u64);
											v572 = eq64(a0, splat64(v570 as u64));
											v573 = bic_r(v558, v572);
											v574 = any(&v573);
											if v574 {
												v577 = (fp as u64).wrapping_add(26112);
												v578 = (fp as u64).wrapping_add(57856);
												i9cc6d374311d81e8(cx, fp.wrapping_add(39424), v558, a0, v495, v577.wrapping_sub(v578));
												break 'b81;
											} else {
												v582 = (fp as u64).wrapping_add(26112);
												v583 = (fp as u64).wrapping_add(57856);
												ica855d72ba1e090d(cx, fp.wrapping_add(39424), v558, v570, v495, v582.wrapping_sub(v583));
												break 'b81;
											}
										}
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v558, 384);
										v588 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v558, v568);
										(v590, v591, v592, v593, v594) = (v558, v588, v557, v387, v556);
										'l87: loop {
											'b107: {
												v595 = any(&v590);
												if v595 {
													v605 = cne_r(v591, splat(4294967295u32 as u32));
													v606 = and_r(v590, v605);
													v607 = any(&v606);
													if v607 {
														'b123: {
															v610 = ic9c863c4601e0f39(cx, fp.wrapping_add(39424), v606, a0, a1, a2, v53, v495, v591, v67);
															v611 = ceq_r(v610, R([vdupq_n_u32(0); 1]));
															v612 = v611;
															v613 = bic_r(v606, v612);
															v614 = any(&v613);
															if v614 {
																v617 = i5da8b25900297753(cx, fp.wrapping_add(39424), v613, a0, a1, a2, v53, v591, (-1i64 as i32));
																v619 = bsl_r(v613, ceq_r(v617, R([vdupq_n_u32(0); 1])), v611);
																v622 = v619;
																break 'b123;
															} else {
																v622 = v611;
																break 'b123;
															}
														}
														'b140: {
															v623 = v622;
															v624 = and_r(v606, v623);
															v625 = bic_r(v606, v624);
															v626 = bic_r(v625, v592);
															v627 = any(&v626);
															if v627 {
																'b146: {
																	v629 = ie2797f7f427ed83c(cx, fp.wrapping_add(39424), v626, a0, a1, a2, v53, a6, v591, v531, v495, a4, a5, v593);
																	v630 = bsl_r(v626, v629, v593);
																	if a3 {
																		v640 = bsl_r(v626, cgt_r(v630, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																		v643 = v640;
																		break 'b146;
																	} else {
																		v643 = splat(if a3 { u32::MAX } else { 0 });
																		break 'b146;
																	}
																}
																v644 = v643;
																v645 = and_r(v626, v644);
																v646 = bsl_r(v645, v630, v594);
																v647 = orr_r(v592, v645);
																(v633, v634, v635) = (v647, v630, v646);
																break 'b140;
															} else {
																(v633, v634, v635) = (v592, v593, v594);
																break 'b140;
															}
														}
														v636 = bic_r(v606, v633);
														v637 = any(&v636);
														if v637 {
															v649 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v636, v568);
															(v590, v591, v592, v593, v594) = (v636, v649, v633, v634, v635);
															continue 'l87;
														} else {
															(v597, v598, v599) = (v633, v634, v635);
															break 'b107;
														}
													} else {
														(v597, v598, v599) = (v592, v593, v594);
														break 'b107;
													}
												} else {
													(v597, v598, v599) = (v592, v593, v594);
													break 'b107;
												}
											}
											v600 = bic_r(v558, v597);
											v601 = bsl_r(v600, v598, v599);
											v602 = orr_r(v597, v600);
											(v562, v563, v564) = (v602, v598, v601);
											break 'b68;
										}
									} else {
										(v562, v563, v564) = (v557, v387, v556);
										break 'b68;
									}
								} else {
									(v562, v563, v564) = (v483, v387, v482);
									break 'b68;
								}
							}
							v565 = bic_r(v484, v562);
							v566 = any(&v565);
							if v566 {
								'b90: {
									v652 = i926abaf4c454e21a(cx, fp.wrapping_add(39424), v565, a0);
									v653 = v530;
									v654 = and_r(v565, v653);
									v655 = bic_r(v565, v653);
									v656 = any(&v654);
									if v656 {
										v659 = bic_r(v654, v534);
										v660 = any(&v659);
										if v660 {
											'b108: {
												v666 = fla((fp as u64).wrapping_add(45312), 80);
												v667 = (l64(a0)[first(&v659) & 15] as u64);
												v669 = eq64(a0, splat64(v667 as u64));
												v670 = bic_r(v659, v669);
												v671 = any(&v670);
												if v671 {
													v674 = (fp as u64).wrapping_add(45312);
													v675 = (fp as u64).wrapping_add(57344);
													i23d9d4a003f669ea(cx, fp.wrapping_add(48640), v659, a0, v502, v674.wrapping_sub(v675));
													break 'b108;
												} else {
													v679 = (fp as u64).wrapping_add(45312);
													v680 = (fp as u64).wrapping_add(57344);
													i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v659, v667, v502, v679.wrapping_sub(v680));
													break 'b108;
												}
											}
											v685 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v686 = bsl_r(v659, v685, splat(0u32 as u32));
											v663 = v686;
											break 'b90;
										} else {
											v663 = splat(0u32 as u32);
											break 'b90;
										}
									} else {
										v663 = splat(v18 as u32);
										break 'b90;
									}
								}
								v664 = bsl_r(v655, v517, v663);
								(v688, v689, v690, v691, v692) = (v565, v517, v562, v563, v564);
								'l99: loop {
									'b119: {
										v693 = any(&v688);
										if v693 {
											v702 = clt_r(v689, v664);
											v703 = and_r(v688, v702);
											v704 = any(&v703);
											if v704 {
												'b134: {
													v708 = ne64(v652, splat64(0u64 as u64));
													v709 = and_r(v703, v708);
													v710 = any(&v709);
													if v710 {
														{ let mut b = bits(&v709); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b134;
													} else {
														break 'b134;
													}
												}
												'b149: {
													v717 = i0429adf2657bc7c1(cx, fp.wrapping_add(39424), v703, a0, v502, v689);
													v718 = ceq_r(v717, R([vdupq_n_u32(0); 1]));
													v719 = v718;
													v720 = bic_r(v703, v719);
													v721 = any(&v720);
													if v721 {
														v723 = ic9c863c4601e0f39(cx, fp.wrapping_add(39424), v720, a0, a1, a2, v53, v502, v689, v67);
														v725 = bsl_r(v720, ceq_r(v723, R([vdupq_n_u32(0); 1])), v718);
														v728 = v725;
														break 'b149;
													} else {
														v728 = v718;
														break 'b149;
													}
												}
												'b159: {
													v729 = v728;
													v730 = bic_r(v703, v729);
													v731 = any(&v730);
													if v731 {
														v733 = i5da8b25900297753(cx, fp.wrapping_add(39424), v730, a0, a1, a2, v53, v689, (1i64 as i32));
														v735 = bsl_r(v730, ceq_r(v733, R([vdupq_n_u32(0); 1])), v728);
														v738 = v735;
														break 'b159;
													} else {
														v738 = v728;
														break 'b159;
													}
												}
												'b171: {
													v739 = v738;
													v740 = and_r(v703, v739);
													v741 = bic_r(v703, v740);
													v742 = bic_r(v741, v690);
													v743 = any(&v742);
													if v743 {
														'b176: {
															v745 = ie2797f7f427ed83c(cx, fp.wrapping_add(39424), v742, a0, a1, a2, v53, a6, v689, v529, v502, a4, a5, v691);
															v746 = bsl_r(v742, v745, v691);
															if a3 {
																v756 = bsl_r(v742, cgt_r(v746, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																v759 = v756;
																break 'b176;
															} else {
																v759 = splat(if a3 { u32::MAX } else { 0 });
																break 'b176;
															}
														}
														v760 = v759;
														v761 = and_r(v742, v760);
														v762 = bsl_r(v761, v746, v692);
														v763 = orr_r(v690, v761);
														(v749, v750, v751) = (v763, v746, v762);
														break 'b171;
													} else {
														(v749, v750, v751) = (v690, v691, v692);
														break 'b171;
													}
												}
												v752 = bic_r(v703, v749);
												v753 = any(&v752);
												if v753 {
													v765 = add_r(v689, splat(1u32 as u32));
													(v688, v689, v690, v691, v692) = (v752, v765, v749, v750, v751);
													continue 'l99;
												} else {
													(v695, v696, v697) = (v749, v750, v751);
													break 'b119;
												}
											} else {
												(v695, v696, v697) = (v690, v691, v692);
												break 'b119;
											}
										} else {
											(v695, v696, v697) = (v690, v691, v692);
											break 'b119;
										}
									}
									v698 = bic_r(v565, v695);
									v699 = any(&v698);
									if v699 {
										v770 = orr_r(v503, ceq_r(v532, R([vdupq_n_u32(0); 1])));
										v771 = and_r(v698, v770);
										v772 = bsl_r(v771, v696, v697);
										v773 = orr_r(v695, v771);
										v774 = bic_r(v698, v773);
										v775 = any(&v774);
										if v775 {
											(v780, v781) = (v774, v502);
											'l143: loop {
												'b158: {
													v782 = any(&v780);
													if v782 {
														v789 = cne_r(v781, splat(4294967295u32 as u32));
														v792 = and_r(v789, cne_r(v781, v495));
														v793 = and_r(v780, v792);
														v794 = any(&v793);
														if v794 {
															'b166: {
																v797 = fla((fp as u64).wrapping_add(14336), 80);
																v798 = (l64(a0)[first(&v793) & 15] as u64);
																v800 = eq64(a0, splat64(v798 as u64));
																v801 = bic_r(v793, v800);
																v802 = any(&v801);
																if v802 {
																	v805 = (fp as u64).wrapping_add(14336);
																	v806 = (fp as u64).wrapping_add(48128);
																	i23d9d4a003f669ea(cx, fp.wrapping_add(39424), v793, a0, v781, v805.wrapping_sub(v806));
																	break 'b166;
																} else {
																	v810 = (fp as u64).wrapping_add(14336);
																	v811 = (fp as u64).wrapping_add(48128);
																	i66d9b3ba0075fbd4(cx, fp.wrapping_add(39424), v793, v798, v781, v810.wrapping_sub(v811));
																	break 'b166;
																}
															}
															v816 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v817 = bsl_r(v793, v816, v781);
															v818 = bic_r(v793, v773);
															(v780, v781) = (v818, v817);
															continue 'l143;
														} else {
															break 'b158;
														}
													} else {
														break 'b158;
													}
												}
												'b168: {
													v785 = ceq_r(v781, v495);
													v786 = and_r(v774, v785);
													v787 = any(&v786);
													if v787 {
														v820 = bsl_r(v786, v502, v781);
														(v829, v830, v831, v832, v833, v834) = (v786, v820, splat(v18 as u32), v773, v696, v772);
														'l167: loop {
															'b181: {
																v835 = any(&v829);
																if v835 {
																	v842 = cne_r(v830, v495);
																	v843 = and_r(v829, v842);
																	v844 = any(&v843);
																	if v844 {
																		'b187: {
																			v847 = fla((fp as u64).wrapping_add(14336), 80);
																			v848 = fla((fp as u64).wrapping_add(16896), 80);
																			v849 = (l64(a0)[first(&v843) & 15] as u64);
																			v851 = eq64(a0, splat64(v849 as u64));
																			v852 = bic_r(v843, v851);
																			v853 = any(&v852);
																			if v853 {
																				v856 = (fp as u64).wrapping_add(16896);
																				v857 = (fp as u64).wrapping_add(48128);
																				i23d9d4a003f669ea(cx, fp.wrapping_add(39424), v843, a0, v830, v856.wrapping_sub(v857));
																				break 'b187;
																			} else {
																				v861 = (fp as u64).wrapping_add(16896);
																				v862 = (fp as u64).wrapping_add(48128);
																				i66d9b3ba0075fbd4(cx, fp.wrapping_add(39424), v843, v849, v830, v861.wrapping_sub(v862));
																				break 'b187;
																			}
																		}
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v843, 80);
																		v868 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v869 = bsl_r(v843, v868, v831);
																		v870 = i317a612b8e3ead77(cx, fp.wrapping_add(39424), v843, v847);
																		(v872, v873, v874, v875, v876) = (v843, 0u32, v832, v833, v834);
																		'l191: loop {
																			'b199: {
																				v877 = any(&v872);
																				if v877 {
																					v886 = clt_r(splat(v873 as u32), v870);
																					v887 = and_r(v872, v886);
																					v888 = any(&v887);
																					if v888 {
																						'b205: {
																							v892 = ne64(v652, splat64(0u64 as u64));
																							v893 = and_r(v887, v892);
																							v894 = any(&v893);
																							if v894 {
																								{ let mut b = bits(&v893); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																								break 'b205;
																							} else {
																								break 'b205;
																							}
																						}
																						'b211: {
																							v901 = i5f8d55f0c75e63bf(cx, fp.wrapping_add(39424), v887, a0, v847, splat(v873 as u32));
																							v902 = ceq_r(v901, splat(4294967295u32 as u32));
																							v904 = orr_r(v902, cge_r(v901, v517));
																							v905 = v904;
																							v906 = bic_r(v887, v905);
																							v907 = any(&v906);
																							if v907 {
																								v909 = i0429adf2657bc7c1(cx, fp.wrapping_add(39424), v906, a0, v869, v901);
																								v911 = bsl_r(v906, ceq_r(v909, R([vdupq_n_u32(0); 1])), v904);
																								v914 = v911;
																								break 'b211;
																							} else {
																								v914 = v904;
																								break 'b211;
																							}
																						}
																						'b217: {
																							v915 = v914;
																							v916 = bic_r(v887, v915);
																							v917 = any(&v916);
																							if v917 {
																								v919 = ic9c863c4601e0f39(cx, fp.wrapping_add(39424), v916, a0, a1, a2, v53, v495, v901, v67);
																								v921 = bsl_r(v916, ceq_r(v919, R([vdupq_n_u32(0); 1])), v914);
																								v924 = v921;
																								break 'b217;
																							} else {
																								v924 = v914;
																								break 'b217;
																							}
																						}
																						'b225: {
																							v925 = v924;
																							v926 = bic_r(v887, v925);
																							v927 = any(&v926);
																							if v927 {
																								v929 = i5da8b25900297753(cx, fp.wrapping_add(39424), v926, a0, a1, a2, v53, v901, (-1i64 as i32));
																								v931 = bsl_r(v926, ceq_r(v929, R([vdupq_n_u32(0); 1])), v924);
																								v934 = v931;
																								break 'b225;
																							} else {
																								v934 = v924;
																								break 'b225;
																							}
																						}
																						'b233: {
																							v935 = v934;
																							v936 = and_r(v887, v935);
																							v937 = bic_r(v887, v936);
																							v938 = bic_r(v937, v874);
																							v939 = any(&v938);
																							if v939 {
																								'b234: {
																									v941 = ie2797f7f427ed83c(cx, fp.wrapping_add(39424), v938, a0, a1, a2, v53, a6, v901, v531, v495, a4, a5, v875);
																									v942 = bsl_r(v938, v941, v875);
																									if a3 {
																										v952 = bsl_r(v938, cgt_r(v942, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																										v955 = v952;
																										break 'b234;
																									} else {
																										v955 = splat(if a3 { u32::MAX } else { 0 });
																										break 'b234;
																									}
																								}
																								v956 = v955;
																								v957 = and_r(v938, v956);
																								v958 = bsl_r(v957, v942, v876);
																								v959 = orr_r(v874, v957);
																								(v945, v946, v947) = (v959, v942, v958);
																								break 'b233;
																							} else {
																								(v945, v946, v947) = (v874, v875, v876);
																								break 'b233;
																							}
																						}
																						v948 = bic_r(v887, v945);
																						v949 = any(&v948);
																						if v949 {
																							v961 = v873.wrapping_add(1u32);
																							(v872, v873, v874, v875, v876) = (v948, v961, v945, v946, v947);
																							continue 'l191;
																						} else {
																							(v879, v880, v881) = (v945, v946, v947);
																							break 'b199;
																						}
																					} else {
																						(v879, v880, v881) = (v874, v875, v876);
																						break 'b199;
																					}
																				} else {
																					(v879, v880, v881) = (v874, v875, v876);
																					break 'b199;
																				}
																			}
																			v882 = bic_r(v843, v879);
																			v883 = bsl_r(v882, v869, v830);
																			(v829, v830, v831, v832, v833, v834) = (v882, v883, v869, v879, v880, v881);
																			continue 'l167;
																		}
																	} else {
																		break 'b181;
																	}
																} else {
																	break 'b181;
																}
															}
															v837 = bic_r(v786, v832);
															v838 = bsl_r(v837, v833, v834);
															v839 = orr_r(v832, v837);
															(v823, v824, v825) = (v839, v833, v838);
															break 'b168;
														}
													} else {
														(v823, v824, v825) = (v773, v696, v772);
														break 'b168;
													}
												}
												v826 = bic_r(v774, v823);
												v827 = any(&v826);
												if v827 {
													(v966, v967, v968, v969, v970) = (v826, 0u32, v823, v824, v825);
													'l182: loop {
														'b190: {
															v971 = any(&v966);
															if v971 {
																v980 = clt_r(splat(v967 as u32), v517);
																v981 = and_r(v966, v980);
																v982 = any(&v981);
																if v982 {
																	'b196: {
																		v986 = ne64(v652, splat64(0u64 as u64));
																		v987 = and_r(v981, v986);
																		v988 = any(&v987);
																		if v988 {
																			{ let mut b = bits(&v987); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b196;
																		} else {
																			break 'b196;
																		}
																	}
																	'b204: {
																		v995 = i0429adf2657bc7c1(cx, fp.wrapping_add(39424), v981, a0, v495, splat(v967 as u32));
																		v996 = ceq_r(v995, R([vdupq_n_u32(0); 1]));
																		v997 = v996;
																		v998 = bic_r(v981, v997);
																		v999 = any(&v998);
																		if v999 {
																			v1001 = i0429adf2657bc7c1(cx, fp.wrapping_add(39424), v998, a0, v502, splat(v967 as u32));
																			v1002 = bsl_r(v998, v1001, v996);
																			v1005 = v1002;
																			break 'b204;
																		} else {
																			v1005 = v996;
																			break 'b204;
																		}
																	}
																	'b210: {
																		v1006 = v1005;
																		v1007 = bic_r(v981, v1006);
																		v1008 = any(&v1007);
																		if v1008 {
																			v1010 = ic9c863c4601e0f39(cx, fp.wrapping_add(39424), v1007, a0, a1, a2, v53, v495, splat(v967 as u32), v67);
																			v1012 = bsl_r(v1007, ceq_r(v1010, R([vdupq_n_u32(0); 1])), v1005);
																			v1015 = v1012;
																			break 'b210;
																		} else {
																			v1015 = v1005;
																			break 'b210;
																		}
																	}
																	'b216: {
																		v1016 = v1015;
																		v1017 = bic_r(v981, v1016);
																		v1018 = any(&v1017);
																		if v1018 {
																			v1020 = i5da8b25900297753(cx, fp.wrapping_add(39424), v1017, a0, a1, a2, v53, splat(v967 as u32), (-1i64 as i32));
																			v1022 = bsl_r(v1017, ceq_r(v1020, R([vdupq_n_u32(0); 1])), v1015);
																			v1025 = v1022;
																			break 'b216;
																		} else {
																			v1025 = v1015;
																			break 'b216;
																		}
																	}
																	'b224: {
																		v1026 = v1025;
																		v1027 = and_r(v981, v1026);
																		v1028 = bic_r(v981, v1027);
																		v1029 = bic_r(v1028, v968);
																		v1030 = any(&v1029);
																		if v1030 {
																			'b226: {
																				v1032 = ie2797f7f427ed83c(cx, fp.wrapping_add(39424), v1029, a0, a1, a2, v53, a6, splat(v967 as u32), v531, v495, a4, a5, v969);
																				v1033 = bsl_r(v1029, v1032, v969);
																				if a3 {
																					v1043 = bsl_r(v1029, cgt_r(v1033, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																					v1046 = v1043;
																					break 'b226;
																				} else {
																					v1046 = splat(if a3 { u32::MAX } else { 0 });
																					break 'b226;
																				}
																			}
																			v1047 = v1046;
																			v1048 = and_r(v1029, v1047);
																			v1049 = bsl_r(v1048, v1033, v970);
																			v1050 = orr_r(v968, v1048);
																			(v1036, v1037, v1038) = (v1050, v1033, v1049);
																			break 'b224;
																		} else {
																			(v1036, v1037, v1038) = (v968, v969, v970);
																			break 'b224;
																		}
																	}
																	v1039 = bic_r(v981, v1036);
																	v1040 = any(&v1039);
																	if v1040 {
																		v1052 = v967.wrapping_add(1u32);
																		(v966, v967, v968, v969, v970) = (v1039, v1052, v1036, v1037, v1038);
																		continue 'l182;
																	} else {
																		(v973, v974, v975) = (v1036, v1037, v1038);
																		break 'b190;
																	}
																} else {
																	(v973, v974, v975) = (v968, v969, v970);
																	break 'b190;
																}
															} else {
																(v973, v974, v975) = (v968, v969, v970);
																break 'b190;
															}
														}
														v976 = bic_r(v826, v973);
														v977 = bsl_r(v976, v974, v975);
														v57 = v977;
														break 'b5;
													}
												} else {
													v57 = v825;
													break 'b5;
												}
											}
										} else {
											v57 = v772;
											break 'b5;
										}
									} else {
										v57 = v697;
										break 'b5;
									}
								}
							} else {
								v57 = v564;
								break 'b5;
							}
						} else {
							v57 = v482;
							break 'b5;
						}
					} else {
						v57 = v386;
						break 'b5;
					}
				} else {
					v57 = v116;
					break 'b5;
				}
			} else {
				v57 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v55 = i7d343e2404df841b(cx, fp.wrapping_add(0), v3, v34, a1, a2, a3, v38, a5, a6);
			v57 = v55;
			break 'b5;
		}
	}
	return v57;
}

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f8d55f0c75e63bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v132: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v134: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v161: u32;
	let mut v164: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 15] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32_o(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i4d7a9cd66337cffc(cx, fp.wrapping_add(35840), v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = i6e5562f3d047e8fb(cx, fp.wrapping_add(34304), v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = i3a3ab2160ca445c0(cx, fp.wrapping_add(34304), v60, v64, a2);
						v67 = bsl_r(v60, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla((fp as u64).wrapping_add(8448), 384);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla((fp as u64).wrapping_add(20736), 384);
						v85 = (l64(a0)[first(&v75) & 15] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75) & 15] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							v97 = (fp as u64).wrapping_add(20736);
							v98 = (fp as u64).wrapping_add(53760);
							i9616e933c5f3febd(cx, fp.wrapping_add(34304), v75, a0, v80, v81, a2, v83, v97.wrapping_sub(v98));
							break 'b16;
						} else {
							v102 = (fp as u64).wrapping_add(20736);
							v103 = (fp as u64).wrapping_add(53760);
							id23e464d3d59c09e(cx, fp.wrapping_add(34304), v75, v85, v80, v89, a2, v83, v102.wrapping_sub(v103));
							break 'b16;
						}
					}
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(20736), &v75, 384);
					v108 = id8de6f534f9a2dfd(cx, fp.wrapping_add(34304), v75, v78);
					(v110, v111, v112, v113) = (v75, v108, v74, v73);
					'l17: loop {
						'b22: {
							v114 = any(&v110);
							if v114 {
								v122 = cne_r(v111, splat(4294967295u32 as u32));
								v123 = and_r(v110, v122);
								v124 = any(&v123);
								if v124 {
									(v129, v130, v131) = (v123, 0u32, splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v132 = any(&v129);
											if v132 {
												v143 = lda_u32(v82, v129);
												v146 = and_r(clt_r(splat(v130 as u32), v143), v131);
												v147 = and_r(v129, v146);
												v148 = any(&v147);
												if v148 {
													v152 = i005962bb8fe9c4a7(cx, fp.wrapping_add(34304), v147, add64(v78, splat64(184u64 as u64)), v111, splat(v130 as u32));
													v153 = lda_u64(a1, v147);
													v154 = ia3d6463adae6f619(cx, fp.wrapping_add(34304), v147, v153, a2, splat(v130 as u32));
													v156 = bsl_r(v147, eq64(v152, v154), v131);
													v157 = bic_r(v147, v112);
													v158 = any(&v157);
													if v158 {
														v161 = v130.wrapping_add(1u32);
														(v129, v130, v131) = (v157, v161, v156);
														continue 'l23;
													} else {
														v134 = v156;
														break 'b28;
													}
												} else {
													v134 = v131;
													break 'b28;
												}
											} else {
												v134 = v131;
												break 'b28;
											}
										}
										v135 = bic_r(v123, v112);
										v136 = v134;
										v137 = and_r(v135, v136);
										v138 = bsl_r(v137, v111, v113);
										v139 = orr_r(v112, v137);
										v140 = bic_r(v123, v139);
										v141 = any(&v140);
										if v141 {
											v164 = id8de6f534f9a2dfd(cx, fp.wrapping_add(34304), v140, v78);
											(v110, v111, v112, v113) = (v140, v164, v139, v138);
											continue 'l17;
										} else {
											(v116, v117) = (v139, v138);
											break 'b22;
										}
									}
								} else {
									(v116, v117) = (v112, v113);
									break 'b22;
								}
							} else {
								(v116, v117) = (v112, v113);
								break 'b22;
							}
						}
						v118 = bic_r(v75, v116);
						v119 = bsl_r(v118, splat(4294967295u32 as u32), v117);
						v38 = v119;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = i4dd457023015be71(cx, fp.wrapping_add(0), v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `sk_add_shared`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f9d6d4cfb3a9407(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v10: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v38: R<1>;
	let mut v40: u64;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: u64;
	let mut v71: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v93: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: i64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v95: i64;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	v10 = k;
	v26 = a1;
	v27 = i2c64bfe8a08053a5(cx, fp.wrapping_add(3072), v10, 0u64, 0u32, v26);
	v29 = lo::<1, 2>(shr64(v27, (56u64 as u32) % 64));
	v31 = orr_r(shl64(v27, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v33, v34, v35) = (v10, v31, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v60 = eq64(and_r(v34, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v61 = and_r(v33, v60);
				v62 = any(&v61);
				if v62 {
					v66 = bsl_w(v61, shl64(v34, (1u64 as u32) % 64), v34);
					v68 = bsl_r(v61, add_r(v35, splat(1u32 as u32)), v35);
					(v33, v34, v35) = (v61, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = add_r(v35, splat(1u32 as u32));
			i207612ea0dc18945(cx, fp.wrapping_add(2048), v10, a0, v29, v38);
			v40 = a0.wrapping_add(336u64);
			v43 = lo::<1, 2>(and_r(shr64(v27, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v46 = add64(splat64(v40 as u64), mul64(cat_w(v43, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v49 = eq64(and_r(v27, splat64(1u64 as u64)), splat64(0u64 as u64));
			v50 = bic_r(v10, v49);
			{ let mut b = bits(&v10); if b != 0 { let _ix = words1(v43); let _ab: u64 = 0u64.wrapping_add((v40 as u64)); let xs = words1(bsl_r(v50, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			v55 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v55 == 3u64)) {
				v71 = a0.wrapping_add(51536u64);
				v72 = mul_r(v29, splat(32u32 as u32));
				v74 = clt_r(v38, splat(32u32 as u32));
				v75 = bic_r(v10, v74);
				v78 = sub_r(add_r(v72, bsl_r(v75, splat(32u32 as u32), v38)), splat(1u32 as u32));
				{ let mut b = bits(&v10); if b != 0 { let _ix = words1(v78); let _ab: u64 = 0u64.wrapping_add((v71 as u64)); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				v93 = splat64(0u64 as u64);
				break 'b9;
			} else {
				'b12: {
					v84 = a0.wrapping_add(2384u64);
					v85 = a0.wrapping_add(24u64);
					v86 = (((v85 as u64)) as *const i64).read_unaligned();
					v88 = lt64s(a1, splat64(v86 as u64));
					v89 = and_r(v10, v88);
					v90 = bic_r(v10, v89);
					v91 = any(&v90);
					if v91 {
						v95 = (((v85 as u64)) as *const i64).read_unaligned();
						v97 = sub64(v26, splat64(((v95 as u64)) as u64));
						v99 = lt64(v97, splat64(4096u64 as u64));
						v100 = bic_r(v90, v99);
						v103 = bsl_r(v90, bsl_r(v100, splat(4294967295u32 as u32), (lo::<1, 2>(v97))), splat(4294967295u32 as u32));
						v106 = v103;
						break 'b12;
					} else {
						v106 = splat(4294967295u32 as u32);
						break 'b12;
					}
				}
				v110 = { let mut b = bits(&v10); let mut o = [0; 16]; if b != 0 { let _ix = words1(v106); let _ab: u64 = 0u64.wrapping_add((v84 as u64)); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v113 = add64(mul64(splat64(2u64 as u64), cat_w(v110, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64));
				v93 = v113;
				break 'b9;
			}
		}
		return v93;
	}
}

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f9de38883d99901(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `wave_map_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fa51a38b64b3bcc(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i3e42e1ba53531a66(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fb84657692e8726(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v38: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v39: u32;
	let mut v61: R<1>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(15));
		v11 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-4)) }]);
		v12 = a2.checked_div(16u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(v17 as u32), v11, v20); for r in 0..1 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v51 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v44.0[r]) }]);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v54.0[r]) }]);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(16u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words1(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fc2077a63920129(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(80896);
	i9698089b3dd3cd53(cx, fp.wrapping_add(64000), v7, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v7) & 15] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = iaa5f307f01ec3341(cx, fp.wrapping_add(64000), v7, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = id1ba8af78dbc54b1(cx, fp.wrapping_add(64000), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v7, v104);
			v106 = bic_r(v7, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = fla((fp as u64).wrapping_add(19968), 216);
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(83968);
					i8c83ba5cc216652d(cx, fp.wrapping_add(64000), v106, v56, v71, v74, false, v110.wrapping_sub(v111));
					v115 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = v71.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = i69bb0c54529c180e(cx, fp.wrapping_add(64000), v106, v56, v119);
					v121 = fla((fp as u64).wrapping_add(33792), 64);
					v122 = (fp as u64).wrapping_add(33792);
					v123 = (fp as u64).wrapping_add(67072);
					i9544cc2ab58bbe17(cx, fp.wrapping_add(64000), v106, v120, v117, v122.wrapping_sub(v123));
					v127 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v128 = (((v118 as u64)) as *const u32).read_unaligned();
					v129 = i69bb0c54529c180e(cx, fp.wrapping_add(64000), v106, v56, v128);
					v131 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v132 = i69bb0c54529c180e(cx, fp.wrapping_add(64000), v106, v56, v131);
					v133 = fla((fp as u64).wrapping_add(64000), 64);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v135 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v137 = lda_u32_o(add64(v135, splat64(4u64 as u64)), v106);
					v138 = fla((fp as u64).wrapping_add(38144), 104);
					v139 = (fp as u64).wrapping_add(38144);
					v140 = (fp as u64).wrapping_add(77824);
					i1ddf26122bc9f811(cx, fp.wrapping_add(64000), v106, splat64(v132 as u64), v109, v137, v139.wrapping_sub(v140));
					v144 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v146 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v148 = lda_u32_o(add64(v127, splat64(36u64 as u64)), v106);
					v150 = cne_r(v148, splat(0u32 as u32));
					v151 = bic_r(v106, v150);
					v152 = bsl_r(v151, v144, v146);
					v153 = fla((fp as u64).wrapping_add(45056), 288);
					v154 = (fp as u64).wrapping_add(45056);
					v155 = (fp as u64).wrapping_add(89088);
					i04d4f0e12fefb54e(cx, fp.wrapping_add(64000), v106, v109, splat64(v129 as u64), v154.wrapping_sub(v155));
					v159 = ld_u32(((fp as u64).wrapping_add(45056).wrapping_add(0u64)) as *const u8, iota(0), 288);
					v161 = ld_u32(((fp as u64).wrapping_add(45056).wrapping_add(32u64)) as *const u8, iota(0), 288);
					v162 = ibb2f0313eb76785b(cx, fp.wrapping_add(64000), v106, v115);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v164 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v166 = lda_u32_o(add64(v164, splat64(4u64 as u64)), v106);
					v169 = clt_r(v97, mul_r(v162, v166));
					v170 = and_r(v106, v169);
					v171 = any(&v170);
					if v171 {
						i2cf78cfba40a4bea(cx, fp.wrapping_add(64000), v170, v109, splat64(v129 as u64), v153, v97);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v178 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v180 = lda_u32_o(add64(v178, splat64(0u64 as u64)), v106);
					v182 = clt_r(v97, v180);
					v183 = and_r(v106, v182);
					v184 = any(&v183);
					if v184 {
						i676b2aadcef72d5e(cx, fp.wrapping_add(64000), v183, v109, v121, splat64(v129 as u64), v97);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v192 = clt_r(v97, mul_r(v159, add_r(v161, splat(1u32 as u32))));
				v193 = and_r(v106, v192);
				v194 = any(&v193);
				if v194 {
					i2d8b69efd42fa9b6(cx, fp.wrapping_add(64000), v193, splat64(v129 as u64), v138, v153, v152, v97);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fddcba42ee3ff5f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v156: R<2>;
	let mut v295: u64;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v252: R<2>;
	let mut v296: u64;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v292: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v32 = i1ac2e954981bc8ac(cx, fp.wrapping_add(4096), v1, a0, a2);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = i9e9414551da18eb3(cx, fp.wrapping_add(4096), v34, a0, a1, a2, a3);
			(v40, v41) = (v34, v37);
			break 'b3;
		} else {
			(v40, v41) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v42 = bic_r(v1, v40);
		v43 = any(&v42);
		if v43 {
			'b9: {
				v45 = i85e9a0bd5e987a67(cx, fp.wrapping_add(5120), v42, a0, a2);
				v48 = cne_r(and_r(v45, splat(65535u32 as u32)), splat(21u32 as u32));
				v49 = and_r(v42, v48);
				v50 = any(&v49);
				if v50 {
					sta_u32(a3, v49, a2);
					v56 = bsl_r(v49, splat(4u32 as u32), v41);
					v57 = orr_r(v40, v49);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v40, v41);
					break 'b9;
				}
			}
			v62 = bic_r(v42, v60);
			v63 = any(&v62);
			if v63 {
				v65 = add64(a0, splat64(8u64 as u64));
				v66 = lda_u64(v65, v62);
				v67 = add64(a0, splat64(40u64 as u64));
				v68 = lda_u64(v65, v62);
				v69 = i8b7cf272034ab130(cx, fp.wrapping_add(5120), v62, v66, v67, v68, a2);
				(v72, v73, v74, v75) = (v62, v69, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v76 = any(&v72);
						if v76 {
							v86 = cne_r(v73, splat(4294967295u32 as u32));
							v87 = and_r(v72, v86);
							v88 = any(&v87);
							if v88 {
								v91 = i85e9a0bd5e987a67(cx, fp.wrapping_add(5120), v87, a0, v73);
								v96 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v97 = and_r(v87, v96);
								v99 = ceq_r(v74, splat(0u32 as u32));
								v100 = bic_r(v97, v99);
								v102 = bsl_r(v97, bsl_r(v100, v75, v73), v75);
								v104 = bsl_r(v97, add_r(v74, splat(1u32 as u32)), v74);
								v105 = bic_r(v87, v60);
								v106 = any(&v105);
								if v106 {
									v109 = i47f8ed65b463d23b(cx, fp.wrapping_add(4096), v105, a0, a2, v73);
									(v72, v73, v74, v75) = (v105, v109, v104, v102);
									continue 'l12;
								} else {
									(v78, v79) = (v104, v102);
									break 'b17;
								}
							} else {
								(v78, v79) = (v74, v75);
								break 'b17;
							}
						} else {
							(v78, v79) = (v74, v75);
							break 'b17;
						}
					}
					'b22: {
						v81 = cne_r(v78, splat(1u32 as u32));
						v82 = and_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							sta_u32(a3, v82, a2);
							v113 = bsl_r(v82, splat(5u32 as u32), v61);
							v114 = orr_r(v60, v82);
							(v117, v118) = (v114, v113);
							break 'b22;
						} else {
							(v117, v118) = (v60, v61);
							break 'b22;
						}
					}
					v119 = bic_r(v62, v117);
					v120 = any(&v119);
					if v120 {
						'b27: {
							v122 = ifb3f1259da413bc9(cx, fp.wrapping_add(4096), v119, a0, v79, 29u32);
							v124 = cne_r(v122, splat(4294967295u32 as u32));
							v125 = and_r(v119, v124);
							v126 = any(&v125);
							if v126 {
								sta_u32(a3, v125, v79);
								v130 = bsl_r(v125, splat(6u32 as u32), v118);
								v131 = orr_r(v117, v125);
								(v134, v135) = (v131, v130);
								break 'b27;
							} else {
								(v134, v135) = (v117, v118);
								break 'b27;
							}
						}
						v136 = bic_r(v119, v134);
						v137 = any(&v136);
						if v137 {
							'b32: {
								v139 = ifb3f1259da413bc9(cx, fp.wrapping_add(4096), v136, a0, a2, 28u32);
								v141 = cne_r(v139, splat(4294967295u32 as u32));
								v142 = and_r(v136, v141);
								v143 = any(&v142);
								if v143 {
									sta_u32(a3, v142, a2);
									v147 = bsl_r(v142, splat(7u32 as u32), v135);
									v148 = orr_r(v134, v142);
									(v151, v152) = (v148, v147);
									break 'b32;
								} else {
									(v151, v152) = (v134, v135);
									break 'b32;
								}
							}
							v153 = bic_r(v136, v151);
							v154 = any(&v153);
							if v154 {
								v156 = fla((fp as u64).wrapping_add(1792), 4);
								v295 = (fp as u64).wrapping_add(1792);
								v157 = i94358eeb42714e9a(cx, fp.wrapping_add(4096), v153, a0, v79, v295, a3);
								v159 = cne_r(v157, splat(4294967295u32 as u32));
								v160 = and_r(v153, v159);
								v161 = bsl_r(v160, v157, v152);
								v162 = orr_r(v151, v160);
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									'b39: {
										v168 = lda_u64(add64(a0, splat64(184u64 as u64)), v163);
										v169 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v170 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										i242ebc51fdc6d59d(cx, fp.wrapping_add(4096), v163, a1, 0u32, v168, v169, v170, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v172 = ifb3f1259da413bc9(cx, fp.wrapping_add(4096), v163, a0, v79, 30u32);
										v174 = cne_r(v172, splat(4294967295u32 as u32));
										v175 = and_r(v163, v174);
										v176 = any(&v175);
										if v176 {
											v179 = i350ce3afef14b82a(cx, fp.wrapping_add(4096), v175, a0, a1, a2, splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v172, a3);
											v181 = cne_r(v179, splat(4294967295u32 as u32));
											v182 = and_r(v175, v181);
											v183 = bsl_r(v182, v179, v161);
											v184 = orr_r(v162, v182);
											(v187, v188) = (v184, v183);
											break 'b39;
										} else {
											(v187, v188) = (v162, v161);
											break 'b39;
										}
									}
									v189 = bic_r(v163, v187);
									v190 = any(&v189);
									if v190 {
										v192 = ifb3f1259da413bc9(cx, fp.wrapping_add(4096), v189, a0, a2, 27u32);
										v194 = ceq_r(v192, splat(4294967295u32 as u32));
										v195 = and_r(v189, v194);
										v196 = bsl_r(v195, splat(4294967295u32 as u32), v188);
										v197 = orr_r(v187, v195);
										v198 = bic_r(v189, v197);
										v199 = any(&v198);
										if v199 {
											'b46: {
												v202 = i85e9a0bd5e987a67(cx, fp.wrapping_add(5120), v198, a0, v192);
												v205 = cne_r(and_r(v202, splat(65535u32 as u32)), splat(23u32 as u32));
												v206 = and_r(v198, v205);
												v207 = any(&v206);
												if v207 {
													sta_u32(a3, v206, v192);
													v211 = bsl_r(v206, splat(8u32 as u32), v196);
													v212 = orr_r(v197, v206);
													(v215, v216) = (v212, v211);
													break 'b46;
												} else {
													(v215, v216) = (v197, v196);
													break 'b46;
												}
											}
											v217 = bic_r(v198, v215);
											v218 = any(&v217);
											if v218 {
												v220 = lda_u64(v65, v217);
												v221 = lda_u64(v65, v217);
												v222 = i8b7cf272034ab130(cx, fp.wrapping_add(5120), v217, v220, v67, v221, v192);
												(v225, v226, v227, v228, v229) = (v217, v222, v215, splat((0i64 as i32) as u32), v216);
												'l49: loop {
													'b54: {
														v230 = any(&v225);
														if v230 {
															v238 = cne_r(v226, splat(4294967295u32 as u32));
															v239 = and_r(v225, v238);
															v240 = any(&v239);
															if v240 {
																'b59: {
																	v243 = i1787e2cc03b79865(cx, fp.wrapping_add(4096), v239, a0, v226);
																	v245 = ceq_r(v243, R([vdupq_n_u32(0); 1]));
																	v246 = and_r(v239, v245);
																	v247 = bic_r(v239, v246);
																	v248 = bic_r(v247, v227);
																	v249 = any(&v248);
																	if v249 {
																		v252 = fla((fp as u64).wrapping_add(3072), 4);
																		v296 = (fp as u64).wrapping_add(3072);
																		v253 = if6008cc6d2ea9e71(cx, fp.wrapping_add(4096), v248, a0, a1, a2, v228, splat((-1i64 as i32) as u32), v226, v296, a3);
																		v255 = cne_r(v253, splat(4294967295u32 as u32));
																		v256 = and_r(v248, v255);
																		v257 = bsl_r(v256, v253, v229);
																		v258 = orr_r(v227, v256);
																		v259 = bic_r(v248, v258);
																		v260 = any(&v259);
																		if v260 {
																			'b64: {
																				v269 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																				v271 = cne_r(v269, splat(4294967295u32 as u32));
																				v272 = and_r(v259, v271);
																				v273 = any(&v272);
																				if v273 {
																					v276 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																					v277 = i97d8ecde9c52e054(cx, fp.wrapping_add(4096), v272, a0, a1, a2, v228, v276, a3);
																					v279 = cne_r(v277, splat(4294967295u32 as u32));
																					v280 = and_r(v272, v279);
																					v281 = bsl_r(v280, v277, v257);
																					v282 = orr_r(v258, v280);
																					(v285, v286) = (v282, v281);
																					break 'b64;
																				} else {
																					(v285, v286) = (v258, v257);
																					break 'b64;
																				}
																			}
																			v287 = bic_r(v259, v246);
																			v288 = bic_r(v287, v285);
																			v290 = bsl_r(v288, add_r(v228, splat((1i64 as i32) as u32)), v228);
																			(v263, v264, v265) = (v285, v290, v286);
																			break 'b59;
																		} else {
																			(v263, v264, v265) = (v258, v228, v257);
																			break 'b59;
																		}
																	} else {
																		(v263, v264, v265) = (v227, v228, v229);
																		break 'b59;
																	}
																}
																v266 = bic_r(v239, v263);
																v267 = any(&v266);
																if v267 {
																	v292 = i47f8ed65b463d23b(cx, fp.wrapping_add(4096), v266, a0, v192, v226);
																	(v225, v226, v227, v228, v229) = (v266, v292, v263, v264, v265);
																	continue 'l49;
																} else {
																	(v232, v233) = (v263, v265);
																	break 'b54;
																}
															} else {
																(v232, v233) = (v227, v229);
																break 'b54;
															}
														} else {
															(v232, v233) = (v227, v229);
															break 'b54;
														}
													}
													v234 = bic_r(v217, v232);
													v235 = bsl_r(v234, splat(4294967295u32 as u32), v233);
													v53 = v235;
													break 'b8;
												}
											} else {
												v53 = v216;
												break 'b8;
											}
										} else {
											v53 = v196;
											break 'b8;
										}
									} else {
										v53 = v188;
										break 'b8;
									}
								} else {
									v53 = v161;
									break 'b8;
								}
							} else {
								v53 = v152;
								break 'b8;
							}
						} else {
							v53 = v135;
							break 'b8;
						}
					} else {
						v53 = v118;
						break 'b8;
					}
				}
			} else {
				v53 = v61;
				break 'b8;
			}
		} else {
			v53 = v41;
			break 'b8;
		}
	}
	return v53;
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ff48cbd4f75713e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v60 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v49) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v103, v51, v114);
					v117 = (((v71.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v119 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v103, v51, ((v117 as u32)));
					i84f24d96b9cbb69e(cx, fp.wrapping_add(20480), v103, v115, v119);
					v121 = (((v113 as u64)) as *const u32).read_unaligned();
					v122 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v103, v51, v121);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v103, v59, v123);
					v126 = (((v124.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v103, v122, v126);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i601a08303b3c7055(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ie7ac43bac6152dbe(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60303d76606823e9(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	if0153cc9aad88ada(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

