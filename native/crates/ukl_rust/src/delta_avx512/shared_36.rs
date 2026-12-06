//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78fdfd682e44eb2d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v307: u64;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v358: bool;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v373: u64;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v378: R<1>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v193: bool;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v390: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v511: bool;
	let mut v562: u64;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v411: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v573: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v574: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v232: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v590: bool;
	let mut v244: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v289: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v608: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v559: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v684: bool;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v631: R<1>;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v709: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v724: bool;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v847: R<1>;
	let mut v848: u32;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v739: R<2>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v748: R<1>;
	let mut v749: u32;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v852: bool;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v753: bool;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v667: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v870: R<1>;
	let mut v771: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v879: R<2>;
	let mut v881: R<2>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v789: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v794: R<2>;
	let mut v796: R<2>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v802: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v900: R<1>;
	let mut v804: R<1>;
	let mut v806: R<1>;
	let mut v808: R<1>;
	let mut v811: R<1>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v913: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v918: R<1>;
	let mut v921: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v821: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v926: R<1>;
	let mut v928: R<1>;
	let mut v931: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: bool;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v842: u32;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v945: R<1>;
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
		v44 = i3b9f42a83c9e7232(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i2efb0b9353c3725d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = idef5f98c869e7f51(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, v33, v79, v44);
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
									v105 = i15a34dffae926b58(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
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
						v116 = ceq_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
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
										i087d32066042467e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v141, a0, v123);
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
								v147 = idef5f98c869e7f51(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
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
							i1a7c3b3ed87884ee(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, a0, a1, v44, v78);
							v182 = fla((cx.fp as u64).wrapping_add(72192), 368);
							cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v130, 368);
							ibde1a6ca83efa458(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, splat64(a0 as u64), v179, v44, v147);
							v186 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v179);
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
																v224 = i29f964d808b1eab6(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v213, a0, v123, v189);
																v225 = cne_r(v224, splat(4294967295u32 as u32));
																v226 = v225;
																v227 = and_r(v213, v226);
																v228 = any(&v227);
																if v228 {
																	v234 = fla((cx.fp as u64).wrapping_add(43776), 80);
																	i087d32066042467e(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v227, a0, v224);
																	v236 = fla((cx.fp as u64).wrapping_add(55808), 80);
																	cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v227, 80);
																	v238 = i92ea8150de26cdac(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v227, splat64(a0 as u64), v123, v224, v234, v189);
																	v239 = bsl_r(v227, v238, v225);
																	v242 = v239;
																	break 'b97;
																} else {
																	v242 = v225;
																	break 'b97;
																}
															}
															v244 = bsl_r(v213, ceq_r(v242, R([vdupq_n_u32(0); 1])), v211);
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
													v246 = icf4250fc33cb2246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v221, a0, a1, v44, v78, v189);
													v248 = ceq_r(v246, R([vdupq_n_u32(0); 1]));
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
																v268 = iec70e39de4651194(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v264, a0, v33, v79, v44, v147, v78, v189, v178);
																v270 = bsl_r(v264, ceq_r(v268, R([vdupq_n_u32(0); 1])), v262);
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
															v281 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v278, a0, a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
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
												v289 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v259, v179);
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
											v299 = iae8f5b88b8f2f799(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v294, a0, a1, v147, a2, a3, a4, v196);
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
					v308 = i247f89b9da520440(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, v33, v307, v44);
					v310 = cne_r(v308, splat(4294967295u32 as u32));
					v311 = and_r(v90, v310);
					v312 = any(&v311);
					if v312 {
						v315 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v307 as u64); 16], &v311, 56);
						v317 = fla((cx.fp as u64).wrapping_add(37384), 56);
						v318 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v323 = lda_u32(add64(v318, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v308)), R([vdupq_n_u32(0); 1]))), v311);
						v324 = i00492ef75c573ace(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v311, v307, v308);
						v326 = cge_r(v323, v324);
						v327 = and_r(v311, v326);
						v328 = bsl_r(v327, splat(0u32 as u32), v88);
						v329 = orr_r(v87, v327);
						v330 = bic_r(v311, v329);
						v331 = any(&v330);
						if v331 {
							v340 = fla((cx.fp as u64).wrapping_add(43008), 56);
							cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), [(v307 as u64); 16], &v330, 56);
							v342 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v343 = fla((cx.fp as u64).wrapping_add(43040), 56);
							v344 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v349 = lda_u32(add64(v342, mul64(cat_w(add_r(v344, v308), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v330);
							v350 = i66bad8baaa5cbb5d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v330, a0, v349);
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
												v373 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v369, a0);
												if ((v373 != 0u64)) {
													{ let b = bits(&v369); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v373.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b63: {
												v381 = i6612e2e5aa713bcb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v369, splat64(a0 as u64), a1, v350, v354);
												v383 = ceq_r(v381, R([vdupq_n_u32(0); 1]));
												v384 = and_r(v369, v383);
												v385 = bic_r(v369, v384);
												v386 = bic_r(v385, v355);
												v387 = any(&v386);
												if v387 {
													v390 = lda_u64(add64(v350, splat64(600u64 as u64)), v386);
													v396 = lda_u32(add64(v350, add64(v390, cat_w(mul_r(splat(4u32 as u32), v354), R([vdupq_n_u32(0); 1])))), v386);
													v397 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v386, a0, a1, v354, v396, a3, a4, v356);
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
					cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v307 as u64); 16], &v337, 56);
					v416 = fla((cx.fp as u64).wrapping_add(37416), 56);
					v417 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v418 = cle_r(v417, splat(1u32 as u32));
					v419 = v418;
					v420 = bic_r(v337, v419);
					v421 = fla((cx.fp as u64).wrapping_add(37420), 56);
					v422 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v426 = ceq_r(orr_r(v418, ceq_r(v422, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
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
								i087d32066042467e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v449, a0, v440);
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
							v467 = cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v468 = bic_r(v430, v467);
							v470 = bsl_r(v468, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v471 = i86ac51f516e4ef5b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v430, a0);
							v472 = v470;
							v473 = i97d205219afc0297(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v430, v307, v472, v471);
							v474 = sub_r(R([vdupq_n_u32(0); 1]), v472);
							v475 = i97d205219afc0297(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v430, v307, v474, v471);
							v477 = ceq_r(v446, splat(4294967295u32 as u32));
							v478 = and_r(v430, v477);
							v479 = any(&v478);
							if v479 {
								v483 = orr_r(v447, ceq_r(v475, R([vdupq_n_u32(0); 1])));
								v484 = and_r(v478, v483);
								v485 = bsl_r(v484, splat(0u32 as u32), v428);
								v486 = orr_r(v429, v484);
								v487 = bic_r(v478, v486);
								v488 = any(&v487);
								if v488 {
									v497 = fla((cx.fp as u64).wrapping_add(12800), 368);
									v498 = fla((cx.fp as u64).wrapping_add(24576), 368);
									ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v487, a0, v440);
									v500 = fla((cx.fp as u64).wrapping_add(55296), 368);
									cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v487, 368);
									cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v487, 368);
									v503 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v487, v497);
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
														v526 = icf4250fc33cb2246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v522, a0, a1, v44, v440, v507);
														v527 = ceq_r(v526, R([vdupq_n_u32(0); 1]));
														v528 = v527;
														v529 = bic_r(v522, v528);
														v530 = any(&v529);
														if v530 {
															v533 = ic4e901d1a570eaf7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v529, a0, a1, v44, v507, (-1i64 as i32));
															v535 = bsl_r(v529, ceq_r(v533, R([vdupq_n_u32(0); 1])), v527);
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
															v545 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v542, a0, a1, v507, v474, a3, a4, v509);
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
														v559 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v552, v497);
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
								v562 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v494, a0);
								v563 = v473;
								v564 = and_r(v494, v563);
								v565 = bic_r(v494, v563);
								v566 = any(&v564);
								if v566 {
									v569 = bic_r(v564, v477);
									v570 = any(&v569);
									if v570 {
										v576 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i087d32066042467e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v569, a0, v446);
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
													{ let b = bits(&v600); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v562.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b125;
												} else {
													break 'b125;
												}
											}
											'b133: {
												v611 = i29f964d808b1eab6(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v600, a0, v446, v586);
												v612 = cne_r(v611, splat(4294967295u32 as u32));
												v613 = v612;
												v614 = and_r(v600, v613);
												v615 = any(&v614);
												if v615 {
													v617 = fla((cx.fp as u64).wrapping_add(43776), 80);
													i087d32066042467e(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v614, a0, v611);
													v619 = fla((cx.fp as u64).wrapping_add(55808), 80);
													cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v614, 80);
													v621 = i92ea8150de26cdac(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v614, splat64(a0 as u64), v446, v611, v617, v586);
													v622 = bsl_r(v614, v621, v612);
													v625 = v622;
													break 'b133;
												} else {
													v625 = v612;
													break 'b133;
												}
											}
											'b141: {
												v626 = ceq_r(v625, R([vdupq_n_u32(0); 1]));
												v627 = v626;
												v628 = bic_r(v600, v627);
												v629 = any(&v628);
												if v629 {
													v631 = icf4250fc33cb2246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v628, a0, a1, v44, v446, v586);
													v633 = bsl_r(v628, ceq_r(v631, R([vdupq_n_u32(0); 1])), v626);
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
													v641 = ic4e901d1a570eaf7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v638, a0, a1, v44, v586, (1i64 as i32));
													v643 = bsl_r(v638, ceq_r(v641, R([vdupq_n_u32(0); 1])), v636);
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
													v653 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v650, a0, a1, v586, v472, a3, a4, v588);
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
									v672 = orr_r(v447, ceq_r(v475, R([vdupq_n_u32(0); 1])));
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
														i087d32066042467e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v695, a0, v683);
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
																	i087d32066042467e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v732, a0, v719);
																	v739 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v732, 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v732, 80);
																	v743 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v744 = bsl_r(v732, v743, v720);
																	v745 = i38850196adb9f787(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v732, v736);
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
																							{ let b = bits(&v763); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v562.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b180;
																						} else {
																							break 'b180;
																						}
																					}
																					'b188: {
																						v774 = i73d8297be9949c06(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v763, splat64(a0 as u64), v736, splat(v749 as u32));
																						v775 = ceq_r(v774, splat(4294967295u32 as u32));
																						v777 = orr_r(v775, cge_r(v774, v462));
																						v778 = v777;
																						v779 = bic_r(v763, v778);
																						v780 = any(&v779);
																						if v780 {
																							'b191: {
																								v782 = i29f964d808b1eab6(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v779, a0, v744, v774);
																								v783 = cne_r(v782, splat(4294967295u32 as u32));
																								v784 = v783;
																								v785 = and_r(v779, v784);
																								v786 = any(&v785);
																								if v786 {
																									v794 = fla((cx.fp as u64).wrapping_add(43776), 80);
																									i087d32066042467e(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v785, a0, v782);
																									v796 = fla((cx.fp as u64).wrapping_add(55808), 80);
																									cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v785, 80);
																									v798 = i92ea8150de26cdac(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v785, splat64(a0 as u64), v744, v782, v794, v774);
																									v799 = bsl_r(v785, v798, v783);
																									v802 = v799;
																									break 'b191;
																								} else {
																									v802 = v783;
																									break 'b191;
																								}
																							}
																							v804 = bsl_r(v779, ceq_r(v802, R([vdupq_n_u32(0); 1])), v777);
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
																							v806 = icf4250fc33cb2246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v791, a0, a1, v44, v440, v774);
																							v808 = bsl_r(v791, ceq_r(v806, R([vdupq_n_u32(0); 1])), v789);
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
																							v816 = ic4e901d1a570eaf7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v813, a0, a1, v44, v774, (-1i64 as i32));
																							v818 = bsl_r(v813, ceq_r(v816, R([vdupq_n_u32(0); 1])), v811);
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
																							v828 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v825, a0, a1, v774, v474, a3, a4, v751);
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
																		{ let b = bits(&v862); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v562.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b179;
																	} else {
																		break 'b179;
																	}
																}
																'b185: {
																	v873 = i29f964d808b1eab6(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v862, a0, v440, splat(v848 as u32));
																	v874 = cne_r(v873, splat(4294967295u32 as u32));
																	v875 = v874;
																	v876 = and_r(v862, v875);
																	v877 = any(&v876);
																	if v877 {
																		v879 = fla((cx.fp as u64).wrapping_add(43776), 80);
																		i087d32066042467e(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v876, a0, v873);
																		v881 = fla((cx.fp as u64).wrapping_add(55808), 80);
																		cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v876, 80);
																		v883 = i92ea8150de26cdac(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v876, splat64(a0 as u64), v440, v873, v879, splat(v848 as u32));
																		v884 = bsl_r(v876, v883, v874);
																		v887 = v884;
																		break 'b185;
																	} else {
																		v887 = v874;
																		break 'b185;
																	}
																}
																'b196: {
																	v888 = ceq_r(v887, R([vdupq_n_u32(0); 1]));
																	v889 = v888;
																	v890 = bic_r(v862, v889);
																	v891 = any(&v890);
																	if v891 {
																		'b198: {
																			v893 = i29f964d808b1eab6(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v890, a0, v446, splat(v848 as u32));
																			v894 = cne_r(v893, splat(4294967295u32 as u32));
																			v895 = v894;
																			v896 = and_r(v890, v895);
																			v897 = any(&v896);
																			if v897 {
																				v905 = fla((cx.fp as u64).wrapping_add(43776), 80);
																				i087d32066042467e(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v896, a0, v893);
																				v907 = fla((cx.fp as u64).wrapping_add(55808), 80);
																				cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v896, 80);
																				v909 = i92ea8150de26cdac(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v896, splat64(a0 as u64), v446, v893, v905, splat(v848 as u32));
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
																		v916 = i74db140117f842ee(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v902, a0, a1, v44, v440, v848);
																		v918 = bsl_r(v902, ceq_r(v916, R([vdupq_n_u32(0); 1])), v900);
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
																		v926 = i7417a667ee87fad7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v923, a0, a1, v44, v848, (-1i64 as i32));
																		v928 = bsl_r(v923, ceq_r(v926, R([vdupq_n_u32(0); 1])), v921);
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
																		v938 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v935, a0, a1, splat(v848 as u32), v474, a3, a4, v850);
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

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i790c70002362aec2(cx: Cx) {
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
	i29e6955ba51cd952(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i791c5bfcf23b8688(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v150: u64;
	let mut v151: u32;
	let mut v158: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v166: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v197: bool;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v192: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v200: R<1>;
	let mut v205: u64;
	let mut v206: bool;
	let mut v224: u32;
	let mut v225: u64;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v234: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: u32;
	v7 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v7, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v7, v102);
		v104 = bic_r(v7, v103);
		v105 = any(&v104);
		if v105 {
			v117 = cne_r(v85, splat(0u32 as u32));
			v118 = and_r(v104, v117);
			v119 = orr_r(v103, v118);
			v120 = bic_r(v104, v119);
			v121 = any(&v120);
			if v121 {
				v125 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v125);
				v128 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v128);
				v130 = (((v74 as u64)) as *const u32).read_unaligned();
				(v133, v134, v135, v136) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v137 = any(&v133);
						if v137 {
							v143 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v145 = splat(if ((v134 < v143)) { u32::MAX } else { 0 });
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								'b22: {
									v150 = v126.wrapping_add(324u64);
									v151 = (((v150 as u64)) as *const u32).read_unaligned();
									v158 = (((v126.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v151.wrapping_mul(v134).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v161 = splat(if ((v158.wrapping_shr(28u32 as u32) == 6u32)) { u32::MAX } else { 0 });
									v162 = and_r(v146, v161);
									v163 = any(&v162);
									if v163 {
										v166 = (((v150 as u64)) as *const u32).read_unaligned();
										v173 = (((v126.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_mul(v134).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v174 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v162, v129, v173, v130);
										v178 = (((v129.wrapping_add(((v174.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v180 = bsl_r(v162, add_r(v135, splat(1u32 as u32)), v135);
										v182 = cgt_r(splat(v178 as u32), v136);
										v183 = and_r(v162, v182);
										v184 = bsl_r(v183, splat(v178 as u32), v136);
										(v187, v188) = (v180, v184);
										break 'b22;
									} else {
										(v187, v188) = (v135, v136);
										break 'b22;
									}
								}
								v189 = bic_r(v146, v119);
								v190 = any(&v189);
								if v190 {
									v192 = v134.wrapping_add(1u32);
									(v133, v134, v135, v136) = (v189, v192, v187, v188);
									continue 'l13;
								} else {
									(v139, v140) = (v187, v188);
									break 'b18;
								}
							} else {
								(v139, v140) = (v135, v136);
								break 'b18;
							}
						} else {
							(v139, v140) = (v135, v136);
							break 'b18;
						}
					}
					(v195, v196) = (v120, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v197 = any(&v195);
							if v197 {
								v211 = clt_r(v196, mul_r(splat(2u32 as u32), v139));
								v212 = and_r(v195, v211);
								v213 = any(&v212);
								if v213 {
									v217 = bsl_r(v212, mul_r(v196, splat(2u32 as u32)), v196);
									v218 = bic_r(v212, v119);
									(v195, v196) = (v218, v217);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v200 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v196));
						v205 = (l64(cat_w(add_r(v200, mul_r(mul_r(splat(8u32 as u32), v140), v196)), R([vdupq_n_u32(0); 1])))[first(&v120) & 15] as u64);
						v206 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v82, 4u32, v205);
						if ((!v206)) {
							return ;
						} else {
							if v121 {
								v224 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v225 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v224);
								(((v225.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v196)[last(&v120)] as u32));
								(((v225.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v140)[last(&v120)] as u32));
								(v232, v233) = (v120, 0u32);
								'l34: loop {
									v234 = any(&v232);
									if v234 {
										v238 = clt_r(splat(v233 as u32), mul_r(splat(4u32 as u32), v196));
										v239 = and_r(v232, v238);
										v240 = any(&v239);
										if v240 {
											(((v225.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v233)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											v248 = bic_r(v239, v119);
											v249 = any(&v248);
											if v249 {
												v252 = v233.wrapping_add(1u32);
												(v232, v233) = (v248, v252);
												continue 'l34;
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

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i793f7625d79e2902(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7992889909046563(cx: Cx) {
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
	i96e92cd5b3446f7d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_settle_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79947a6551971f69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 15] as u64);
				v66 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 15] as u64);
								v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79d6cb12811c0932(cx: Cx) {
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
	i2addd95d7cbaf558(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a1e7d1e9a796103(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v90: u32;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v252: u32;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v26 = fla((cx.fp as u64).wrapping_add(256), 480);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 480), l64(a1), &v2, 480);
	(v29, v30, v31) = (v2, 0u32, v7);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 480);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = i3ece6bbbfb622513(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, splat64(a0 as u64), v26, splat(v30 as u32));
				v42 = add64(v26, splat64(16u64 as u64));
				v43 = (v30 as u64);
				v44 = v43.wrapping_mul(4u64);
				v46 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
				v47 = add_r(v41, splat(0u32 as u32));
				{ let i = words1(v47); stj_u32(v37, v46, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v53, v54) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v55 = any(&v53);
						if v55 {
							v66 = clt_r(splat(v54 as u32), v46);
							v67 = and_r(v53, v66);
							v68 = any(&v67);
							if v68 {
								v73 = add64(add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v75 = (2u32.wrapping_mul(v54) as u64);
								v76 = add64(v73, splat64(v75 as u64));
								v77 = add64(v26, splat64(56u64 as u64));
								v78 = v43.wrapping_mul(32u64);
								v79 = add64(v77, splat64(v78 as u64));
								v81 = ((v54 as u64)).wrapping_mul(4u64);
								v83 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v78 as u64)).wrapping_add((v81 as u64))) as *const u8, iota(0), 480);
								{ let i = words1(v41); stj_u16(v67, and_r(v83, splat(0xffff)), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v75 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v86 = bic_r(v67, v31);
								v87 = any(&v86);
								if v87 {
									v90 = v54.wrapping_add(1u32);
									(v53, v54) = (v86, v90);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v57 = bic_r(v37, v31);
						v58 = fla((cx.fp as u64).wrapping_add(260), 480);
						v59 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 480);
						v61 = cge_r(splat(v30 as u32), v59);
						v62 = and_r(v57, v61);
						v63 = any(&v62);
						if v63 {
							'b19: {
								v95 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(36u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
								v98 = cne_r(and_r(v95, splat(2u32 as u32)), splat(0u32 as u32));
								v99 = and_r(v62, v98);
								v100 = bic_r(v62, v98);
								v101 = any(&v99);
								if v101 {
									v110 = fla((cx.fp as u64).wrapping_add(476), 480);
									v111 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v114 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(sub_r(add_r(v111, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
									v117 = v114;
									break 'b19;
								} else {
									v117 = splat(v17 as u32);
									break 'b19;
								}
							}
							v118 = bsl_r(v100, splat(0u32 as u32), v117);
							v121 = cne_r(and_r(v95, splat(4u32 as u32)), splat(0u32 as u32));
							v122 = and_r(v62, v121);
							v123 = bic_r(v62, v121);
							v124 = fla((cx.fp as u64).wrapping_add(476), 480);
							v125 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v126 = bsl_r(v123, splat(0u32 as u32), v125);
							v127 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v129 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(4u32 as u32), v127), 8u32);
							v131 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(8u32 as u32), v118), 8u32);
							v132 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, v126, 8u32);
							v133 = ceq_r(v129, splat(4294967295u32 as u32));
							v135 = orr_r(v133, ceq_r(v131, splat(4294967295u32 as u32)));
							v138 = orr_r(v135, ceq_r(v132, splat(4294967295u32 as u32)));
							v139 = and_r(v62, v138);
							v140 = orr_r(v31, v139);
							v141 = bic_r(v62, v140);
							v142 = any(&v141);
							if v142 {
								v144 = add_r(v41, splat(4u32 as u32));
								{ let i = words1(v144); stj_u32(v141, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v148 = add_r(v41, splat(40u32 as u32));
								v149 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, v148, v129, v149, 4u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(56u32 as u32)), v131, v118, 8u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(72u32 as u32)), v132, v126, 1u32);
								(v104, v105) = (v141, v140);
								break 'b18;
							} else {
								(v104, v105) = (v7, v140);
								break 'b18;
							}
						} else {
							(v104, v105) = (v7, v31);
							break 'b18;
						}
					}
					'b26: {
						v106 = bic_r(v57, v104);
						v107 = bic_r(v106, v105);
						v108 = any(&v107);
						if v108 {
							'b27: {
								v157 = ceq_r(v46, splat(1u32 as u32));
								v158 = v157;
								v159 = and_r(v107, v158);
								v160 = fla((cx.fp as u64).wrapping_add(472), 480);
								v161 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v162 = add_r(v161, splat(32u32 as u32));
								v165 = ld_u32(base_on(&v159, 0u64.wrapping_add((a0 as u64))), ix_on(v159, v162), 1);
								v167 = and_r(v157, ceq_r(v165, splat(1u32 as u32)));
								v168 = v167;
								v169 = and_r(v107, v168);
								v170 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v174 = ld_u16(base_on(&v169, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v169, v170), 1);
								v175 = v174;
								v176 = add64(v26, splat64(56u64 as u64));
								v177 = v43.wrapping_mul(32u64);
								v180 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v177 as u64)).wrapping_add(0u64)) as *const u8, iota(0), 480);
								v183 = and_r(v167, ceq_r(v175, v180));
								v184 = and_r(v107, v183);
								v185 = any(&v184);
								if v185 {
									v192 = add_r(v41, splat(4u32 as u32));
									{ let i = words1(v192); stj_u32(v184, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v196 = orr_r(v104, v184);
									v199 = v196;
									break 'b27;
								} else {
									v199 = v104;
									break 'b27;
								}
							}
							v200 = bic_r(v107, v199);
							v201 = bic_r(v200, v105);
							v202 = any(&v201);
							if v202 {
								v204 = fla((cx.fp as u64).wrapping_add(484), 480);
								v205 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
								v208 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v205, splat(1u32 as u32))), 8u32);
								v209 = fla((cx.fp as u64).wrapping_add(476), 480);
								v210 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v212 = cgt_r(v210, splat(1u32 as u32));
								v213 = and_r(v201, v212);
								v214 = bic_r(v201, v212);
								v215 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v218 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v214, splat(1u32 as u32), v215)), 8u32);
								v219 = ceq_r(v208, splat(4294967295u32 as u32));
								v222 = orr_r(v219, ceq_r(v218, splat(4294967295u32 as u32)));
								v223 = and_r(v201, v222);
								v224 = orr_r(v105, v223);
								v225 = bic_r(v201, v199);
								v226 = bic_r(v225, v224);
								v227 = any(&v226);
								if v227 {
									v230 = add_r(v41, splat(24u32 as u32));
									v232 = add64(splat64(a0 as u64), cat_w(v230, R([vdupq_n_u32(0); 1])));
									v233 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									{ let i = words1(v230); stj_u64(v226, cat_w(sub_r(v233, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v237 = add_r(v41, splat(32u32 as u32));
									v238 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v237, v208, add_r(v238, splat(1u32 as u32)), 4u32);
									v241 = add_r(v41, splat(40u32 as u32));
									v242 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v241, v218, v242, 4u32);
									v244 = add_r(v41, splat(48u32 as u32));
									v245 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v247 = add_r(v218, mul_r(splat(4u32 as u32), v245));
									v248 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v244, v247, v248, 4u32);
									v188 = v224;
									break 'b26;
								} else {
									v188 = v224;
									break 'b26;
								}
							} else {
								v188 = v105;
								break 'b26;
							}
						} else {
							v188 = v105;
							break 'b26;
						}
					}
					v189 = bic_r(v37, v188);
					v190 = any(&v189);
					if v190 {
						v252 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v189, v252, v188);
						continue 'l1;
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

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a2a601ad31142fc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = ib10dd1dcffd1c5bd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = ie162e3bcda979795(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = ia450ecf87a0a08cd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a3f49b9df624ce5(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a4bc3351951d9ec(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	'b3: {
		v4 = k;
		v16 = 0u64;
		v21 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v4);
		v22 = 4u32.wrapping_mul(a3);
		v24 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v21.0[r], vdupq_n_s32(-(((v22 as u32) % 32) as i32))))), splat(15u32 as u32));
		v25 = 1u32.wrapping_add(a3);
		v27 = i6f0d15b63bb22358(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v25, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v29 = cge_r(v24, splat(8u32 as u32));
		v30 = bic_r(v4, v29);
		v31 = (!0u64);
		v36 = bsl_w(v30, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v24, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v31 as u64));
		v39 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v27, mul_r(and_r(a4, splat(1023u32 as u32)), v24), 8u32);
		v40 = and_r(v39, v36);
		v42 = eq64(v40, v36);
		v43 = and_r(v4, v42);
		v44 = bic_r(v4, v42);
		v45 = any(&v43);
		if v45 {
			v48 = ib802f3f3d4825581(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat64(v16 as u64);
			break 'b3;
		}
	}
	return bsl_w(v44, v40, v51);
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a520b66cc397605(cx: Cx) {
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
	i83cb6391b642b315(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a82f8759dab2108(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

