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
pub(super) unsafe fn id778bf9c82c249b3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v88: i64;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: u64;
	let mut v164: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v182: R<1>;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v194: u32;
	let mut v197: u32;
	let mut v201: u32;
	let mut v205: u32;
	let mut v206: bool;
	let mut v261: bool;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v317: R<1>;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v270: u32;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: bool;
	let mut v320: bool;
	let mut v222: u32;
	let mut v226: u32;
	let mut v227: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v281: u32;
	let mut v286: u32;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v370: R<1>;
	let mut v371: u32;
	let mut v247: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v329: u32;
	let mut v333: u32;
	let mut v334: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v340: u32;
	let mut v342: bool;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v372: bool;
	let mut v252: R<1>;
	let mut v254: u32;
	let mut v306: u32;
	let mut v347: bool;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v381: u32;
	let mut v385: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v415: bool;
	let mut v314: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v430: u32;
	let mut v433: u32;
	let mut v437: u32;
	let mut v441: u32;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v367: u32;
	let mut v402: u32;
	let mut v450: bool;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v591: R<1>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v600: R<1>;
	let mut v601: R<2>;
	let mut v602: R<2>;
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
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v474: bool;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v617: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v587: u32;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v487: u32;
	let mut v491: u32;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v506: u32;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: u32;
	let mut v634: u32;
	let mut v637: u32;
	let mut v641: u32;
	let mut v645: u32;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v653: R<1>;
	let mut v654: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v659: u64;
	let mut v661: i64;
	let mut v662: R<2>;
	let mut v664: i32;
	let mut v666: u32;
	let mut v669: i64;
	let mut v670: R<2>;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v698: bool;
	let mut v715: R<1>;
	let mut v716: u32;
	let mut v717: R<1>;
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
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v1060: u64;
	let mut v1062: u32;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: bool;
	let mut v584: u32;
	let mut v536: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v728: bool;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v1070: u64;
	let mut v547: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v1018: u32;
	let mut v561: u32;
	let mut v565: u32;
	let mut v566: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v736: u32;
	let mut v741: u32;
	let mut v745: u32;
	let mut v746: u32;
	let mut v750: u32;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v765: u32;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: u32;
	let mut v572: bool;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v581: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v796: u64;
	let mut v797: u32;
	let mut v800: R<1>;
	let mut v801: u32;
	let mut v802: R<1>;
	let mut v1015: u32;
	let mut v803: bool;
	let mut v828: bool;
	let mut v805: R<1>;
	let mut v832: R<1>;
	let mut v835: R<1>;
	let mut v806: R<1>;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v820: u64;
	let mut v821: u32;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: u32;
	let mut v826: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v864: R<1>;
	let mut v866: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v840: bool;
	let mut v936: R<1>;
	let mut v937: u32;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v881: R<1>;
	let mut v883: R<1>;
	let mut v888: bool;
	let mut v848: u32;
	let mut v850: R<1>;
	let mut v853: R<1>;
	let mut v940: bool;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v890: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: bool;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v903: bool;
	let mut v904: R<1>;
	let mut v907: R<1>;
	let mut v860: u32;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v975: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v984: R<1>;
	let mut v985: u32;
	let mut v986: u32;
	let mut v987: bool;
	let mut v988: R<1>;
	let mut v991: R<1>;
	let mut v1007: R<1>;
	let mut v1009: R<2>;
	let mut v1010: R<1>;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: bool;
	let mut v1004: u32;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v88 = 0i64;
	v91 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3 as u64)) as *const u32).read_unaligned();
	v95 = (cx.fp as u64).wrapping_add(7936);
	v96 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v98 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v98 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	core::ptr::copy((v96 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	v101 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v101 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v105 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v101);
			v109 = a1.wrapping_add((((v101.wrapping_mul(v91) as u64)).wrapping_mul(4u64)));
			v112 = a2.wrapping_add(((v101.wrapping_mul(v93) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = a4.wrapping_add(v118);
			v120 = a5.wrapping_add(v118);
			v123 = add_r(splat(a27.wrapping_sub(v105).wrapping_mul(8u32) as u32), a28);
			v128 = (((v119.wrapping_add((((0u32.wrapping_add(v94) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v123, splat(v128 as u32));
			v130 = v129;
			v131 = bic_r(v28, v130);
			v132 = any(&v131);
			if v132 {
				'b8: {
					v135 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v136 = (v135 != 0u32);
					if v136 {
						v151 = splat(if v136 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v147 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v149 = bsl_r(v131, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v151 = v149;
						break 'b8;
					}
				}
				v152 = bsl_r(v131, v151, v129);
				v139 = v152;
				break 'b7;
			} else {
				v139 = v129;
				break 'b7;
			}
		}
		v140 = v139;
		v141 = and_r(v28, v140);
		v142 = bic_r(v28, v141);
		v143 = any(&v142);
		if v143 {
			v155 = cne_r(v123, splat(0u32 as u32));
			v156 = and_r(v142, v155);
			v157 = orr_r(v141, v156);
			v158 = bic_r(v142, v157);
			v159 = any(&v158);
			if v159 {
				v162 = (cx.fp as u64).wrapping_add(26624);
				i798404389f09bf9b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v112);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				v167 = (((v162.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v169 = (((v109.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v169);
				v171 = i409ae13297ac7cd4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v112);
				v173 = (((v170.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v175 = (((v170.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v177 = (((v170.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v178 = v170.wrapping_add(504u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				(v182, v183, v184) = (v158, 0u32, splat(v58 as u32));
				'l13: loop {
					'b18: {
						v185 = any(&v182);
						if v185 {
							v188 = splat(if ((v183 < v171)) { u32::MAX } else { 0 });
							v189 = and_r(v182, v188);
							v190 = any(&v189);
							if v190 {
								'b23: {
									v194 = 1200u32.wrapping_add(16u32.wrapping_mul(v183));
									v197 = (((v170.wrapping_add(((v194 as u64))) as u64)) as *const u32).read_unaligned();
									v201 = (((v170.wrapping_add(((v194.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v205 = (((v170.wrapping_add(((v194.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v206 = (v205 == 0u32);
									if v206 {
										v210 = bsl_r(v189, splat(if ((v201 > 0u32)) { u32::MAX } else { 0 }), splat(if v206 { u32::MAX } else { 0 }));
										v213 = v210;
										break 'b23;
									} else {
										v213 = splat(if v206 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v214 = v213;
									v215 = and_r(v189, v214);
									v216 = any(&v215);
									if v216 {
										'b40: {
											v222 = (((v170.wrapping_add(((v177.wrapping_add(4u32.wrapping_mul(v197)) as u64))) as u64)) as *const u32).read_unaligned();
											v226 = (((v170.wrapping_add(((v222.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v227 = (v226 != 0u32);
											v228 = splat(if v227 { u32::MAX } else { 0 });
											v229 = and_r(v215, v228);
											v230 = any(&v229);
											if v230 {
												v247 = i06550a3b0b7c5cad(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v229, v170, v222);
												v248 = bsl_r(v229, splat(if v247 { u32::MAX } else { 0 }), splat(if v227 { u32::MAX } else { 0 }));
												v251 = v248;
												break 'b40;
											} else {
												v251 = splat(if v227 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v252 = bsl_r(v215, v251, splat(if false { u32::MAX } else { 0 }));
										v233 = v252;
										break 'b35;
									} else {
										v233 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v236 = v170.wrapping_add(((v194.wrapping_add(8u32) as u64)));
								v237 = v233;
								v238 = and_r(v189, v237);
								v239 = bic_r(v189, v237);
								v241 = bsl_r(v239, splat(0u32 as u32), bsl_r(v238, splat(1u32 as u32), v184));
								v242 = (words1(v241)[first(&v189) & 7] as u32);
								(((v236 as u64)) as *mut u32).write_unaligned(v242);
								v244 = bic_r(v189, v157);
								v245 = any(&v244);
								if v245 {
									v254 = v183.wrapping_add(1u32);
									(v182, v183, v184) = (v244, v254, v241);
									continue 'l13;
								} else {
									(v257, v258, v259, v260) = (v158, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b18;
								}
							} else {
								(v257, v258, v259, v260) = (v158, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b18;
							}
						} else {
							(v257, v258, v259, v260) = (v158, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v261 = any(&v257);
							if v261 {
								v264 = splat(if ((v258 < v171)) { u32::MAX } else { 0 });
								v265 = and_r(v257, v264);
								v266 = any(&v265);
								if v266 {
									'b36: {
										v270 = 1200u32.wrapping_add(16u32.wrapping_mul(v258));
										v273 = v170.wrapping_add(((v270.wrapping_add(8u32) as u64)));
										v274 = (((v273 as u64)) as *const u32).read_unaligned();
										v276 = (((v274 & 1u32)) != 0u32);
										if v276 {
											v281 = (((v170.wrapping_add(((v270 as u64))) as u64)) as *const u32).read_unaligned();
											v286 = (((v170.wrapping_add(((v177.wrapping_add(4u32.wrapping_mul(v281)) as u64))) as u64)) as *const u32).read_unaligned();
											v290 = (((v170.wrapping_add(((v286.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v291 = bsl_r(v265, splat(v290 as u32), v259);
											v292 = v290;
											v293 = i31554fa0fdc4d050(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v265, v170, v171, v177, v292, v292);
											v294 = bsl_r(v265, splat(if v293 { u32::MAX } else { 0 }), v260);
											v295 = v293;
											v296 = bsl_r(v265, splat(if v295 { u32::MAX } else { 0 }), splat(if v276 { u32::MAX } else { 0 }));
											(v299, v300, v301) = (v296, v291, v294);
											break 'b36;
										} else {
											(v299, v300, v301) = (splat(if v276 { u32::MAX } else { 0 }), v259, v260);
											break 'b36;
										}
									}
									'b49: {
										v302 = v299;
										v303 = and_r(v265, v302);
										v304 = any(&v303);
										if v304 {
											v306 = (((v273 as u64)) as *const u32).read_unaligned();
											(((v273 as u64)) as *mut u32).write_unaligned(((v306 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v311 = bic_r(v265, v157);
									v312 = any(&v311);
									if v312 {
										v314 = v258.wrapping_add(1u32);
										(v257, v258, v259, v260) = (v311, v314, v300, v301);
										continue 'l18;
									} else {
										(v317, v318, v319) = (v158, 0u32, splat(if v71 { u32::MAX } else { 0 }));
										break 'b26;
									}
								} else {
									(v317, v318, v319) = (v158, 0u32, splat(if v71 { u32::MAX } else { 0 }));
									break 'b26;
								}
							} else {
								(v317, v318, v319) = (v158, 0u32, splat(if v71 { u32::MAX } else { 0 }));
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v320 = any(&v317);
								if v320 {
									v323 = splat(if ((v318 < v171)) { u32::MAX } else { 0 });
									v324 = and_r(v317, v323);
									v325 = any(&v324);
									if v325 {
										'b50: {
											v329 = 1200u32.wrapping_add(16u32.wrapping_mul(v318));
											v333 = (((v170.wrapping_add(((v329.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v334 = (v333 == 0u32);
											v335 = splat(if v334 { u32::MAX } else { 0 });
											v336 = and_r(v324, v335);
											v340 = (((base_on(&v336, (v170.wrapping_add(((v329.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v342 = (v334 & ((v340 > 0u32)));
											v343 = bsl_r(v324, splat(if v342 { u32::MAX } else { 0 }), v319);
											v344 = v342;
											if v344 {
												v347 = ifc154baf5920aa0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v324, v170, v171, v177, v318);
												v348 = bsl_r(v324, splat(if v347 { u32::MAX } else { 0 }), splat(if v344 { u32::MAX } else { 0 }));
												v351 = v348;
												break 'b50;
											} else {
												v351 = splat(if v344 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v352 = v351;
											v353 = and_r(v324, v352);
											v354 = any(&v353);
											if v354 {
												v358 = v170.wrapping_add(((v329.wrapping_add(8u32) as u64)));
												v359 = (((v358 as u64)) as *const u32).read_unaligned();
												(((v358 as u64)) as *mut u32).write_unaligned(((v359 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v364 = bic_r(v324, v157);
										v365 = any(&v364);
										if v365 {
											v367 = v318.wrapping_add(1u32);
											(v317, v318, v319) = (v364, v367, v343);
											continue 'l26;
										} else {
											(v370, v371) = (v158, 0u32);
											break 'b39;
										}
									} else {
										(v370, v371) = (v158, 0u32);
										break 'b39;
									}
								} else {
									(v370, v371) = (v158, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v372 = any(&v370);
									if v372 {
										v375 = splat(if ((v371 < v171)) { u32::MAX } else { 0 });
										v376 = and_r(v370, v375);
										v377 = any(&v376);
										if v377 {
											'b63: {
												v381 = 1200u32.wrapping_add(16u32.wrapping_mul(v371));
												v385 = (((v170.wrapping_add(((v381.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v388 = splat(if ((((v385 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v389 = and_r(v376, v388);
												v390 = any(&v389);
												if v390 {
													(((v170.wrapping_add(((v381.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v399 = bic_r(v376, v157);
											v400 = any(&v399);
											if v400 {
												v402 = v371.wrapping_add(1u32);
												(v370, v371) = (v399, v402);
												continue 'l39;
											} else {
												(v405, v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v158, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v405, v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v158, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v405, v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v158, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v415 = any(&v405);
										if v415 {
											v424 = splat(if ((v406 < v171)) { u32::MAX } else { 0 });
											v425 = and_r(v405, v424);
											v426 = any(&v425);
											if v426 {
												'b76: {
													v430 = 1200u32.wrapping_add(16u32.wrapping_mul(v406));
													v433 = (((v170.wrapping_add(((v430 as u64))) as u64)) as *const u32).read_unaligned();
													v437 = (((v170.wrapping_add(((v430.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v441 = (((v170.wrapping_add(((v430.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v443 = splat(if ((v441 != 0u32)) { u32::MAX } else { 0 });
													v444 = and_r(v425, v443);
													v445 = bic_r(v425, v444);
													v446 = bic_r(v445, v157);
													v447 = any(&v446);
													if v447 {
														v450 = i48d3091e30572c3d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v446, v170, v171, v177, v406);
														(v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v446, 0u32, v407, v408, v409, v410, v411, v412, v413, v414);
														'l75: loop {
															v474 = any(&v464);
															if v474 {
																v477 = splat(if ((v465 < v437)) { u32::MAX } else { 0 });
																v478 = and_r(v464, v477);
																v479 = any(&v478);
																if v479 {
																	'b101: {
																		'b97: {
																			v487 = (((v170.wrapping_add(((v177.wrapping_add(4u32.wrapping_mul(v433.wrapping_add(v465))) as u64))) as u64)) as *const u32).read_unaligned();
																			v491 = (((v170.wrapping_add(((v487.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v493 = splat(if ((v491 == 0u32)) { u32::MAX } else { 0 });
																			v494 = and_r(v478, v493);
																			v495 = bsl_r(v494, splat(0u32 as u32), v466);
																			v496 = bic_r(v478, v494);
																			v498 = splat(if ((v491 == 2u32)) { u32::MAX } else { 0 });
																			v499 = and_r(v496, v498);
																			v500 = bsl_r(v499, splat(3u32 as u32), v495);
																			v501 = orr_r(v494, v499);
																			v502 = bic_r(v496, v501);
																			v506 = (((base_on(&v502, (v170.wrapping_add(((v487.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v508 = splat(if ((v506 == 4294967295u32)) { u32::MAX } else { 0 });
																			v509 = and_r(v502, v508);
																			v510 = bic_r(v502, v508);
																			v512 = bsl_r(v510, splat(2u32 as u32), bsl_r(v509, splat(1u32 as u32), v467));
																			v513 = bsl_r(v502, v512, v500);
																			v514 = (words1(v513)[first(&v478) & 7] as u32);
																			if v450 {
																				if ((v514 == 3u32)) {
																					(v523, v524, v525, v526, v527, v528) = (v468, v469, v470, v471, v472, v473);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v479 {
																			'b115: {
																				if ((v514 == 0u32)) {
																					v536 = bsl_r(v478, add_r(v468, splat(1u32 as u32)), v468);
																					(v540, v541, v542, v543) = (v536, v469, v470, v471);
																					break 'b115;
																				} else {
																					if ((v514 == 1u32)) {
																						v547 = bsl_r(v478, add_r(v469, splat(1u32 as u32)), v469);
																						(v540, v541, v542, v543) = (v468, v547, v470, v471);
																						break 'b115;
																					} else {
																						if ((v514 == 2u32)) {
																							v552 = bsl_r(v478, add_r(v470, splat(1u32 as u32)), v470);
																							(v540, v541, v542, v543) = (v468, v469, v552, v471);
																							break 'b115;
																						} else {
																							v555 = bsl_r(v478, add_r(v471, splat(1u32 as u32)), v471);
																							(v540, v541, v542, v543) = (v468, v469, v470, v555);
																							break 'b115;
																						}
																					}
																				}
																			}
																			if ((v514 == 2u32)) {
																				'b132: {
																					v561 = (((v170.wrapping_add(((v487.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v565 = (((v170.wrapping_add(((v487.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v566 = (v561 == v565);
																					v567 = splat(if v566 { u32::MAX } else { 0 });
																					v568 = bic_r(v478, v567);
																					v569 = any(&v568);
																					if v569 {
																						v572 = i31554fa0fdc4d050(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v568, v170, v171, v177, v561, v565);
																						v573 = bsl_r(v568, splat(if v572 { u32::MAX } else { 0 }), splat(if v566 { u32::MAX } else { 0 }));
																						v576 = v573;
																						break 'b132;
																					} else {
																						v576 = splat(if v566 { u32::MAX } else { 0 });
																						break 'b132;
																					}
																				}
																				v577 = bsl_r(v478, v576, v472);
																				v578 = (words1(v577)[first(&v478) & 7] != 0);
																				if v578 {
																					v581 = bsl_r(v478, add_r(v473, splat(1u32 as u32)), v473);
																					(v523, v524, v525, v526, v527, v528) = (v540, v541, v542, v543, v577, v581);
																					break 'b101;
																				} else {
																					(v523, v524, v525, v526, v527, v528) = (v540, v541, v542, v543, v577, v473);
																					break 'b101;
																				}
																			} else {
																				(v523, v524, v525, v526, v527, v528) = (v540, v541, v542, v543, v472, v473);
																				break 'b101;
																			}
																		} else {
																			(v523, v524, v525, v526, v527, v528) = (v468, v469, v470, v471, v472, v473);
																			break 'b101;
																		}
																	}
																	v529 = bic_r(v478, v157);
																	v530 = any(&v529);
																	if v530 {
																		v584 = v465.wrapping_add(1u32);
																		(v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v529, v584, v513, v512, v523, v524, v525, v526, v527, v528);
																		continue 'l75;
																	} else {
																		(v453, v454, v455, v456, v457, v458, v459, v460) = (v513, v512, v523, v524, v525, v526, v527, v528);
																		break 'b76;
																	}
																} else {
																	(v453, v454, v455, v456, v457, v458, v459, v460) = (v466, v467, v468, v469, v470, v471, v472, v473);
																	break 'b76;
																}
															} else {
																(v453, v454, v455, v456, v457, v458, v459, v460) = (v466, v467, v468, v469, v470, v471, v472, v473);
																break 'b76;
															}
														}
													} else {
														(v453, v454, v455, v456, v457, v458, v459, v460) = (v407, v408, v409, v410, v411, v412, v413, v414);
														break 'b76;
													}
												}
												v461 = bic_r(v425, v157);
												v462 = any(&v461);
												if v462 {
													v587 = v406.wrapping_add(1u32);
													(v405, v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v461, v587, v453, v454, v455, v456, v457, v458, v459, v460);
													continue 'l53;
												} else {
													(v417, v418, v419, v420, v421) = (v455, v456, v457, v460, v458);
													break 'b66;
												}
											} else {
												(v417, v418, v419, v420, v421) = (v409, v410, v411, v414, v412);
												break 'b66;
											}
										} else {
											(v417, v418, v419, v420, v421) = (v409, v410, v411, v414, v412);
											break 'b66;
										}
									}
									if v159 {
										v591 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v417));
										v593 = add_r(v591, mul_r(splat(4u32 as u32), v418));
										v595 = add_r(v593, mul_r(splat(4u32 as u32), v419));
										(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616) = (v158, 0u32, splat(0u32 as u32), splat64(v88 as u64), splat64(v88 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32), v420, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v617 = any(&v598);
												if v617 {
													v628 = splat(if ((v599 < v171)) { u32::MAX } else { 0 });
													v629 = and_r(v598, v628);
													v630 = any(&v629);
													if v630 {
														'b98: {
															v634 = 1200u32.wrapping_add(16u32.wrapping_mul(v599));
															v637 = (((v170.wrapping_add(((v634 as u64))) as u64)) as *const u32).read_unaligned();
															v641 = (((v170.wrapping_add(((v634.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v645 = (((v170.wrapping_add(((v634.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v647 = splat(if ((v645 != 0u32)) { u32::MAX } else { 0 });
															v648 = and_r(v629, v647);
															v649 = any(&v648);
															if v649 {
																v653 = bsl_r(v648, add_r(v600, splat(1u32 as u32)), v600);
																v654 = (cx.fp as u64).wrapping_add(45568);
																core::ptr::copy((v95 as u64) as *const u8, (v654 as u64) as *mut u8, 176);
																v656 = i3002f9cd48532301(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v167, v599);
																v657 = (cx.fp as u64).wrapping_add(51968);
																if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v656);
																v659 = (cx.fp as u64).wrapping_add(64000);
																core::ptr::copy((v659 as u64) as *const u8, (v657 as u64) as *mut u8, 80);
																v661 = i4b91373c10531201(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v657, v599, 0u32);
																v662 = bsl_w(v648, splat64(v661 as u64), v601);
																v664 = (words1((lo::<1, 2>(v662)))[first(&v648) & 7] as i32);
																core::ptr::copy((v95 as u64) as *const u8, (v654 as u64) as *mut u8, 176);
																v666 = i3002f9cd48532301(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v167, v599);
																if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v666);
																core::ptr::copy((v659 as u64) as *const u8, (v657 as u64) as *mut u8, 80);
																v669 = i4b91373c10531201(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v657, v599, 1u32);
																v670 = bsl_w(v648, splat64(v669 as u64), v602);
																v672 = (words1((lo::<1, 2>(v670)))[first(&v648) & 7] as u32);
																v673 = ceq_r(v603, splat(0u32 as u32));
																v675 = orr_r(v673, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v664 as u32).0[r]), vreinterpretq_s32_u32(v604.0[r])))));
																v676 = ceq_r(splat(v664 as u32), v604);
																v680 = orr_r(v675, and_r(v676, clt_r(splat(v672 as u32), v605)));
																v681 = and_r(v648, v680);
																v682 = bsl_r(v681, splat(v664 as u32), v604);
																v683 = bsl_r(v681, splat(v672 as u32), v605);
																v684 = bsl_r(v681, splat(v645 as u32), v603);
																(v687, v688, v689, v690, v691, v692, v693) = (v648, v653, v662, v670, v684, v682, v683);
																break 'b98;
															} else {
																(v687, v688, v689, v690, v691, v692, v693) = (v60, v600, v601, v602, v603, v604, v605);
																break 'b98;
															}
														}
														'b112: {
															v694 = bic_r(v629, v687);
															v695 = bic_r(v694, v157);
															v696 = any(&v695);
															if v696 {
																v698 = i48d3091e30572c3d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v695, v170, v171, v177, v599);
																(v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v695, 0u32, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616);
																'l111: loop {
																	v728 = any(&v715);
																	if v728 {
																		v731 = splat(if ((v716 < v641)) { u32::MAX } else { 0 });
																		v732 = and_r(v715, v731);
																		v733 = any(&v732);
																		if v733 {
																			'b138: {
																				'b135: {
																					v736 = v637.wrapping_add(v716);
																					v741 = (((v170.wrapping_add(((v177.wrapping_add(4u32.wrapping_mul(v736)) as u64))) as u64)) as *const u32).read_unaligned();
																					v745 = (((v170.wrapping_add(((v741.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v746 = v741.wrapping_add(48u32);
																					v750 = (((v170.wrapping_add(((v741.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v752 = splat(if ((v750 == 0u32)) { u32::MAX } else { 0 });
																					v753 = and_r(v732, v752);
																					v754 = bsl_r(v753, splat(0u32 as u32), v717);
																					v755 = bic_r(v732, v753);
																					v757 = splat(if ((v750 == 2u32)) { u32::MAX } else { 0 });
																					v758 = and_r(v755, v757);
																					v759 = bsl_r(v758, splat(3u32 as u32), v754);
																					v760 = orr_r(v753, v758);
																					v761 = bic_r(v755, v760);
																					v765 = (((base_on(&v761, (v170.wrapping_add(((v741.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v767 = splat(if ((v765 == 4294967295u32)) { u32::MAX } else { 0 });
																					v768 = and_r(v761, v767);
																					v769 = bic_r(v761, v767);
																					v771 = bsl_r(v769, splat(2u32 as u32), bsl_r(v768, splat(1u32 as u32), v718));
																					v772 = bsl_r(v761, v771, v759);
																					v773 = (words1(v772)[first(&v732) & 7] as u32);
																					if v698 {
																						if ((v773 == 3u32)) {
																							(v782, v783, v784, v785, v786, v787, v788, v789, v790) = (v719, v720, v721, v722, v723, v724, v725, v726, v727);
																							break 'b138;
																						} else {
																							break 'b135;
																						}
																					} else {
																						break 'b135;
																					}
																				}
																				if v733 {
																					v796 = v170.wrapping_add(((v741.wrapping_add(8u32) as u64)));
																					v797 = (((v796 as u64)) as *const u32).read_unaligned();
																					(v800, v801, v802) = (v732, 0u32, splat(4294967295u32 as u32));
																					'l143: loop {
																						'b148: {
																							v803 = any(&v800);
																							if v803 {
																								'b149: {
																									v828 = (v801 < 8u32);
																									if v828 {
																										v832 = bsl_r(v800, ceq_r(v802, splat(4294967295u32 as u32)), splat(if v828 { u32::MAX } else { 0 }));
																										v835 = v832;
																										break 'b149;
																									} else {
																										v835 = splat(if v828 { u32::MAX } else { 0 });
																										break 'b149;
																									}
																								}
																								v836 = v835;
																								v837 = and_r(v800, v836);
																								v838 = any(&v837);
																								if v838 {
																									'b162: {
																										v840 = (v797 != 0u32);
																										if v840 {
																											v848 = (((v170.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v801))) as u64))) as u64)) as *const u32).read_unaligned();
																											v850 = bsl_r(v837, splat(if ((v848 == v797)) { u32::MAX } else { 0 }), splat(if v840 { u32::MAX } else { 0 }));
																											v853 = v850;
																											break 'b162;
																										} else {
																											v853 = splat(if v840 { u32::MAX } else { 0 });
																											break 'b162;
																										}
																									}
																									v854 = v853;
																									v855 = and_r(v837, v854);
																									v856 = bsl_r(v855, splat(v801 as u32), v802);
																									v857 = bic_r(v837, v157);
																									v858 = any(&v857);
																									if v858 {
																										v860 = v801.wrapping_add(1u32);
																										(v800, v801, v802) = (v857, v860, v856);
																										continue 'l143;
																									} else {
																										v805 = v856;
																										break 'b148;
																									}
																								} else {
																									v805 = v802;
																									break 'b148;
																								}
																							} else {
																								v805 = v802;
																								break 'b148;
																							}
																						}
																						'b154: {
																							v806 = bic_r(v732, v157);
																							if any(&v806) { (((v170.wrapping_add(((v741.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v805)[last(&v806)] as u32)); }
																							v811 = ceq_r(v805, splat(4294967295u32 as u32));
																							v812 = (v773 == 0u32);
																							v814 = and_r(v811, splat(if v812 { u32::MAX } else { 0 }));
																							v815 = and_r(v806, v814);
																							v817 = bsl_r(v815, add_r(v719, splat(1u32 as u32)), v719);
																							v820 = v170.wrapping_add(((v741.wrapping_add(28u32) as u64)));
																							v821 = (((base_on(&v806, (v820 as u64)) as u64)) as *const u32).read_unaligned();
																							v823 = cgt_r(splat(v821 as u32), v720);
																							v824 = and_r(v806, v823);
																							v825 = (((base_on(&v824, (v820 as u64)) as u64)) as *const u32).read_unaligned();
																							v826 = bsl_r(v824, splat(v825 as u32), v720);
																							if v812 {
																								v864 = bsl_r(v806, add_r(v721, splat(1u32 as u32)), v721);
																								v866 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v721));
																								{ let i = words1(v866); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v873, v874, v875, v876, v877, v878) = (v864, v722, v723, v724, v725, v726);
																								break 'b154;
																							} else {
																								if ((v773 == 1u32)) {
																									v881 = bsl_r(v806, add_r(v722, splat(1u32 as u32)), v722);
																									v883 = add_r(v591, mul_r(splat(4u32 as u32), v722));
																									{ let i = words1(v883); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v873, v874, v875, v876, v877, v878) = (v721, v881, v723, v724, v725, v726);
																									break 'b154;
																								} else {
																									'b167: {
																										v888 = (v773 == 2u32);
																										if v888 {
																											'b173: {
																												v895 = (((base_on(&v806, (v170.wrapping_add(((v746.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v896 = (((base_on(&v806, (v796 as u64)) as u64)) as *const u32).read_unaligned();
																												v897 = (v895 == v896);
																												v898 = splat(if v897 { u32::MAX } else { 0 });
																												v899 = bic_r(v806, v898);
																												v900 = any(&v899);
																												if v900 {
																													v903 = i31554fa0fdc4d050(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v899, v170, v171, v177, v895, v896);
																													v904 = bsl_r(v899, splat(if v903 { u32::MAX } else { 0 }), splat(if v897 { u32::MAX } else { 0 }));
																													v907 = v904;
																													break 'b173;
																												} else {
																													v907 = splat(if v897 { u32::MAX } else { 0 });
																													break 'b173;
																												}
																											}
																											v908 = bsl_r(v806, v907, v723);
																											v909 = (words1(v908)[first(&v806) & 7] != 0);
																											if v909 {
																												v912 = bsl_r(v806, add_r(v724, splat(1u32 as u32)), v724);
																												v914 = add_r(v593, mul_r(splat(4u32 as u32), v724));
																												{ let i = words1(v914); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v873, v874, v875, v876, v877, v878) = (v721, v722, v908, v912, v725, v726);
																												break 'b154;
																											} else {
																												v890 = v908;
																												break 'b167;
																											}
																										} else {
																											v890 = v723;
																											break 'b167;
																										}
																									}
																									if v888 {
																										v921 = bsl_r(v806, add_r(v725, splat(1u32 as u32)), v725);
																										v923 = add_r(v593, mul_r(splat(4u32 as u32), v725));
																										{ let i = words1(v923); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v873, v874, v875, v876, v877, v878) = (v721, v722, v890, v724, v921, v726);
																										break 'b154;
																									} else {
																										v929 = bsl_r(v806, add_r(v726, splat(1u32 as u32)), v726);
																										v931 = add_r(v595, mul_r(splat(4u32 as u32), v726));
																										{ let i = words1(v931); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v873, v874, v875, v876, v877, v878) = (v721, v722, v890, v724, v725, v929);
																										break 'b154;
																									}
																								}
																							}
																						}
																						(v936, v937, v938, v939) = (v806, 0u32, splat(v746 as u32), v727);
																						'l159: loop {
																							'b172: {
																								v940 = any(&v936);
																								if v940 {
																									v946 = splat(if ((v937 < v745)) { u32::MAX } else { 0 });
																									v947 = and_r(v936, v946);
																									v948 = any(&v947);
																									if v948 {
																										'b182: {
																											v953 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v938), 1);
																											v954 = add_r(v938, splat(4u32 as u32));
																											v957 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v954), 1);
																											v958 = add_r(v938, splat(8u32 as u32));
																											v961 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v958), 1);
																											v962 = add_r(v938, splat(12u32 as u32));
																											v965 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v962), 1);
																											v966 = add_r(v938, splat(28u32 as u32));
																											v969 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v947, v966), 1);
																											v970 = cne_r(v953, splat(5u32 as u32));
																											v972 = and_r(v970, cne_r(v953, splat(7u32 as u32)));
																											v975 = and_r(v972, ceq_r(and_r(v965, splat(255u32 as u32)), splat(255u32 as u32)));
																											v977 = and_r(v975, cne_r(v969, splat(0u32 as u32)));
																											v978 = v977;
																											v979 = and_r(v947, v978);
																											v980 = any(&v979);
																											if v980 {
																												v984 = orr_r(v961, R(core::array::from_fn(|r| vshlq_u32(v969.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v985 = (words1(v957)[first(&v979) & 7] as u32);
																												v986 = (words1(v984)[first(&v979) & 7] as u32);
																												v987 = i303887a79701027f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v979, v170, v173, v175, v985, v986);
																												v988 = bsl_r(v979, splat(if v987 { u32::MAX } else { 0 }), v977);
																												v991 = v988;
																												break 'b182;
																											} else {
																												v991 = v977;
																												break 'b182;
																											}
																										}
																										v992 = v991;
																										v993 = and_r(v947, v992);
																										v995 = bsl_r(v993, add_r(v939, splat(1u32 as u32)), v939);
																										v1000 = bsl_r(v947, add_r(v938, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v961)))), v938);
																										v1001 = bic_r(v947, v157);
																										v1002 = any(&v1001);
																										if v1002 {
																											v1004 = v937.wrapping_add(1u32);
																											(v936, v937, v938, v939) = (v1001, v1004, v1000, v995);
																											continue 'l159;
																										} else {
																											(v942, v943) = (v1000, v995);
																											break 'b172;
																										}
																									} else {
																										(v942, v943) = (v938, v939);
																										break 'b172;
																									}
																								} else {
																									(v942, v943) = (v938, v939);
																									break 'b172;
																								}
																							}
																							if v698 {
																								v1007 = add_r(v942, splat(12u32 as u32));
																								v1009 = add64(splat64(v170 as u64), cat_w(v1007, R([vdupq_n_u32(0); 1])));
																								v1010 = ld_u32(base_on(&v806, 0u64.wrapping_add((v170 as u64))), ix_on(v806, v1007), 1);
																								{ let i = words1(v1007); stj_u32(v806, orr_r(v1010, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v782, v783, v784, v785, v786, v787, v788, v789, v790) = (v817, v826, v873, v874, v875, v876, v877, v878, v943);
																								break 'b138;
																							} else {
																								(v782, v783, v784, v785, v786, v787, v788, v789, v790) = (v817, v826, v873, v874, v875, v876, v877, v878, v943);
																								break 'b138;
																							}
																						}
																					}
																				} else {
																					(v782, v783, v784, v785, v786, v787, v788, v789, v790) = (v719, v720, v721, v722, v723, v724, v725, v726, v727);
																					break 'b138;
																				}
																			}
																			v791 = bic_r(v732, v157);
																			v792 = any(&v791);
																			if v792 {
																				v1015 = v716.wrapping_add(1u32);
																				(v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v791, v1015, v772, v771, v782, v783, v784, v785, v786, v787, v788, v789, v790);
																				continue 'l111;
																			} else {
																				(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711) = (v772, v771, v782, v783, v784, v785, v786, v787, v788, v789, v790);
																				break 'b112;
																			}
																		} else {
																			(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711) = (v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
																			break 'b112;
																		}
																	} else {
																		(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711) = (v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
																		break 'b112;
																	}
																}
															} else {
																(v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711) = (v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616);
																break 'b112;
															}
														}
														v712 = bic_r(v629, v157);
														v713 = any(&v712);
														if v713 {
															v1018 = v599.wrapping_add(1u32);
															(v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616) = (v712, v1018, v688, v689, v690, v691, v692, v693, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711);
															continue 'l77;
														} else {
															(v619, v620, v621, v622, v623, v624, v625) = (v711, v688, v704, v703, v691, v692, v693);
															break 'b88;
														}
													} else {
														(v619, v620, v621, v622, v623, v624, v625) = (v616, v600, v609, v608, v603, v604, v605);
														break 'b88;
													}
												} else {
													(v619, v620, v621, v622, v623, v624, v625) = (v616, v600, v609, v608, v603, v604, v605);
													break 'b88;
												}
											}
											if v159 {
												'b106: {
													(((v170.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v619)[last(&v158)] as u32));
													(((v170.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v620)[last(&v158)] as u32));
													(((v170.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v621)[last(&v158)] as u32));
													(((v170.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v417)[last(&v158)] as u32));
													(((v178 as u64)) as *mut u32).write_unaligned(v179);
													(((v170.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v158)] as u32));
													(((v170.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v591)[last(&v158)] as u32));
													(((v170.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v419)[last(&v158)] as u32));
													(((v170.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v593)[last(&v158)] as u32));
													(((v170.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v158)] as u32));
													(((v170.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v158)] as u32));
													(((v170.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v622)[last(&v158)] as u32));
													(((v170.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v158)] as u32));
													v1047 = cne_r(v623, splat(0u32 as u32));
													v1048 = and_r(v158, v1047);
													v1049 = any(&v1048);
													if v1049 {
														(((v170.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v623)[last(&v1048)] as u32));
														(((v170.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v624)[last(&v1048)] as i32));
														(((v170.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v625)[last(&v1048)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v1060 = v120.wrapping_add(408u64);
												v1062 = (((v170.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1060 as u64)) as *mut u32).write_unaligned(v1062.wrapping_sub(320u32));
												v1066 = cne_r(v620, splat(0u32 as u32));
												v1067 = and_r(v158, v1066);
												v1068 = any(&v1067);
												if v1068 {
													v1070 = v120.wrapping_add(360u64);
													(((v1070 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v623))[last(&v1067)] as u32));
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

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id77b2c322b565293(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, splat(a2 as u32));
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = i668b8d372ddba4d6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = i6106bfb3111b479b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = i3f63bd7795caa5b1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, v52, v53);
					v55 = i668b8d372ddba4d6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = i6106bfb3111b479b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 1])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 1])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id80b6058deb5897b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14080);
		i60e8f92fcc1f51a9(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(22784);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (cx.fp as u64).wrapping_add(25088);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v12);
				v56 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (cx.fp as u64).wrapping_add(32000);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `enc_stats`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id84c47f1c32c1ca4(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v0: R<1>;
	let mut v28: i64;
	let mut v32: i64;
	let mut v36: u64;
	let mut v40: i64;
	let mut v44: u64;
	let mut v48: i64;
	let mut v52: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: i64;
	let mut v68: i64;
	let mut v72: i64;
	let mut v73: u64;
	v0 = k;
	v28 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	v32 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	v36 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	v40 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	v44 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	v52 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v60 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	v64 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	v68 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	v72 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	v73 = (cx.fp as u64).wrapping_add(3584);
	(((v73.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v28);
	(((v73.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v32);
	(((v73.wrapping_add(16u64) as u64)) as *mut i64).write_unaligned(v64);
	(((v73.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(v68);
	(((v73.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned(v72);
	(((v73.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v36);
	(((v73.wrapping_add(48u64) as u64)) as *mut i64).write_unaligned(v40);
	(((v73.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v44);
	(((v73.wrapping_add(64u64) as u64)) as *mut i64).write_unaligned(v48);
	(((v73.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v52);
	(((v73.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v56);
	(((v73.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	return ;
}

/// `ch_sj`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id84f29dfe2b2dcdb(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = i0f8cbd94f768ddcd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v6, a1);
	v8 = fla((cx.fp as u64).wrapping_add(14080), 80);
	if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v7);
	v10 = fla((cx.fp as u64).wrapping_add(26112), 80);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
	v12 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v8, a1, splat(3u32 as u32));
	return v12;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id864c69c1d3da8f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	v1 = k;
	v10 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i4fe43e6d8ebc1b10(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = iaa3ad4e45058ba0e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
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

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id87becf8ed2ddf58(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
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
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v119 = v67.wrapping_add(8u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v120);
				v123 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, ((v123 as u32)));
				ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v121, v125);
				v127 = (((v119 as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v127);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v58, v129);
				v132 = (((v130.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v128, v132);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id89b6fedbf5a10b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = if90b96f63ff7f142(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8a2af1ce088ae04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v44: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		i60e8f92fcc1f51a9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v17 = (((v11.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64).wrapping_add(20736);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v20);
		v22 = (cx.fp as u64).wrapping_add(22784);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v21, v17);
		v24 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			v37 = (cx.fp as u64).wrapping_add(25600);
			core::ptr::copy((v10 as u64) as *const u8, (v37 as u64) as *mut u8, 208);
			v39 = (cx.fp as u64).wrapping_add(25784);
			v40 = (((v39 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `order_open_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8c2dd4f43959317(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: bool;
	let mut v15: u32;
	let mut v16: u64;
	let mut v20: u32;
	'b3: {
		v0 = k;
		v8 = (cx.fp as u64).wrapping_add(12032);
		i8e44ba1bf66e7a7a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v10 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 144);
		v13 = ((((v8.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v15);
		if v13 {
			v20 = 0u32;
			break 'b3;
		} else {
			v20 = 1u32;
			break 'b3;
		}
	}
	return v20;
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8f8e1df8a5f769b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v15: R<1>;
	let mut v13: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b3: {
		v1 = k;
		if a3 {
			v11 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v15 = v11;
			break 'b3;
		} else {
			v13 = lda_u32(a1, v1);
			v15 = v13;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v17 = lda_u32(a1, v1);
			v22 = v17;
			break 'b6;
		} else {
			v20 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v22 = v20;
			break 'b6;
		}
	}
	'b9: {
		v23 = ifd9b72fb8f983f59(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v15, a4);
		v24 = ceq_r(v23, R([vdupq_n_u32(0); 1]));
		v25 = v24;
		v26 = bic_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ifd9b72fb8f983f59(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v26, a0, v22, a4);
			v30 = bsl_r(v26, v29, v24);
			v33 = v30;
			break 'b9;
		} else {
			v33 = v24;
			break 'b9;
		}
	}
	'b14: {
		v34 = v33;
		v35 = and_r(v1, v34);
		v36 = bic_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b15: {
				v39 = ifa5b26647c6ab7fd(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v36, a0, v15, a4);
				v40 = fla((cx.fp as u64).wrapping_add(14592), 80);
				i54afd32fcea5a12d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v36, a0, v39);
				v42 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v36, 80);
				v44 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v36, v40, a4, splat(a2 as u32));
				sta_u64(a5, v36, v44);
				v46 = lda_u64(a5, v36);
				v47 = (words1(v22)[first(&v36) & 7] as u32);
				v48 = i77564b11f98d404c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v36, a0, v47, a2, v46);
				v49 = ceq_r(v48, R([vdupq_n_u32(0); 1]));
				v50 = v49;
				v51 = and_r(v36, v50);
				v52 = any(&v51);
				if v52 {
					v57 = lda_u64(a5, v51);
					v58 = fla((cx.fp as u64).wrapping_add(14592), 352);
					v59 = fla((cx.fp as u64).wrapping_add(25856), 352);
					i61d06e415382f5e9(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v51, a0, v15, a2, v57);
					v61 = fla((cx.fp as u64).wrapping_add(67072), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67072), &v51, 352);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v51, 352);
					v64 = i35d615ecee6a5748(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v51, v58);
					v66 = bsl_r(v51, ceq_r(v64, a4), v49);
					v69 = v66;
					break 'b15;
				} else {
					v69 = v49;
					break 'b15;
				}
			}
			v70 = bsl_r(v36, v69, splat(if false { u32::MAX } else { 0 }));
			v55 = v70;
			break 'b14;
		} else {
			v55 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v55;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id90a8b60981a1164(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = if7412588b2f00c8c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = if7412588b2f00c8c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = ia56d081c6c969553(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `enc_sample`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id916a3f508364f1d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v41: u64;
	let mut v42: i64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v75: u64;
	let mut v101: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u32;
	let mut v94: u32;
	let mut v96: u32;
	let mut v80: bool;
	let mut v108: u32;
	let mut v208: u32;
	let mut v111: i64;
	let mut v115: i64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: i64;
	let mut v140: i64;
	let mut v146: i64;
	let mut v144: i64;
	let mut v148: i64;
	let mut v154: i64;
	let mut v152: i64;
	let mut v156: i64;
	let mut v162: i64;
	let mut v160: i64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v169: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v178: u32;
	let mut v181: u64;
	let mut v182: u64;
	let mut v185: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v193: bool;
	let mut v195: u32;
	let mut v198: u32;
	let mut v203: u32;
	'b4: {
		v2 = k;
		v29 = a0.wrapping_add(240u64);
		v30 = (((v29 as u64)) as *const u64).read_unaligned();
		v31 = (cx.fp as u64).wrapping_add(12544);
		v32 = (cx.fp as u64).wrapping_add(15360);
		id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v30, a4);
		v34 = (cx.fp as u64).wrapping_add(29696);
		core::ptr::copy((v34 as u64) as *const u8, (v32 as u64) as *mut u8, 88);
		core::ptr::copy((v32 as u64) as *const u8, (v31 as u64) as *mut u8, 88);
		(((v31 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v38 = (cx.fp as u64).wrapping_add(12552);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v38 as u64)) as *mut i64).write_unaligned(v39);
		v41 = (cx.fp as u64).wrapping_add(12560);
		v42 = (((v38 as u64)) as *const i64).read_unaligned();
		(((v41 as u64)) as *mut i64).write_unaligned(v42);
		v44 = v31.wrapping_add(40u64);
		v45 = (!0u64);
		v46 = (cx.fp as u64).wrapping_add(26624);
		v47 = v46.wrapping_add(0u64);
		(((v47 as u64)) as *mut u64).write_unaligned(v45);
		v49 = v46.wrapping_add(8u64);
		(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v51 = (cx.fp as u64).wrapping_add(18176);
		core::ptr::copy((v46 as u64) as *const u8, (v51 as u64) as *mut u8, 16);
		core::ptr::copy((v51 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
		v54 = v31.wrapping_add(56u64);
		(((v47 as u64)) as *mut u64).write_unaligned(0u64);
		(((v49 as u64)) as *mut i64).write_unaligned(v39);
		v57 = (cx.fp as u64).wrapping_add(18688);
		core::ptr::copy((v46 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
		core::ptr::copy((v57 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		v60 = (cx.fp as u64).wrapping_add(12616);
		(((v60 as u64)) as *mut u64).write_unaligned(0u64);
		v62 = (cx.fp as u64).wrapping_add(12624);
		(((v62 as u64)) as *mut u32).write_unaligned(0u32);
		v64 = (cx.fp as u64).wrapping_add(12628);
		v65 = i12eebd1f670b9aec(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		(((v64 as u64)) as *mut u32).write_unaligned(v65);
		if ((0u32 < a3)) {
			v69 = 0u32;
			'l3: loop {
				'b7: {
					v70 = v69.checked_div(128u32).unwrap_or(0);
					v71 = v70.wrapping_mul(128u32);
					v72 = v69.wrapping_add(256u32);
					v73 = (v72 < a3);
					if v73 {
						v101 = v72;
						break 'b7;
					} else {
						v101 = a3;
						break 'b7;
					}
				}
				'b11: {
					if ((v71 < v101)) {
						v82 = v70;
						'l10: loop {
							'b16: {
								v83 = (cx.fp as u64).wrapping_add(26112);
								core::ptr::copy((v29 as u64) as *const u8, (v83 as u64) as *mut u8, 104);
								v85 = (cx.fp as u64).wrapping_add(26148);
								v86 = (((v85 as u64)) as *const u32).read_unaligned();
								v87 = (cx.fp as u64).wrapping_add(26200);
								v88 = (((v87 as u64)) as *const u32).read_unaligned();
								v94 = v86.wrapping_add(a1.wrapping_mul(v88).wrapping_add(v82).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
								v96 = a3.wrapping_sub(v82.wrapping_mul(128u32));
								if ((128u32 < v96)) {
									v108 = 128u32;
									break 'b16;
								} else {
									v108 = v96;
									break 'b16;
								}
							}
							'b23: {
								v111 = (((v30.wrapping_add(((v94 as u64))) as u64)) as *const i64).read_unaligned();
								v115 = (((v30.wrapping_add(((v94.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v116 = (cx.fp as u64).wrapping_add(20736);
								v120 = (((v30.wrapping_add(((v94.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v116 as u64)) as *mut u64).write_unaligned(v120);
								v122 = (cx.fp as u64).wrapping_add(20744);
								v126 = (((v30.wrapping_add(((v94.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v122 as u64)) as *mut i64).write_unaligned(v126);
								v128 = (cx.fp as u64).wrapping_add(21248);
								v132 = (((v30.wrapping_add(((v94.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v128 as u64)) as *mut u64).write_unaligned(v132);
								v134 = (cx.fp as u64).wrapping_add(21256);
								v138 = (((v30.wrapping_add(((v94.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v134 as u64)) as *mut i64).write_unaligned(v138);
								v140 = (((v31 as u64)) as *const i64).read_unaligned();
								if ((v111 < v140)) {
									v146 = v111;
									break 'b23;
								} else {
									v144 = (((v31 as u64)) as *const i64).read_unaligned();
									v146 = v144;
									break 'b23;
								}
							}
							'b26: {
								(((v31 as u64)) as *mut i64).write_unaligned(v146);
								v148 = (((v38 as u64)) as *const i64).read_unaligned();
								if ((v115 > v148)) {
									v154 = v115;
									break 'b26;
								} else {
									v152 = (((v38 as u64)) as *const i64).read_unaligned();
									v154 = v152;
									break 'b26;
								}
							}
							'b29: {
								(((v38 as u64)) as *mut i64).write_unaligned(v154);
								v156 = (((v41 as u64)) as *const i64).read_unaligned();
								if ((v111 > v156)) {
									v162 = v111;
									break 'b29;
								} else {
									v160 = (((v41 as u64)) as *const i64).read_unaligned();
									v162 = v160;
									break 'b29;
								}
							}
							(((v41 as u64)) as *mut i64).write_unaligned(v162);
							v164 = (cx.fp as u64).wrapping_add(21760);
							i0f522c38f89e7f36(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v44, v116);
							v166 = (cx.fp as u64).wrapping_add(27648);
							core::ptr::copy((v166 as u64) as *const u8, (v164 as u64) as *mut u8, 16);
							core::ptr::copy((v164 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
							v169 = (cx.fp as u64).wrapping_add(22272);
							i467dd32f83b83a68(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, v128);
							core::ptr::copy((v166 as u64) as *const u8, (v169 as u64) as *mut u8, 16);
							core::ptr::copy((v169 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
							v176 = (((v30.wrapping_add(((v94.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
							v177 = (v176 & 65535u32);
							v178 = (((v62 as u64)) as *const u32).read_unaligned();
							(((v62 as u64)) as *mut u32).write_unaligned(v178.wrapping_add(v177));
							v181 = (v108 as u64);
							v182 = (v115 as u64);
							v185 = (v182.wrapping_sub(((v111 as u64))).leading_zeros() as u64);
							v189 = v181.wrapping_mul(((64u32.wrapping_sub(((v185 as u32))) as u64)));
							v190 = (((v60 as u64)) as *const u64).read_unaligned();
							(((v60 as u64)) as *mut u64).write_unaligned(v190.wrapping_add(v189));
							v193 = any(&v2);
							if v193 {
								v195 = v82.wrapping_add(1u32);
								if v193 {
									'b36: {
										v198 = v195.wrapping_mul(128u32);
										if v73 {
											v203 = v72;
											break 'b36;
										} else {
											v203 = a3;
											break 'b36;
										}
									}
									if ((v198 < v203)) {
										v82 = v195;
										continue 'l10;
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
					} else {
						break 'b11;
					}
				}
				v80 = any(&v2);
				if v80 {
					v208 = v69.wrapping_add(2048u32);
					if v80 {
						if ((v208 < a3)) {
							v69 = v208;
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
	v75 = (cx.fp as u64).wrapping_add(23040);
	core::ptr::copy((v31 as u64) as *const u8, (v75 as u64) as *mut u8, 88);
	return ;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id92917849e29ae27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words1(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words1(v154)[first(&v58) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `atom_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id949f1a187072f6a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: bool;
	let mut v122: bool;
	let mut v125: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v84: u8;
	let mut v85: u32;
	let mut v86: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v78: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: u32;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = i66a976e86a6f02e6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = i66a976e86a6f02e6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
		v38 = (cx.fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (cx.fp as u64).wrapping_add(2560);
		v41 = ibe4fd5e60614d938(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a2, v38, v40);
		v42 = (v41 != 0u32);
		if v42 {
			v57 = (v41 != 4294967295u32);
			v60 = v57;
			break 'b6;
		} else {
			v60 = v42;
			break 'b6;
		}
	}
	'b10: {
		if v60 {
			(v44, v45, v46, v47) = (v41, v36, v14, v8);
			'l9: loop {
				'b16: {
					if ((0u32 < v44)) {
						(v64, v65, v66, v67) = (v45, 0u32, v46, v47);
						'l15: loop {
							'b27: {
								'b22: {
									if ((v64 >= v37)) {
										break 'b22;
									} else {
										v84 = (((v17.wrapping_add(((v29.wrapping_add(v64) as u64))) as u64)) as *const u8).read_unaligned();
										v85 = (v84 as u32);
										v86 = (((v40 as u64)) as *const u32).read_unaligned();
										if ((v85 != ((v86.wrapping_shr(8u32.wrapping_mul(v65) as u32) & 255u32)))) {
											break 'b22;
										} else {
											(v94, v95) = (v67, v66);
											break 'b27;
										}
									}
								}
								v78 = orr_r(v67, v2);
								(v94, v95) = (v78, false);
								break 'b27;
							}
							v96 = bic_r(v2, v94);
							v97 = any(&v96);
							if v97 {
								v99 = v65.wrapping_add(1u32);
								v101 = if any(&v96) { v64.wrapping_add(1u32) } else { v64 };
								if v97 {
									if ((v99 < v44)) {
										(v64, v65, v66, v67) = (v101, v99, v95, v94);
										continue 'l15;
									} else {
										(v70, v71, v72) = (v94, v101, v95);
										break 'b16;
									}
								} else {
									(v70, v71, v72) = (v94, v101, v95);
									break 'b16;
								}
							} else {
								(v70, v71, v72) = (v94, v64, v95);
								break 'b16;
							}
						}
					} else {
						(v70, v71, v72) = (v47, v45, v46);
						break 'b16;
					}
				}
				v73 = bic_r(v2, v70);
				v74 = any(&v73);
				if v74 {
					'b28: {
						v109 = ibe4fd5e60614d938(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a2, v38, v40);
						v110 = if any(&v73) { v109 } else { v44 };
						v111 = (v109 != 0u32);
						if v111 {
							v115 = if any(&v73) { ((v110 != 4294967295u32)) } else { v111 };
							v118 = v115;
							break 'b28;
						} else {
							v118 = v111;
							break 'b28;
						}
					}
					if v118 {
						(v44, v45, v46, v47) = (v110, v71, v72, v70);
						continue 'l9;
					} else {
						(v50, v51, v52, v53) = (v70, v110, v71, v72);
						break 'b10;
					}
				} else {
					(v50, v51, v52, v53) = (v70, v44, v71, v72);
					break 'b10;
				}
			}
		} else {
			(v50, v51, v52, v53) = (v8, v41, v36, v14);
			break 'b10;
		}
	}
	'b17: {
		v54 = bic_r(v2, v50);
		v55 = (v51 == 0u32);
		if v55 {
			v122 = (v52 == v37);
			v125 = v122;
			break 'b17;
		} else {
			v125 = v55;
			break 'b17;
		}
	}
	return (if any(&v54) { v125 } else { v53 });
}

