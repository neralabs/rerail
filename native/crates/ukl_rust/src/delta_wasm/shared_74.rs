//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifbfcfe308f2eb097(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v307: u64;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v340: R<4>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v349: R<2>;
	let mut v350: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v358: bool;
	let mut v414: R<4>;
	let mut v416: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<4>;
	let mut v422: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v373: u64;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v453: R<4>;
	let mut v455: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v378: R<2>;
	let mut v463: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v193: bool;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v390: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v497: R<4>;
	let mut v498: R<4>;
	let mut v500: R<4>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v511: bool;
	let mut v562: u64;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v411: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v573: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v576: R<4>;
	let mut v578: R<4>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v574: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v232: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v590: bool;
	let mut v244: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v289: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v595: R<2>;
	let mut v596: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v608: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v559: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v617: R<4>;
	let mut v619: R<4>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v684: bool;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v691: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v699: R<4>;
	let mut v701: R<4>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v709: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v641: R<2>;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v724: bool;
	let mut v715: R<2>;
	let mut v716: bool;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v847: R<2>;
	let mut v848: u32;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v736: R<4>;
	let mut v737: R<4>;
	let mut v739: R<4>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v748: R<2>;
	let mut v749: u32;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v852: bool;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v753: bool;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: bool;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v667: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v870: R<2>;
	let mut v771: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v879: R<4>;
	let mut v881: R<4>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v887: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: bool;
	let mut v789: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: bool;
	let mut v794: R<4>;
	let mut v796: R<4>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v802: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: bool;
	let mut v900: R<2>;
	let mut v804: R<2>;
	let mut v806: R<2>;
	let mut v808: R<2>;
	let mut v811: R<2>;
	let mut v905: R<4>;
	let mut v907: R<4>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v913: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v918: R<2>;
	let mut v921: R<2>;
	let mut v816: R<2>;
	let mut v818: R<2>;
	let mut v821: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v926: R<2>;
	let mut v928: R<2>;
	let mut v931: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: bool;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v842: u32;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v952: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = ia3a41aa1ee65f989(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i9587d001327567a9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = i5bc43e45e4327482(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v141, a0, v123);
										v158 = fla((cx.fp as u64).wrapping_add(55296), 80);
										cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b43: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b43;
								} else {
									v178 = v151;
									break 'b43;
								}
							}
							v179 = fla((cx.fp as u64).wrapping_add(12544), 368);
							v180 = fla((cx.fp as u64).wrapping_add(24320), 368);
							i38f63a833508cdd6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, a0, a1, v44, v78);
							v182 = fla((cx.fp as u64).wrapping_add(72192), 368);
							cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v130, 368);
							i71ef35866f9acb46(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, splat64(a0 as u64), v179, v44, v147);
							v186 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v179);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b60: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b79: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b90: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															'b97: {
																v224 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v213, a0, v123, v189);
																v225 = cne_r(v224, splat(4294967295u32 as u32));
																v226 = v225;
																v227 = and_r(v213, v226);
																v228 = any(&v227);
																if v228 {
																	v234 = fla((cx.fp as u64).wrapping_add(43776), 80);
																	i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v227, a0, v224);
																	v236 = fla((cx.fp as u64).wrapping_add(55808), 80);
																	cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v227, 80);
																	v238 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v227, splat64(a0 as u64), v123, v224, v234, v189);
																	v239 = bsl_r(v227, v238, v225);
																	v242 = v239;
																	break 'b97;
																} else {
																	v242 = v225;
																	break 'b97;
																}
															}
															v244 = bsl_r(v213, ceq_r(v242, R([vdupq_n_u32(0); 2])), v211);
															v231 = v244;
															break 'b90;
														} else {
															v231 = v211;
															break 'b90;
														}
													}
													v232 = bsl_r(v207, v231, v116);
													v217 = v232;
													break 'b79;
												} else {
													v217 = v116;
													break 'b79;
												}
											}
											'b100: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v246 = i7ab437447b499da1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v221, a0, a1, v44, v78, v189);
													v248 = ceq_r(v246, R([vdupq_n_u32(0); 2]));
													v249 = and_r(v221, v248);
													v250 = orr_r(v219, v249);
													v251 = bic_r(v221, v250);
													v252 = bic_r(v251, v190);
													v253 = any(&v252);
													if v253 {
														'b113: {
															v262 = cne_r(v147, splat(4294967295u32 as u32));
															v263 = v262;
															v264 = and_r(v252, v263);
															v265 = any(&v264);
															if v265 {
																v268 = i054b442630479323(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v264, a0, v33, v79, v44, v147, v78, v189, v178);
																v270 = bsl_r(v264, ceq_r(v268, R([vdupq_n_u32(0); 2])), v262);
																v273 = v270;
																break 'b113;
															} else {
																v273 = v262;
																break 'b113;
															}
														}
														v274 = v273;
														v275 = and_r(v252, v274);
														v276 = orr_r(v250, v275);
														v277 = bic_r(v252, v276);
														v278 = bic_r(v277, v190);
														v279 = any(&v278);
														if v279 {
															v281 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v278, a0, a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
															v282 = bsl_r(v278, v281, v191);
															if a2 {
																v285 = bsl_r(v278, v281, v192);
																v286 = orr_r(v190, v278);
																(v256, v257, v258) = (v286, v282, v285);
																break 'b100;
															} else {
																(v256, v257, v258) = (v190, v282, v192);
																break 'b100;
															}
														} else {
															(v256, v257, v258) = (v190, v191, v192);
															break 'b100;
														}
													} else {
														(v256, v257, v258) = (v190, v191, v192);
														break 'b100;
													}
												} else {
													(v256, v257, v258) = (v190, v191, v192);
													break 'b100;
												}
											}
											v259 = bic_r(v203, v256);
											v260 = any(&v259);
											if v260 {
												v289 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v259, v179);
												(v188, v189, v190, v191, v192) = (v259, v289, v256, v257, v258);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v256, v257, v258);
												break 'b60;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b60;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b60;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b93: {
										v293 = cne_r(v147, splat(4294967295u32 as u32));
										v294 = and_r(v198, v293);
										v295 = bic_r(v198, v293);
										v296 = any(&v294);
										if v296 {
											v299 = ifc9351790fb06088(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v294, a0, a1, v147, a2, a3, a4, v196);
											v302 = v299;
											break 'b93;
										} else {
											v302 = splat(v14 as u32);
											break 'b93;
										}
									}
									v304 = bsl_r(v198, bsl_r(v295, v196, v302), v197);
									v305 = orr_r(v195, v198);
									(v87, v88, v89) = (v305, v304, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v307 = a0.wrapping_add(208u64);
					v308 = ia7c5ecb452126170(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, v33, v307, v44);
					v310 = cne_r(v308, splat(4294967295u32 as u32));
					v311 = and_r(v90, v310);
					v312 = any(&v311);
					if v312 {
						v315 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v307 as u64); 8], &v311, 56);
						v317 = fla((cx.fp as u64).wrapping_add(37384), 56);
						v318 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v323 = lda_u32(add64(v318, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v308)), R([vdupq_n_u32(0); 2]))), v311);
						v324 = i6dac8d13784095f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v311, v307, v308);
						v326 = cge_r(v323, v324);
						v327 = and_r(v311, v326);
						v328 = bsl_r(v327, splat(0u32 as u32), v88);
						v329 = orr_r(v87, v327);
						v330 = bic_r(v311, v329);
						v331 = any(&v330);
						if v331 {
							v340 = fla((cx.fp as u64).wrapping_add(43008), 56);
							cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), [(v307 as u64); 8], &v330, 56);
							v342 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v343 = fla((cx.fp as u64).wrapping_add(43040), 56);
							v344 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v349 = lda_u32(add64(v342, mul64(cat_w(add_r(v344, v308), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v330);
							v350 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v330, a0, v349);
							(v353, v354, v355, v356, v357) = (v330, v323, v329, v89, v328);
							'l26: loop {
								'b40: {
									v358 = any(&v353);
									if v358 {
										v368 = clt_r(v354, v324);
										v369 = and_r(v353, v368);
										v370 = any(&v369);
										if v370 {
											'b48: {
												v373 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v369, a0);
												if ((v373 != 0u64)) {
													{ let b = bits(&v369); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v373.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b63: {
												v381 = i8715f7e0dc0b896d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v369, splat64(a0 as u64), a1, v350, v354);
												v383 = ceq_r(v381, R([vdupq_n_u32(0); 2]));
												v384 = and_r(v369, v383);
												v385 = bic_r(v369, v384);
												v386 = bic_r(v385, v355);
												v387 = any(&v386);
												if v387 {
													v390 = lda_u64(add64(v350, splat64(600u64 as u64)), v386);
													v396 = lda_u32(add64(v350, add64(v390, cat_w(mul_r(splat(4u32 as u32), v354), R([vdupq_n_u32(0); 2])))), v386);
													v397 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v386, a0, a1, v354, v396, a3, a4, v356);
													v398 = bsl_r(v386, v397, v356);
													if a2 {
														v407 = bsl_r(v386, v397, v357);
														v408 = orr_r(v355, v386);
														(v401, v402, v403) = (v408, v398, v407);
														break 'b63;
													} else {
														(v401, v402, v403) = (v355, v398, v357);
														break 'b63;
													}
												} else {
													(v401, v402, v403) = (v355, v356, v357);
													break 'b63;
												}
											}
											v404 = bic_r(v369, v401);
											v405 = any(&v404);
											if v405 {
												v411 = add_r(v354, splat(1u32 as u32));
												(v353, v354, v355, v356, v357) = (v404, v411, v401, v402, v403);
												continue 'l26;
											} else {
												(v360, v361, v362) = (v401, v402, v403);
												break 'b40;
											}
										} else {
											(v360, v361, v362) = (v355, v356, v357);
											break 'b40;
										}
									} else {
										(v360, v361, v362) = (v355, v356, v357);
										break 'b40;
									}
								}
								v363 = bic_r(v330, v360);
								v364 = bsl_r(v363, v361, v362);
								v365 = orr_r(v360, v363);
								(v334, v335, v336) = (v365, v364, v361);
								break 'b23;
							}
						} else {
							(v334, v335, v336) = (v329, v328, v89);
							break 'b23;
						}
					} else {
						(v334, v335, v336) = (v87, v88, v89);
						break 'b23;
					}
				}
				v337 = bic_r(v90, v334);
				v338 = any(&v337);
				if v338 {
					v414 = fla((cx.fp as u64).wrapping_add(37376), 56);
					cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v307 as u64); 8], &v337, 56);
					v416 = fla((cx.fp as u64).wrapping_add(37416), 56);
					v417 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v418 = cle_r(v417, splat(1u32 as u32));
					v419 = v418;
					v420 = bic_r(v337, v419);
					v421 = fla((cx.fp as u64).wrapping_add(37420), 56);
					v422 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v426 = ceq_r(orr_r(v418, ceq_r(v422, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v427 = and_r(v337, v426);
					v428 = bsl_r(v427, splat(0u32 as u32), v335);
					v429 = orr_r(v334, v427);
					v430 = bic_r(v337, v429);
					v431 = any(&v430);
					if v431 {
						'b46: {
							v434 = mul_r(splat(8u32 as u32), v44);
							v437 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v434, splat(2u32 as u32))));
							v440 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v430, v437), 1);
							v443 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v434, splat(3u32 as u32))));
							v446 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v430, v443), 1);
							v447 = ceq_r(v440, splat(4294967295u32 as u32));
							v448 = v447;
							v449 = bic_r(v430, v448);
							v450 = any(&v449);
							if v450 {
								v453 = fla((cx.fp as u64).wrapping_add(43264), 80);
								i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v449, a0, v440);
								v455 = fla((cx.fp as u64).wrapping_add(55296), 80);
								cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v449, 80);
								v458 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v459 = bsl_r(v449, v458, splat(0u32 as u32));
								v462 = v459;
								break 'b46;
							} else {
								v462 = splat(0u32 as u32);
								break 'b46;
							}
						}
						'b57: {
							v463 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v430, v51), 1);
							v467 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v468 = bic_r(v430, v467);
							v470 = bsl_r(v468, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v471 = id70d20ace0ce8972(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v430, a0);
							v472 = v470;
							v473 = i33f9f77a7b77ae65(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v430, v307, v472, v471);
							v474 = sub_r(R([vdupq_n_u32(0); 2]), v472);
							v475 = i33f9f77a7b77ae65(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v430, v307, v474, v471);
							v477 = ceq_r(v446, splat(4294967295u32 as u32));
							v478 = and_r(v430, v477);
							v479 = any(&v478);
							if v479 {
								v483 = orr_r(v447, ceq_r(v475, R([vdupq_n_u32(0); 2])));
								v484 = and_r(v478, v483);
								v485 = bsl_r(v484, splat(0u32 as u32), v428);
								v486 = orr_r(v429, v484);
								v487 = bic_r(v478, v486);
								v488 = any(&v487);
								if v488 {
									v497 = fla((cx.fp as u64).wrapping_add(12800), 368);
									v498 = fla((cx.fp as u64).wrapping_add(24576), 368);
									i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v487, a0, v440);
									v500 = fla((cx.fp as u64).wrapping_add(55296), 368);
									cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v487, 368);
									cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v487, 368);
									v503 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v487, v497);
									(v506, v507, v508, v509, v510) = (v487, v503, v486, v336, v485);
									'l64: loop {
										'b84: {
											v511 = any(&v506);
											if v511 {
												v521 = cne_r(v507, splat(4294967295u32 as u32));
												v522 = and_r(v506, v521);
												v523 = any(&v522);
												if v523 {
													'b101: {
														v526 = i7ab437447b499da1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v522, a0, a1, v44, v440, v507);
														v527 = ceq_r(v526, R([vdupq_n_u32(0); 2]));
														v528 = v527;
														v529 = bic_r(v522, v528);
														v530 = any(&v529);
														if v530 {
															v533 = if321ce728a8db5b1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v529, a0, a1, v44, v507, (-1i64 as i32));
															v535 = bsl_r(v529, ceq_r(v533, R([vdupq_n_u32(0); 2])), v527);
															v538 = v535;
															break 'b101;
														} else {
															v538 = v527;
															break 'b101;
														}
													}
													'b116: {
														v539 = v538;
														v540 = and_r(v522, v539);
														v541 = bic_r(v522, v540);
														v542 = bic_r(v541, v508);
														v543 = any(&v542);
														if v543 {
															v545 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v542, a0, a1, v507, v474, a3, a4, v509);
															v546 = bsl_r(v542, v545, v509);
															if a2 {
																v555 = bsl_r(v542, v545, v510);
																v556 = orr_r(v508, v542);
																(v549, v550, v551) = (v556, v546, v555);
																break 'b116;
															} else {
																(v549, v550, v551) = (v508, v546, v510);
																break 'b116;
															}
														} else {
															(v549, v550, v551) = (v508, v509, v510);
															break 'b116;
														}
													}
													v552 = bic_r(v522, v549);
													v553 = any(&v552);
													if v553 {
														v559 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v552, v497);
														(v506, v507, v508, v509, v510) = (v552, v559, v549, v550, v551);
														continue 'l64;
													} else {
														(v513, v514, v515) = (v549, v550, v551);
														break 'b84;
													}
												} else {
													(v513, v514, v515) = (v508, v509, v510);
													break 'b84;
												}
											} else {
												(v513, v514, v515) = (v508, v509, v510);
												break 'b84;
											}
										}
										v516 = bic_r(v487, v513);
										v517 = bsl_r(v516, v514, v515);
										v518 = orr_r(v513, v516);
										(v491, v492, v493) = (v518, v514, v517);
										break 'b57;
									}
								} else {
									(v491, v492, v493) = (v486, v336, v485);
									break 'b57;
								}
							} else {
								(v491, v492, v493) = (v429, v336, v428);
								break 'b57;
							}
						}
						v494 = bic_r(v430, v491);
						v495 = any(&v494);
						if v495 {
							'b87: {
								v562 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v494, a0);
								v563 = v473;
								v564 = and_r(v494, v563);
								v565 = bic_r(v494, v563);
								v566 = any(&v564);
								if v566 {
									v569 = bic_r(v564, v477);
									v570 = any(&v569);
									if v570 {
										v576 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v569, a0, v446);
										v578 = fla((cx.fp as u64).wrapping_add(55296), 80);
										cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v569, 80);
										v581 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v582 = bsl_r(v569, v581, splat(0u32 as u32));
										v573 = v582;
										break 'b87;
									} else {
										v573 = splat(0u32 as u32);
										break 'b87;
									}
								} else {
									v573 = splat(v14 as u32);
									break 'b87;
								}
							}
							v574 = bsl_r(v565, v462, v573);
							(v585, v586, v587, v588, v589) = (v494, v462, v491, v492, v493);
							'l96: loop {
								'b112: {
									v590 = any(&v585);
									if v590 {
										v599 = clt_r(v586, v574);
										v600 = and_r(v585, v599);
										v601 = any(&v600);
										if v601 {
											'b125: {
												if ((v562 != 0u64)) {
													{ let b = bits(&v600); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v562.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b125;
												} else {
													break 'b125;
												}
											}
											'b133: {
												v611 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v600, a0, v446, v586);
												v612 = cne_r(v611, splat(4294967295u32 as u32));
												v613 = v612;
												v614 = and_r(v600, v613);
												v615 = any(&v614);
												if v615 {
													v617 = fla((cx.fp as u64).wrapping_add(43776), 80);
													i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v614, a0, v611);
													v619 = fla((cx.fp as u64).wrapping_add(55808), 80);
													cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v614, 80);
													v621 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v614, splat64(a0 as u64), v446, v611, v617, v586);
													v622 = bsl_r(v614, v621, v612);
													v625 = v622;
													break 'b133;
												} else {
													v625 = v612;
													break 'b133;
												}
											}
											'b141: {
												v626 = ceq_r(v625, R([vdupq_n_u32(0); 2]));
												v627 = v626;
												v628 = bic_r(v600, v627);
												v629 = any(&v628);
												if v629 {
													v631 = i7ab437447b499da1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v628, a0, a1, v44, v446, v586);
													v633 = bsl_r(v628, ceq_r(v631, R([vdupq_n_u32(0); 2])), v626);
													v636 = v633;
													break 'b141;
												} else {
													v636 = v626;
													break 'b141;
												}
											}
											'b148: {
												v637 = v636;
												v638 = bic_r(v600, v637);
												v639 = any(&v638);
												if v639 {
													v641 = if321ce728a8db5b1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v638, a0, a1, v44, v586, (1i64 as i32));
													v643 = bsl_r(v638, ceq_r(v641, R([vdupq_n_u32(0); 2])), v636);
													v646 = v643;
													break 'b148;
												} else {
													v646 = v636;
													break 'b148;
												}
											}
											'b161: {
												v647 = v646;
												v648 = and_r(v600, v647);
												v649 = bic_r(v600, v648);
												v650 = bic_r(v649, v587);
												v651 = any(&v650);
												if v651 {
													v653 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v650, a0, a1, v586, v472, a3, a4, v588);
													v654 = bsl_r(v650, v653, v588);
													if a2 {
														v663 = bsl_r(v650, v653, v589);
														v664 = orr_r(v587, v650);
														(v657, v658, v659) = (v664, v654, v663);
														break 'b161;
													} else {
														(v657, v658, v659) = (v587, v654, v589);
														break 'b161;
													}
												} else {
													(v657, v658, v659) = (v587, v588, v589);
													break 'b161;
												}
											}
											v660 = bic_r(v600, v657);
											v661 = any(&v660);
											if v661 {
												v667 = add_r(v586, splat(1u32 as u32));
												(v585, v586, v587, v588, v589) = (v660, v667, v657, v658, v659);
												continue 'l96;
											} else {
												(v592, v593, v594) = (v657, v658, v659);
												break 'b112;
											}
										} else {
											(v592, v593, v594) = (v587, v588, v589);
											break 'b112;
										}
									} else {
										(v592, v593, v594) = (v587, v588, v589);
										break 'b112;
									}
								}
								v595 = bic_r(v494, v592);
								v596 = any(&v595);
								if v596 {
									v672 = orr_r(v447, ceq_r(v475, R([vdupq_n_u32(0); 2])));
									v673 = and_r(v595, v672);
									v674 = bsl_r(v673, v593, v594);
									v675 = orr_r(v592, v673);
									v676 = bic_r(v595, v675);
									v677 = any(&v676);
									if v677 {
										(v682, v683) = (v676, v446);
										'l132: loop {
											'b140: {
												v684 = any(&v682);
												if v684 {
													v691 = cne_r(v683, splat(4294967295u32 as u32));
													v694 = and_r(v691, cne_r(v683, v440));
													v695 = and_r(v682, v694);
													v696 = any(&v695);
													if v696 {
														v699 = fla((cx.fp as u64).wrapping_add(13312), 80);
														i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v695, a0, v683);
														v701 = fla((cx.fp as u64).wrapping_add(46080), 80);
														cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v695, 80);
														v704 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v705 = bsl_r(v695, v704, v683);
														v706 = bic_r(v695, v675);
														(v682, v683) = (v706, v705);
														continue 'l132;
													} else {
														break 'b140;
													}
												} else {
													break 'b140;
												}
											}
											'b147: {
												v687 = ceq_r(v683, v440);
												v688 = and_r(v676, v687);
												v689 = any(&v688);
												if v689 {
													v709 = bsl_r(v688, v446, v683);
													(v718, v719, v720, v721, v722, v723) = (v688, v709, splat(v14 as u32), v675, v593, v674);
													'l146: loop {
														'b157: {
															v724 = any(&v718);
															if v724 {
																v731 = cne_r(v719, v440);
																v732 = and_r(v718, v731);
																v733 = any(&v732);
																if v733 {
																	v736 = fla((cx.fp as u64).wrapping_add(13312), 80);
																	v737 = fla((cx.fp as u64).wrapping_add(15872), 80);
																	i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v732, a0, v719);
																	v739 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v732, 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v732, 80);
																	v743 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v744 = bsl_r(v732, v743, v720);
																	v745 = ib5c2441d277f905c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v732, v736);
																	(v748, v749, v750, v751, v752) = (v732, 0u32, v721, v722, v723);
																	'l162: loop {
																		'b174: {
																			v753 = any(&v748);
																			if v753 {
																				v762 = clt_r(splat(v749 as u32), v745);
																				v763 = and_r(v748, v762);
																				v764 = any(&v763);
																				if v764 {
																					'b180: {
																						if ((v562 != 0u64)) {
																							{ let b = bits(&v763); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v562.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b180;
																						} else {
																							break 'b180;
																						}
																					}
																					'b188: {
																						v774 = i20307ef62d09b5ff(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v763, splat64(a0 as u64), v736, splat(v749 as u32));
																						v775 = ceq_r(v774, splat(4294967295u32 as u32));
																						v777 = orr_r(v775, cge_r(v774, v462));
																						v778 = v777;
																						v779 = bic_r(v763, v778);
																						v780 = any(&v779);
																						if v780 {
																							'b191: {
																								v782 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v779, a0, v744, v774);
																								v783 = cne_r(v782, splat(4294967295u32 as u32));
																								v784 = v783;
																								v785 = and_r(v779, v784);
																								v786 = any(&v785);
																								if v786 {
																									v794 = fla((cx.fp as u64).wrapping_add(43776), 80);
																									i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v785, a0, v782);
																									v796 = fla((cx.fp as u64).wrapping_add(55808), 80);
																									cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v785, 80);
																									v798 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v785, splat64(a0 as u64), v744, v782, v794, v774);
																									v799 = bsl_r(v785, v798, v783);
																									v802 = v799;
																									break 'b191;
																								} else {
																									v802 = v783;
																									break 'b191;
																								}
																							}
																							v804 = bsl_r(v779, ceq_r(v802, R([vdupq_n_u32(0); 2])), v777);
																							v789 = v804;
																							break 'b188;
																						} else {
																							v789 = v777;
																							break 'b188;
																						}
																					}
																					'b197: {
																						v790 = v789;
																						v791 = bic_r(v763, v790);
																						v792 = any(&v791);
																						if v792 {
																							v806 = i7ab437447b499da1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v791, a0, a1, v44, v440, v774);
																							v808 = bsl_r(v791, ceq_r(v806, R([vdupq_n_u32(0); 2])), v789);
																							v811 = v808;
																							break 'b197;
																						} else {
																							v811 = v789;
																							break 'b197;
																						}
																					}
																					'b204: {
																						v812 = v811;
																						v813 = bic_r(v763, v812);
																						v814 = any(&v813);
																						if v814 {
																							v816 = if321ce728a8db5b1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v813, a0, a1, v44, v774, (-1i64 as i32));
																							v818 = bsl_r(v813, ceq_r(v816, R([vdupq_n_u32(0); 2])), v811);
																							v821 = v818;
																							break 'b204;
																						} else {
																							v821 = v811;
																							break 'b204;
																						}
																					}
																					'b212: {
																						v822 = v821;
																						v823 = and_r(v763, v822);
																						v824 = bic_r(v763, v823);
																						v825 = bic_r(v824, v750);
																						v826 = any(&v825);
																						if v826 {
																							v828 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v825, a0, a1, v774, v474, a3, a4, v751);
																							v829 = bsl_r(v825, v828, v751);
																							if a2 {
																								v838 = bsl_r(v825, v828, v752);
																								v839 = orr_r(v750, v825);
																								(v832, v833, v834) = (v839, v829, v838);
																								break 'b212;
																							} else {
																								(v832, v833, v834) = (v750, v829, v752);
																								break 'b212;
																							}
																						} else {
																							(v832, v833, v834) = (v750, v751, v752);
																							break 'b212;
																						}
																					}
																					v835 = bic_r(v763, v832);
																					v836 = any(&v835);
																					if v836 {
																						v842 = v749.wrapping_add(1u32);
																						(v748, v749, v750, v751, v752) = (v835, v842, v832, v833, v834);
																						continue 'l162;
																					} else {
																						(v755, v756, v757) = (v832, v833, v834);
																						break 'b174;
																					}
																				} else {
																					(v755, v756, v757) = (v750, v751, v752);
																					break 'b174;
																				}
																			} else {
																				(v755, v756, v757) = (v750, v751, v752);
																				break 'b174;
																			}
																		}
																		v758 = bic_r(v732, v755);
																		v759 = bsl_r(v758, v744, v719);
																		(v718, v719, v720, v721, v722, v723) = (v758, v759, v744, v755, v756, v757);
																		continue 'l146;
																	}
																} else {
																	break 'b157;
																}
															} else {
																break 'b157;
															}
														}
														v726 = bic_r(v688, v721);
														v727 = bsl_r(v726, v722, v723);
														v728 = orr_r(v721, v726);
														(v712, v713, v714) = (v728, v722, v727);
														break 'b147;
													}
												} else {
													(v712, v713, v714) = (v675, v593, v674);
													break 'b147;
												}
											}
											v715 = bic_r(v676, v712);
											v716 = any(&v715);
											if v716 {
												(v847, v848, v849, v850, v851) = (v715, 0u32, v712, v713, v714);
												'l158: loop {
													'b171: {
														v852 = any(&v847);
														if v852 {
															v861 = clt_r(splat(v848 as u32), v462);
															v862 = and_r(v847, v861);
															v863 = any(&v862);
															if v863 {
																'b179: {
																	if ((v562 != 0u64)) {
																		{ let b = bits(&v862); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v562.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b179;
																	} else {
																		break 'b179;
																	}
																}
																'b185: {
																	v873 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v862, a0, v440, splat(v848 as u32));
																	v874 = cne_r(v873, splat(4294967295u32 as u32));
																	v875 = v874;
																	v876 = and_r(v862, v875);
																	v877 = any(&v876);
																	if v877 {
																		v879 = fla((cx.fp as u64).wrapping_add(43776), 80);
																		i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v876, a0, v873);
																		v881 = fla((cx.fp as u64).wrapping_add(55808), 80);
																		cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v876, 80);
																		v883 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v876, splat64(a0 as u64), v440, v873, v879, splat(v848 as u32));
																		v884 = bsl_r(v876, v883, v874);
																		v887 = v884;
																		break 'b185;
																	} else {
																		v887 = v874;
																		break 'b185;
																	}
																}
																'b196: {
																	v888 = ceq_r(v887, R([vdupq_n_u32(0); 2]));
																	v889 = v888;
																	v890 = bic_r(v862, v889);
																	v891 = any(&v890);
																	if v891 {
																		'b198: {
																			v893 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v890, a0, v446, splat(v848 as u32));
																			v894 = cne_r(v893, splat(4294967295u32 as u32));
																			v895 = v894;
																			v896 = and_r(v890, v895);
																			v897 = any(&v896);
																			if v897 {
																				v905 = fla((cx.fp as u64).wrapping_add(43776), 80);
																				i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v896, a0, v893);
																				v907 = fla((cx.fp as u64).wrapping_add(55808), 80);
																				cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v896, 80);
																				v909 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v896, splat64(a0 as u64), v446, v893, v905, splat(v848 as u32));
																				v910 = bsl_r(v896, v909, v894);
																				v913 = v910;
																				break 'b198;
																			} else {
																				v913 = v894;
																				break 'b198;
																			}
																		}
																		v914 = bsl_r(v890, v913, v888);
																		v900 = v914;
																		break 'b196;
																	} else {
																		v900 = v888;
																		break 'b196;
																	}
																}
																'b203: {
																	v901 = v900;
																	v902 = bic_r(v862, v901);
																	v903 = any(&v902);
																	if v903 {
																		v916 = if6cb2e40e6fd0c6d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v902, a0, a1, v44, v440, v848);
																		v918 = bsl_r(v902, ceq_r(v916, R([vdupq_n_u32(0); 2])), v900);
																		v921 = v918;
																		break 'b203;
																	} else {
																		v921 = v900;
																		break 'b203;
																	}
																}
																'b209: {
																	v922 = v921;
																	v923 = bic_r(v862, v922);
																	v924 = any(&v923);
																	if v924 {
																		v926 = ia464eec9caf92860(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v923, a0, a1, v44, v848, (-1i64 as i32));
																		v928 = bsl_r(v923, ceq_r(v926, R([vdupq_n_u32(0); 2])), v921);
																		v931 = v928;
																		break 'b209;
																	} else {
																		v931 = v921;
																		break 'b209;
																	}
																}
																'b219: {
																	v932 = v931;
																	v933 = and_r(v862, v932);
																	v934 = bic_r(v862, v933);
																	v935 = bic_r(v934, v849);
																	v936 = any(&v935);
																	if v936 {
																		v938 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v935, a0, a1, splat(v848 as u32), v474, a3, a4, v850);
																		v939 = bsl_r(v935, v938, v850);
																		if a2 {
																			v948 = bsl_r(v935, v938, v851);
																			v949 = orr_r(v849, v935);
																			(v942, v943, v944) = (v949, v939, v948);
																			break 'b219;
																		} else {
																			(v942, v943, v944) = (v849, v939, v851);
																			break 'b219;
																		}
																	} else {
																		(v942, v943, v944) = (v849, v850, v851);
																		break 'b219;
																	}
																}
																v945 = bic_r(v862, v942);
																v946 = any(&v945);
																if v946 {
																	v952 = v848.wrapping_add(1u32);
																	(v847, v848, v849, v850, v851) = (v945, v952, v942, v943, v944);
																	continue 'l158;
																} else {
																	(v854, v855, v856) = (v942, v943, v944);
																	break 'b171;
																}
															} else {
																(v854, v855, v856) = (v849, v850, v851);
																break 'b171;
															}
														} else {
															(v854, v855, v856) = (v849, v850, v851);
															break 'b171;
														}
													}
													v857 = bic_r(v715, v854);
													v858 = bsl_r(v857, v855, v856);
													v63 = v858;
													break 'b5;
												}
											} else {
												v63 = v714;
												break 'b5;
											}
										}
									} else {
										v63 = v674;
										break 'b5;
									}
								} else {
									v63 = v594;
									break 'b5;
								}
							}
						} else {
							v63 = v493;
							break 'b5;
						}
					} else {
						v63 = v428;
						break 'b5;
					}
				} else {
					v63 = v335;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc0be8190458d9af(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v19 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v29, v25);
		v32 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (cx.fp as u64).wrapping_add(25600);
				i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v16);
				v51 = (cx.fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (cx.fp as u64).wrapping_add(32512);
				i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i7d23470dfb15b33a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc2bf16b3e331120(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i0bee46baa4aeed15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_live`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc5228e2bfd3a60a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v14: i32;
	let mut v15: bool;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: bool;
	let mut v25: R<2>;
	let mut v30: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0i32;
		v15 = false;
		v16 = 0u32;
		v18 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v19 = i9c11e782a6706d9a(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		if ((!v19)) {
			v25 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if ((v18 == 4294967295u32)) {
					v30 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v28 = i3b9f05437226a941(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a3, a4, v18);
					v30 = v28;
					break 'b6;
				}
			}
			(v32, v33, v34, v35, v36) = (v3, splat(a1 as u32), splat(v16 as u32), splat(if v15 { u32::MAX } else { 0 }), v10);
			'l7: loop {
				'b12: {
					v37 = any(&v32);
					if v37 {
						v43 = cne_r(v33, splat(a2 as u32));
						v44 = and_r(v32, v43);
						v45 = any(&v44);
						if v45 {
							'b15: {
								v48 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v49 = fla((cx.fp as u64).wrapping_add(12032), 80);
								i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v44, a0, v33);
								v51 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v44, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v44, 80);
								v55 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v56 = bsl_r(v44, v55, v34);
								v57 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v44, 80);
								v59 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v60 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v61 = v60;
								v62 = and_r(v44, v61);
								v63 = bic_r(v44, v61);
								v64 = any(&v62);
								if v64 {
									v67 = i5031cc834addbcae(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v62, v57, splat64(a3 as u64), splat(a4 as u32));
									v69 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v67.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v72 = v69;
									break 'b15;
								} else {
									v72 = splat(v14 as u32);
									break 'b15;
								}
							}
							'b18: {
								v73 = any(&v63);
								if v73 {
									v75 = icdc636a0fa74017b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v63, v57, v30, splat(a4 as u32));
									v77 = bsl_r(v63, and_r(v75, splat(1)), v72);
									v80 = v77;
									break 'b18;
								} else {
									v80 = v72;
									break 'b18;
								}
							}
							v82 = cne_r(v80, R([vdupq_n_u32(0); 2]));
							v83 = and_r(v44, v82);
							v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v35);
							v85 = orr_r(v36, v83);
							v86 = bic_r(v44, v85);
							v87 = bsl_r(v86, v56, v33);
							(v32, v33, v34, v35, v36) = (v86, v87, v56, v84, v85);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v39 = bic_r(v3, v36);
				v40 = bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v35);
				v25 = v40;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc9351790fb06088(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v63: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v128: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	'b5: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = fla((cx.fp as u64).wrapping_add(13824), 56);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 8], &v3, 56);
		v30 = fla((cx.fp as u64).wrapping_add(13876), 56);
		v31 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v32 = ceq_r(v31, splat(2u32 as u32));
		v33 = v32;
		v34 = and_r(v3, v33);
		v35 = fla((cx.fp as u64).wrapping_add(13868), 56);
		v36 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v38 = and_r(v32, ceq_r(v36, splat(1u32 as u32)));
		v39 = v38;
		v40 = and_r(v3, v39);
		v41 = fla((cx.fp as u64).wrapping_add(13864), 56);
		v42 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v45 = and_r(v38, cne_r(v42, splat(0u32 as u32)));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words2(iota(0)); stj_u32(v47, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v52 = i57d4ace404f8e46e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v47, splat64(a0 as u64), a1, a2, v50);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v47, v54);
			v56 = orr_r(v46, v55);
			v57 = bic_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v63 = (cx.fp as u64).wrapping_add(19456);
				core::ptr::copy((v27 as u64) as *const u8, (v63 as u64) as *mut u8, 56);
				v65 = (((v63 as u64)) as *const u64).read_unaligned();
				v66 = (cx.fp as u64).wrapping_add(19488);
				v67 = (((v66 as u64)) as *const u32).read_unaligned();
				v68 = add_r(splat(v67 as u32), a2);
				v72 = ld_u32((0u64.wrapping_add((v65 as u64))) as *const u8, ix_on(v57, v68), 4);
				v73 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v57, a0, v72);
				v75 = lda_u32(add64(v73, splat64(344u64 as u64)), v57);
				v76 = sub_r(v75, splat(1u32 as u32));
				v77 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v57, a0);
				v80 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v57, v52), 1);
				(v83, v84, v85, v86, v87) = (v57, v80, v56, a6, a6);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v97 = cne_r(v84, splat(0u32 as u32));
							v98 = and_r(v83, v97);
							v99 = any(&v98);
							if v99 {
								'b16: {
									v102 = sub_r(v84, splat(1u32 as u32));
									v103 = i9868036d90f6adee(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v98, splat64(a0 as u64), a1, v73, v102);
									v104 = v103;
									v105 = and_r(v98, v104);
									v106 = any(&v105);
									if v106 {
										if ((v77 != 0u64)) {
											{ let b = bits(&v105); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v77.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v113 = lda_u64(add64(v73, splat64(600u64 as u64)), v98);
									v114 = mul_r(splat(4u32 as u32), v102);
									v119 = lda_u32(add64(v73, add64(v113, cat_w(v114, R([vdupq_n_u32(0); 2])))), v98);
									v121 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v119.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v122 = and_r(v98, v121);
									v123 = bic_r(v98, v122);
									v124 = bic_r(v123, v85);
									v125 = any(&v124);
									if v125 {
										'b22: {
											cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 8], &v124, 56);
											v132 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v133 = ceq_r(v132, splat(4u32 as u32));
											v134 = v133;
											v135 = and_r(v124, v134);
											v136 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v138 = and_r(v133, ceq_r(v136, splat(1u32 as u32)));
											v139 = v138;
											v140 = and_r(v124, v139);
											v141 = any(&v140);
											if v141 {
												v150 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v140, v73, v102, v76);
												v153 = bsl_r(v140, lt64s(splat64(((v26 as i64)) as u64), v150), v138);
												v156 = v153;
												break 'b22;
											} else {
												v156 = v138;
												break 'b22;
											}
										}
										v157 = v156;
										v158 = and_r(v124, v157);
										v159 = orr_r(v122, v158);
										v160 = bic_r(v124, v159);
										v161 = bic_r(v160, v85);
										v162 = any(&v161);
										if v162 {
											v164 = i8715f7e0dc0b896d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v161, splat64(a0 as u64), a1, v73, v102);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 2]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v85);
											v171 = any(&v170);
											if v171 {
												v175 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v170, a0, a1, orr_r(v102, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v86);
												v176 = bsl_r(v170, v175, v86);
												if a3 {
													v179 = bsl_r(v170, v175, v87);
													v180 = orr_r(v85, v170);
													(v144, v145, v146) = (v180, v176, v179);
													break 'b21;
												} else {
													(v144, v145, v146) = (v85, v176, v87);
													break 'b21;
												}
											} else {
												(v144, v145, v146) = (v85, v86, v87);
												break 'b21;
											}
										} else {
											(v144, v145, v146) = (v85, v86, v87);
											break 'b21;
										}
									} else {
										(v144, v145, v146) = (v85, v86, v87);
										break 'b21;
									}
								}
								v147 = bic_r(v98, v144);
								v148 = any(&v147);
								if v148 {
									v183 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
									v184 = add_r(v183, v114);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v147, v184), 1);
									(v83, v84, v85, v86, v87) = (v147, v187, v144, v145, v146);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v144, v145, v146);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v85, v86, v87);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v85, v86, v87);
							break 'b11;
						}
					}
					v93 = bic_r(v57, v90);
					v94 = bsl_r(v93, v91, v92);
					v61 = v94;
					break 'b5;
				}
			} else {
				v61 = a6;
				break 'b5;
			}
		} else {
			v61 = a6;
			break 'b5;
		}
	}
	return v61;
}

/// `wave_map_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd151fdd1c21cb26(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd55c2e93f3a2b12(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ix_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd682427a5fe55cc(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v44: bool;
	let mut v46: u64;
	let mut v51: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v8 = (cx.fp as u64).wrapping_add(7168);
		v9 = (cx.fp as u64).wrapping_add(22528);
		i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0);
		v11 = (cx.fp as u64).wrapping_add(68608);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 216);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 216);
		v14 = (cx.fp as u64).wrapping_add(7384);
		v16 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		(((v14 as u64)) as *mut u32).write_unaligned(((v16 as u32)));
		v19 = v8.wrapping_add(232u64);
		v20 = (cx.fp as u64).wrapping_add(29440);
		i67d194840beac96b(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0, a1);
		v22 = (cx.fp as u64).wrapping_add(70144);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 248);
		core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 248);
		v25 = (cx.fp as u64).wrapping_add(7388);
		v26 = i8fd133074f427cd2(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v19);
		(((v25 as u64)) as *mut u32).write_unaligned(v26);
		v28 = (cx.fp as u64).wrapping_add(7392);
		v29 = (((v14 as u64)) as *const u32).read_unaligned();
		v33 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		(((v28 as u64)) as *mut u32).write_unaligned(v33);
		v35 = (cx.fp as u64).wrapping_add(7396);
		(((v35 as u64)) as *mut u32).write_unaligned(1u32);
		v37 = (((v35 as u64)) as *const u32).read_unaligned();
		v38 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((v37 < v38)) {
			'l3: loop {
				v41 = (((v35 as u64)) as *const u32).read_unaligned();
				(((v35 as u64)) as *mut u32).write_unaligned(v41.wrapping_mul(2u32));
				v44 = any(&v1);
				if v44 {
					v51 = (((v35 as u64)) as *const u32).read_unaligned();
					v52 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v51 < v52)) {
						continue 'l3;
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
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v8 as u64) as *const u8, (v46 as u64) as *mut u8, 480);
	return ;
}

/// `merge_digests_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifdb9eb6d30f7d6d4(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i42c4cc7c164de51c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ord_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifdc63809c4f213bb(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = i805a54a1676f9369(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v51 = add_r(v20, splat(1u32 as u32));
						(v19, v20, v21) = (v28, v51, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `wv_run_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifdcc453d6b4382d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: bool, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v129: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	'b5: {
		v3 = k;
		v23 = add64(a0, splat64(208u64 as u64));
		v24 = fla((cx.fp as u64).wrapping_add(13824), 56);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v3, 56);
		v26 = fla((cx.fp as u64).wrapping_add(13876), 56);
		v27 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v28 = ceq_r(v27, splat(2u32 as u32));
		v29 = v28;
		v30 = and_r(v3, v29);
		v31 = fla((cx.fp as u64).wrapping_add(13868), 56);
		v32 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v34 = and_r(v28, ceq_r(v32, splat(1u32 as u32)));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla((cx.fp as u64).wrapping_add(13864), 56);
		v38 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v41 = and_r(v34, cne_r(v38, splat(0u32 as u32)));
		v42 = and_r(v3, v41);
		v43 = bic_r(v3, v42);
		v44 = any(&v43);
		if v44 {
			v46 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words2(iota(0)); stj_u32(v43, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v48 = i57d4ace404f8e46e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v43, a0, a1, a2, v46);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = and_r(v43, v50);
			v52 = orr_r(v42, v51);
			v53 = bic_r(v43, v52);
			v54 = any(&v53);
			if v54 {
				v60 = lda_u64(add64(a0, splat64(224u64 as u64)), v53);
				v61 = fla((cx.fp as u64).wrapping_add(19456), 56);
				cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 56), l64(v23), &v53, 56);
				v63 = ld_u64(((cx.fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
				v64 = fla((cx.fp as u64).wrapping_add(19488), 56);
				v65 = ld_u32(((cx.fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
				v70 = lda_u32(add64(v63, mul64(cat_w(add_r(v65, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v53);
				v71 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v53, a0, v70);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v53);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v53, a0);
				v78 = lda_u32(add64(v60, cat_w(v48, R([vdupq_n_u32(0); 2]))), v53);
				(v81, v82, v83, v84, v85) = (v53, v78, v52, a6, a6);
				'l6: loop {
					'b11: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b16: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i9868036d90f6adee(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v96, a0, a1, v71, v100);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										v108 = ne64(v75, splat64(0u64 as u64));
										v109 = and_r(v103, v108);
										v110 = any(&v109);
										if v110 {
											{ let a = l64(add64(v75, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v109); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v114 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v115 = mul_r(splat(4u32 as u32), v100);
									v120 = lda_u32(add64(v71, add64(v114, cat_w(v115, R([vdupq_n_u32(0); 2])))), v96);
									v122 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v120.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v123 = and_r(v96, v122);
									v124 = bic_r(v96, v123);
									v125 = bic_r(v124, v83);
									v126 = any(&v125);
									if v126 {
										'b22: {
											cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v125, 56);
											v133 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v134 = ceq_r(v133, splat(4u32 as u32));
											v135 = v134;
											v136 = and_r(v125, v135);
											v137 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v139 = and_r(v134, ceq_r(v137, splat(1u32 as u32)));
											v140 = v139;
											v141 = and_r(v125, v140);
											v142 = any(&v141);
											if v142 {
												v151 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v141, v71, v100, v74);
												v153 = lda_u32(add64(a0, splat64(256u64 as u64)), v141);
												v156 = bsl_r(v141, lt64s(cat_w(v153, R([vdupq_n_u32(0); 2])), v151), v139);
												v159 = v156;
												break 'b22;
											} else {
												v159 = v139;
												break 'b22;
											}
										}
										v160 = v159;
										v161 = and_r(v125, v160);
										v162 = orr_r(v123, v161);
										v163 = bic_r(v125, v162);
										v164 = bic_r(v163, v83);
										v165 = any(&v164);
										if v165 {
											v167 = i8715f7e0dc0b896d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v164, a0, a1, v71, v100);
											v169 = ceq_r(v167, R([vdupq_n_u32(0); 2]));
											v170 = and_r(v164, v169);
											v171 = orr_r(v162, v170);
											v172 = bic_r(v164, v171);
											v173 = bic_r(v172, v83);
											v174 = any(&v173);
											if v174 {
												v178 = ibafb22d7371642e7(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v173, a0, a1, orr_r(v100, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v84);
												v179 = bsl_r(v173, v178, v84);
												if a3 {
													v182 = bsl_r(v173, v178, v85);
													v183 = orr_r(v83, v173);
													(v145, v146, v147) = (v183, v179, v182);
													break 'b21;
												} else {
													(v145, v146, v147) = (v83, v179, v85);
													break 'b21;
												}
											} else {
												(v145, v146, v147) = (v83, v84, v85);
												break 'b21;
											}
										} else {
											(v145, v146, v147) = (v83, v84, v85);
											break 'b21;
										}
									} else {
										(v145, v146, v147) = (v83, v84, v85);
										break 'b21;
									}
								}
								v148 = bic_r(v96, v145);
								v149 = any(&v148);
								if v149 {
									v186 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
									v190 = lda_u32(add64(v60, cat_w(add_r(v186, v115), R([vdupq_n_u32(0); 2]))), v148);
									(v81, v82, v83, v84, v85) = (v148, v190, v145, v146, v147);
									continue 'l6;
								} else {
									(v88, v89, v90) = (v145, v146, v147);
									break 'b11;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b11;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b11;
						}
					}
					v91 = bic_r(v53, v88);
					v92 = bsl_r(v91, v89, v90);
					v57 = v92;
					break 'b5;
				}
			} else {
				v57 = a6;
				break 'b5;
			}
		} else {
			v57 = a6;
			break 'b5;
		}
	}
	return v57;
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifddbb593eb558b01(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i2e46ecff80aa4165(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifde3aef21e9ee7e7(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i2e7dd6f30b0cd002(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

