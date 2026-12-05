//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i19ec2237cef00c9c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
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
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v151: R<2>;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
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
	let mut v182: R<2>;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v257: R<2>;
	let mut v258: u32;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v194: u32;
	let mut v197: u32;
	let mut v201: u32;
	let mut v205: u32;
	let mut v206: bool;
	let mut v261: bool;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v317: R<2>;
	let mut v318: u32;
	let mut v319: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v270: u32;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: bool;
	let mut v320: bool;
	let mut v222: u32;
	let mut v226: u32;
	let mut v227: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v281: u32;
	let mut v286: u32;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v370: R<2>;
	let mut v371: u32;
	let mut v247: bool;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v236: u64;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v329: u32;
	let mut v333: u32;
	let mut v334: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v340: u32;
	let mut v342: bool;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v372: bool;
	let mut v252: R<2>;
	let mut v254: u32;
	let mut v306: u32;
	let mut v347: bool;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v405: R<2>;
	let mut v406: u32;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v381: u32;
	let mut v385: u32;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v415: bool;
	let mut v314: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v430: u32;
	let mut v433: u32;
	let mut v437: u32;
	let mut v441: u32;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v367: u32;
	let mut v402: u32;
	let mut v450: bool;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v591: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v599: u32;
	let mut v600: R<2>;
	let mut v601: R<4>;
	let mut v602: R<4>;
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
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v474: bool;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v617: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v587: u32;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v487: u32;
	let mut v491: u32;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v506: u32;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: u32;
	let mut v634: u32;
	let mut v637: u32;
	let mut v641: u32;
	let mut v645: u32;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v653: R<2>;
	let mut v654: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v659: u64;
	let mut v661: i64;
	let mut v662: R<4>;
	let mut v664: i32;
	let mut v666: u32;
	let mut v669: i64;
	let mut v670: R<4>;
	let mut v672: u32;
	let mut v673: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<4>;
	let mut v690: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: bool;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v698: bool;
	let mut v715: R<2>;
	let mut v716: u32;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v1060: u64;
	let mut v1062: u32;
	let mut v1066: R<2>;
	let mut v1067: R<2>;
	let mut v1068: bool;
	let mut v584: u32;
	let mut v536: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v728: bool;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v1070: u64;
	let mut v547: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v1018: u32;
	let mut v561: u32;
	let mut v565: u32;
	let mut v566: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v736: u32;
	let mut v741: u32;
	let mut v745: u32;
	let mut v746: u32;
	let mut v750: u32;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v765: u32;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: u32;
	let mut v572: bool;
	let mut v573: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v581: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v796: u64;
	let mut v797: u32;
	let mut v800: R<2>;
	let mut v801: u32;
	let mut v802: R<2>;
	let mut v1015: u32;
	let mut v803: bool;
	let mut v828: bool;
	let mut v805: R<2>;
	let mut v832: R<2>;
	let mut v835: R<2>;
	let mut v806: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v817: R<2>;
	let mut v820: u64;
	let mut v821: u32;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: u32;
	let mut v826: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v864: R<2>;
	let mut v866: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v840: bool;
	let mut v936: R<2>;
	let mut v937: u32;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v881: R<2>;
	let mut v883: R<2>;
	let mut v888: bool;
	let mut v848: u32;
	let mut v850: R<2>;
	let mut v853: R<2>;
	let mut v940: bool;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v890: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: bool;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: bool;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v903: bool;
	let mut v904: R<2>;
	let mut v907: R<2>;
	let mut v860: u32;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v972: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: bool;
	let mut v908: R<2>;
	let mut v909: bool;
	let mut v921: R<2>;
	let mut v923: R<2>;
	let mut v929: R<2>;
	let mut v931: R<2>;
	let mut v984: R<2>;
	let mut v985: u32;
	let mut v986: u32;
	let mut v987: bool;
	let mut v988: R<2>;
	let mut v991: R<2>;
	let mut v1007: R<2>;
	let mut v1009: R<4>;
	let mut v1010: R<2>;
	let mut v912: R<2>;
	let mut v914: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v995: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1002: bool;
	let mut v1004: u32;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 2]);
	v71 = false;
	v88 = 0i64;
	v91 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3 as u64)) as *const u32).read_unaligned();
	v95 = (cx.fp as u64).wrapping_add(7936);
	v96 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v98 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v98 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	core::ptr::copy((v96 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	v101 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v101 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v105 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v101);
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
				ib62032ab51178294(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v112);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				v167 = (((v162.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v169 = (((v109.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v169);
				v171 = i06ff92b2f59647ec(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v158, v95, v112);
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
												v247 = ia300525d37735e87(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v229, v170, v222);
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
								v242 = (words2(v241)[first(&v189) & 7] as u32);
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
											v293 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v265, v170, v171, v177, v292, v292);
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
												v347 = i372c01bbb4c02327(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v324, v170, v171, v177, v318);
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
														v450 = i86776bff44285cd2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v446, v170, v171, v177, v406);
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
																			v514 = (words2(v513)[first(&v478) & 7] as u32);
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
																						v572 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v568, v170, v171, v177, v561, v565);
																						v573 = bsl_r(v568, splat(if v572 { u32::MAX } else { 0 }), splat(if v566 { u32::MAX } else { 0 }));
																						v576 = v573;
																						break 'b132;
																					} else {
																						v576 = splat(if v566 { u32::MAX } else { 0 });
																						break 'b132;
																					}
																				}
																				v577 = bsl_r(v478, v576, v472);
																				v578 = (words2(v577)[first(&v478) & 7] != 0);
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
																v656 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v167, v599);
																v657 = (cx.fp as u64).wrapping_add(51968);
																i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v656);
																v659 = (cx.fp as u64).wrapping_add(64000);
																core::ptr::copy((v659 as u64) as *const u8, (v657 as u64) as *mut u8, 80);
																v661 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v657, v599, 0u32);
																v662 = bsl_w(v648, splat64(v661 as u64), v601);
																v664 = (words2((lo::<2, 4>(v662)))[first(&v648) & 7] as i32);
																core::ptr::copy((v95 as u64) as *const u8, (v654 as u64) as *mut u8, 176);
																v666 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v167, v599);
																i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v654, v666);
																core::ptr::copy((v659 as u64) as *const u8, (v657 as u64) as *mut u8, 80);
																v669 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v648, v657, v599, 1u32);
																v670 = bsl_w(v648, splat64(v669 as u64), v602);
																v672 = (words2((lo::<2, 4>(v670)))[first(&v648) & 7] as u32);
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
																v698 = i86776bff44285cd2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v695, v170, v171, v177, v599);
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
																					v773 = (words2(v772)[first(&v732) & 7] as u32);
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
																							if any(&v806) { (((v170.wrapping_add(((v741.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v805)[last(&v806)] as u32)); }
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
																								{ let i = words2(v866); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v873, v874, v875, v876, v877, v878) = (v864, v722, v723, v724, v725, v726);
																								break 'b154;
																							} else {
																								if ((v773 == 1u32)) {
																									v881 = bsl_r(v806, add_r(v722, splat(1u32 as u32)), v722);
																									v883 = add_r(v591, mul_r(splat(4u32 as u32), v722));
																									{ let i = words2(v883); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																													v903 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v899, v170, v171, v177, v895, v896);
																													v904 = bsl_r(v899, splat(if v903 { u32::MAX } else { 0 }), splat(if v897 { u32::MAX } else { 0 }));
																													v907 = v904;
																													break 'b173;
																												} else {
																													v907 = splat(if v897 { u32::MAX } else { 0 });
																													break 'b173;
																												}
																											}
																											v908 = bsl_r(v806, v907, v723);
																											v909 = (words2(v908)[first(&v806) & 7] != 0);
																											if v909 {
																												v912 = bsl_r(v806, add_r(v724, splat(1u32 as u32)), v724);
																												v914 = add_r(v593, mul_r(splat(4u32 as u32), v724));
																												{ let i = words2(v914); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																										{ let i = words2(v923); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v873, v874, v875, v876, v877, v878) = (v721, v722, v890, v724, v921, v726);
																										break 'b154;
																									} else {
																										v929 = bsl_r(v806, add_r(v726, splat(1u32 as u32)), v726);
																										v931 = add_r(v595, mul_r(splat(4u32 as u32), v726));
																										{ let i = words2(v931); stj_u32(v806, splat(v736 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												v985 = (words2(v957)[first(&v979) & 7] as u32);
																												v986 = (words2(v984)[first(&v979) & 7] as u32);
																												v987 = if6a999c265662f2d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v979, v170, v173, v175, v985, v986);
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
																								v1009 = add64(splat64(v170 as u64), cat_w(v1007, R([vdupq_n_u32(0); 2])));
																								v1010 = ld_u32(base_on(&v806, 0u64.wrapping_add((v170 as u64))), ix_on(v806, v1007), 1);
																								{ let i = words2(v1007); stj_u32(v806, orr_r(v1010, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													(((v170.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v619)[last(&v158)] as u32));
													(((v170.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v620)[last(&v158)] as u32));
													(((v170.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v621)[last(&v158)] as u32));
													(((v170.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v158)] as u32));
													(((v178 as u64)) as *mut u32).write_unaligned(v179);
													(((v170.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v158)] as u32));
													(((v170.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v591)[last(&v158)] as u32));
													(((v170.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v158)] as u32));
													(((v170.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v593)[last(&v158)] as u32));
													(((v170.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v158)] as u32));
													(((v170.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v595)[last(&v158)] as u32));
													(((v170.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v622)[last(&v158)] as u32));
													(((v170.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v158)] as u32));
													v1047 = cne_r(v623, splat(0u32 as u32));
													v1048 = and_r(v158, v1047);
													v1049 = any(&v1048);
													if v1049 {
														(((v170.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v623)[last(&v1048)] as u32));
														(((v170.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v624)[last(&v1048)] as i32));
														(((v170.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v625)[last(&v1048)] as u32));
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
													(((v1070 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v623))[last(&v1067)] as u32));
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

/// `delta_wide_grid`, called.
pub(super) unsafe fn i19f46376ece71108(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `wave_seed_seed_inner`, called.
pub(super) unsafe fn i1a70958b974ad18e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v16: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v140: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v173: u32;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: u32;
	let mut v225: u32;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v191: u32;
	let mut v194: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v214: R<2>;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v259: R<2>;
	let mut v195: R<2>;
	let mut v197: u32;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v251: u32;
	v16 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v16, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v16, v109);
		v111 = bic_r(v16, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v130);
				v133 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = v131.wrapping_add(324u64);
				v135 = (((v134 as u64)) as *const u32).read_unaligned();
				v136 = (((v134 as u64)) as *const u32).read_unaligned();
				v140 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v136 as u32), v92), splat(0u32 as u32))));
				if ((v133 == 0u32)) {
					v145 = (((v125.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v146 = bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v145 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v148 = (((v125.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v146));
					v153 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v150), 1);
					v154 = bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v145 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					(v158, v159, v160) = (v153, v154, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v133 == 1u32)) {
						v163 = (((v125.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v165 = add_r(splat(v163 as u32), mul_r(splat(4u32 as u32), v92));
						v168 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v165), 1);
						(v158, v159, v160) = (v168, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v133 == 2u32)) {
							'b30: {
								v173 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v173 == 1u32)) {
									v191 = (((v125.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
									v194 = v191;
									break 'b30;
								} else {
									v194 = 0u32;
									break 'b30;
								}
							}
							v195 = add_r(splat(v194 as u32), v92);
							v197 = (((v125.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v199 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v195));
							v202 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v199), 1);
							(v158, v159, v160) = (v202, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b31: {
								v177 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v178 = bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v177 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
								v180 = (((v125.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v178));
								v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v182), 1);
								v187 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v187 != 0u32)) {
									v205 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v206 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v205);
									v209 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v177 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
									v212 = ld_u32((0u64.wrapping_add((v206 as u64))) as *const u8, ix_on(v111, v209), 1);
									v216 = v212;
									break 'b31;
								} else {
									v214 = bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v177 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v216 = v214;
									break 'b31;
								}
							}
							v220 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v216), splat(1u32 as u32))));
							v223 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v220), 1);
							(v158, v159, v160) = (v185, v216, v223);
							break 'b13;
						}
					}
				}
			}
			'b22: {
				if v112 {
					if ((0u32 < v135)) {
						v225 = 0u32;
						'l27: loop {
							v226 = 4u32.wrapping_mul(v225);
							v227 = add_r(v140, splat(v226 as u32));
							{ let i = words2(v227); stj_u32(v111, splat(0u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v112 {
								v251 = v225.wrapping_add(1u32);
								if v112 {
									if ((v251 < v135)) {
										v225 = v251;
										continue 'l27;
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			v232 = add_r(v140, splat(0u32 as u32));
			{ let i = words2(v232); stj_u32(v111, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v236 = add_r(v140, splat(4u32 as u32));
			{ let i = words2(v236); stj_u32(v111, v159, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v240 = add_r(v140, splat(8u32 as u32));
			{ let i = words2(v240); stj_u32(v111, splat(1u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			if ((v135 > 4u32)) {
				v259 = add_r(v140, splat(16u32 as u32));
				{ let i = words2(v259); stj_u32(v111, v160, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i1a9268f4e04885d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = i7438aefdbd1dc525(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i2c5c4aede00ce252(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `kill_place_pass`, called.
pub(super) unsafe fn i1afba967c9d8a916(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i64167a365487694b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `enc_form`, called.
pub(super) unsafe fn i1b7299066cb59223(cx: Cx, k: R<2>, a0: u32, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `phase_ixoffs`, called.
pub(super) unsafe fn i1bbfc23d0c6a9b2b(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words2(a4); let w1 = words2(v19); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words2(a4); let w1 = words2(v22); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v24 = i36c15e6b983f7891(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v2, a0, a2, v20);
	v25 = i36c15e6b983f7891(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v2, a0, a2, v20);
	v26 = add_r(v25, splat(4u32 as u32));
	v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v26), 1);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 2]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 2]))), v64);
						v87 = lo::<2, 4>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v33, v45), 1);
			v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			v57 = add_r(v55, mul_r(splat(4u32 as u32), v23));
			{ let i = words2(v57); stj_u32(v33, v41, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `k0_own`, called.
pub(super) unsafe fn i1bcda1f9ac48728d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (cx.fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = i0fa46a676141b4e9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(8u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `wv_run_get`, called.
pub(super) unsafe fn i1bd68e7caf2de2c2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v11: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v9 = lda_u64(a1, v0);
	v11 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	v16 = lda_u32(add64(v9, mul64(cat_w(add_r(v11, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v0);
	v17 = i1787f558a85c28fe(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `consolidate_encruns_inner`, called.
pub(super) unsafe fn i1c3c4feea17b5578(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			id81373ae67bac637(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v115 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			ieb56562c25f510a5(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i2e12a5e34fce733c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v115, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i992bffe56c08a998(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_segments_items_n`, called.
pub(super) unsafe fn i1c5b429e39001280(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	v1 = k;
	v7 = (cx.fp as u64).wrapping_add(14080);
	i4edcf8b3456d221c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v9 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 208);
	v12 = (((v7.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v13 = (cx.fp as u64).wrapping_add(20736);
	v14 = a1.wrapping_add(4u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
	v17 = (cx.fp as u64).wrapping_add(22784);
	i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v12);
	v19 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
	core::ptr::copy((v17 as u64) as *const u8, (v13 as u64) as *mut u8, 64);
	v22 = (((v14 as u64)) as *const u32).read_unaligned();
	v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v22);
	return v12;
}

/// `enc_for_reads`, called.
pub(super) unsafe fn i1ca1d48356537c94(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	'b5: {
		v1 = k;
		v7 = (cx.fp as u64).wrapping_add(3072);
		v8 = (cx.fp as u64).wrapping_add(11008);
		if5d367f01b21bef2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v10 = (cx.fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 248);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = ieda2f884ecc9a191(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		if ((v13 >= 2u64)) {
			if ((((a1 as u64)) <= v13)) {
				v20 = (cx.fp as u64).wrapping_add(19200);
				v21 = (cx.fp as u64).wrapping_add(21248);
				icec9f39025f71b47(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7, a1);
				v23 = (cx.fp as u64).wrapping_add(38912);
				core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
				core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				v27 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v27 == 5u32)) {
					v38 = (cx.fp as u64).wrapping_add(23552);
					core::ptr::copy((v20 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v31 = (cx.fp as u64).wrapping_add(19200);
	i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
	v33 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
	v35 = (cx.fp as u64).wrapping_add(23552);
	core::ptr::copy((v31 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
	return ;
}

/// `merge_enc_items_n`, called.
pub(super) unsafe fn i1cbaa8c08b51db4c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		i4edcf8b3456d221c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v18 = (((v12.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(20736);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v28);
		v31 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v32, v11, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		v43 = (((v38.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v45 = (((v38.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v47 = (((v33 as u64)) as *const u64).read_unaligned();
		v49 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v49 != 0u32)) {
			v55 = 0u32;
			break 'b3;
		} else {
			v53 = v45.wrapping_mul(v43);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn i1d08d71dd672d016(cx: Cx) {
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
	i0ccfd64a30c652a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `keys_of`, called.
pub(super) unsafe fn i1d100d1b2253c253(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: bool;
	let mut v39: bool;
	let mut v36: u32;
	let mut v40: bool;
	let mut v44: bool;
	let mut v48: u64;
	let mut v49: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: bool;
	let mut v45: bool;
	let mut v73: bool;
	let mut v108: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v57: u32;
	let mut v69: bool;
	let mut v58: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v67: bool;
	let mut v128: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v77: u32;
	let mut v92: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v217: u64;
	let mut v80: bool;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v159: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v198: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v231: u32;
	let mut v209: u32;
	let mut v225: u32;
	let mut v226: bool;
	let mut v270: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v245: bool;
	let mut v248: bool;
	let mut v249: u32;
	let mut v273: u64;
	let mut v251: u32;
	let mut v255: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v260: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(6656);
		(((v22 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31) = (0u32, false);
			'l3: loop {
				'b9: {
					v36 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36 != 8u32)) {
						v44 = v31;
						break 'b9;
					} else {
						'b16: {
							v48 = v22.wrapping_add(56u64);
							v49 = (((v22 as u64)) as *const u32).read_unaligned();
							v53 = i0143bb682166a169(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v30, v48.wrapping_add((((v49 as u64)).wrapping_mul(32u64))));
							v54 = (v53 == v25);
							v55 = (0u32 < v53);
							if v55 {
								v73 = v54;
								break 'b16;
							} else {
								v73 = v55;
								break 'b16;
							}
						}
						'b31: {
							if v73 {
								v57 = 0u32;
								'l30: loop {
									v58 = (((v22 as u64)) as *const u32).read_unaligned();
									v61 = v48.wrapping_add((((v58 as u64)).wrapping_mul(32u64)));
									v65 = (((v61.wrapping_add((((v57 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v66 = (v65 == v57);
									v67 = any(&v4);
									if v67 {
										v77 = v57.wrapping_add(1u32);
										if v67 {
											'b65: {
												v80 = (v77 < v53);
												if v80 {
													v83 = if any(&v4) { v66 } else { v80 };
													v86 = v83;
													break 'b65;
												} else {
													v86 = v80;
													break 'b65;
												}
											}
											if v86 {
												v57 = v77;
												continue 'l30;
											} else {
												v69 = v66;
												break 'b31;
											}
										} else {
											v69 = v66;
											break 'b31;
										}
									} else {
										v69 = v66;
										break 'b31;
									}
								}
							} else {
								v69 = v54;
								break 'b31;
							}
						}
						'b48: {
							if v31 {
								v92 = v31;
								break 'b48;
							} else {
								v92 = v69;
								break 'b48;
							}
						}
						v93 = v22.wrapping_add(36u64);
						v94 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v93.wrapping_add((((v94 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v99 = v22.wrapping_add(16u64);
						v100 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v22 as u64)) as *mut u32).write_unaligned(v100.wrapping_add(1u32));
						(((v99.wrapping_add((((v100 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v53);
						v44 = v92;
						break 'b9;
					}
				}
				v45 = any(&v4);
				if v45 {
					v108 = v30.wrapping_add(1u32);
					if v45 {
						if ((v108 < v27)) {
							(v30, v31) = (v108, v44);
							continue 'l3;
						} else {
							v39 = v44;
							break 'b4;
						}
					} else {
						v39 = v44;
						break 'b4;
					}
				} else {
					v39 = v44;
					break 'b4;
				}
			}
		} else {
			v39 = false;
			break 'b4;
		}
	}
	v40 = any(&v4);
	if v40 {
		'b19: {
			if ((v25 <= 8u32)) {
				if ((!v39)) {
					'b34: {
						if v40 {
							if ((0u32 < v25)) {
								v128 = 0u32;
								'l42: loop {
									v129 = v22.wrapping_add(56u64);
									v130 = (((v22 as u64)) as *const u32).read_unaligned();
									v133 = v129.wrapping_add((((v130 as u64)).wrapping_mul(32u64)));
									(((v133.wrapping_add((((v128 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v128);
									if v40 {
										v159 = v128.wrapping_add(1u32);
										if v40 {
											if ((v159 < v25)) {
												v128 = v159;
												continue 'l42;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					}
					v139 = v22.wrapping_add(36u64);
					v140 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v139.wrapping_add((((v140 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v145 = v22.wrapping_add(16u64);
					v146 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v22 as u64)) as *mut u32).write_unaligned(v146.wrapping_add(1u32));
					(((v145.wrapping_add((((v146 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v25);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v124 = (cx.fp as u64).wrapping_add(6660);
			v125 = (((v22 as u64)) as *const u32).read_unaligned();
			(((v124 as u64)) as *mut u32).write_unaligned(v125);
			if v40 {
				if v28 {
					(v167, v168) = (0u32, v8);
					'l43: loop {
						'b59: {
							v173 = (((v21.wrapping_add(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v174 = if any(&v4) { v173 } else { v168 };
							if ((((v174 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v40 {
									v186 = v22.wrapping_add(36u64);
									v187 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v186.wrapping_add((((v187 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v174);
									v192 = v22.wrapping_add(16u64);
									v193 = (((v22 as u64)) as *const u32).read_unaligned();
									v196 = v192.wrapping_add((((v193 as u64)).wrapping_mul(4u64)));
									v197 = v22.wrapping_add(56u64);
									v198 = (((v22 as u64)) as *const u32).read_unaligned();
									v202 = i0143bb682166a169(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v167, v197.wrapping_add((((v198 as u64)).wrapping_mul(32u64))));
									(((v196 as u64)) as *mut u32).write_unaligned(v202);
									v204 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v22 as u64)) as *mut u32).write_unaligned(v204.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v40 {
							v209 = v167.wrapping_add(1u32);
							if v40 {
								if ((v209 < v27)) {
									(v167, v168) = (v209, v174);
									continue 'l43;
								} else {
									break 'b37;
								}
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
				} else {
					break 'b37;
				}
			} else {
				break 'b37;
			}
		}
		if v40 {
			'b64: {
				v217 = (cx.fp as u64).wrapping_add(6668);
				(((v217 as u64)) as *mut u32).write_unaligned(0u32);
				if v40 {
					if v28 {
						(v221, v222, v223) = (0u32, v8, v8);
						'l70: loop {
							'b82: {
								v225 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								if v226 {
									v242 = (((v21.wrapping_add(((64u32.wrapping_add(v221.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v243 = if any(&v4) { v242 } else { v222 };
									v245 = if any(&v4) { ((v243 == 32u32)) } else { v226 };
									(v248, v249) = (v245, v243);
									break 'b82;
								} else {
									(v248, v249) = (v226, v222);
									break 'b82;
								}
							}
							'b85: {
								if v248 {
									v251 = if any(&v4) { 1u32 } else { v223 };
									v255 = v251;
									break 'b85;
								} else {
									v253 = if any(&v4) { 0u32 } else { v223 };
									v255 = v253;
									break 'b85;
								}
							}
							v256 = (((v217 as u64)) as *const u32).read_unaligned();
							(((v217 as u64)) as *mut u32).write_unaligned(v256.wrapping_add(v255));
							if v40 {
								v260 = v221.wrapping_add(1u32);
								if v40 {
									if ((v260 < v27)) {
										(v221, v222, v223) = (v260, v249, v255);
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v228 = (cx.fp as u64).wrapping_add(6664);
				v229 = (((v217 as u64)) as *const u32).read_unaligned();
				v231 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v231 == 3u32)) {
					v270 = v25;
					break 'b79;
				} else {
					v270 = 0u32;
					break 'b79;
				}
			}
			(((v228 as u64)) as *mut u32).write_unaligned(v229.wrapping_add(v270));
			v273 = (cx.fp as u64).wrapping_add(15360);
			core::ptr::copy((v22 as u64) as *const u8, (v273 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `phase_place`, called.
pub(super) unsafe fn i1d58cd9474743112(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v30: i32;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v191: bool;
	let mut v227: u32;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v215: u64;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: u32;
	v3 = k;
	v13 = 0u32;
	v30 = 0i32;
	v31 = lda_u64(a1, v3);
	v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v34 = 4u32.wrapping_mul(a3);
	v38 = lda_u32(add64(v31, cat_w(add_r(v33, splat(v34 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v39 = lda_u64(a1, v3);
	v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v45 = lda_u32(add64(v39, cat_w(add_r(v41, splat(v34 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (0u32, splat(v30 as u32), splat(v13 as u32), splat(v13 as u32), v38, v45, splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v60 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v47) as u32), a4);
			v62 = clt_r(add_r(splat(v47 as u32), a4), splat(64u32 as u32));
			v63 = v62;
			v64 = and_r(v3, v63);
			v66 = lda_u32(add64(a0, splat64(204u64 as u64)), v64);
			v69 = and_r(v62, clt_r(v60, v66));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v69);
			v72 = lda_u64(a1, v70);
			v74 = lda_u32(add64(a1, splat64(24u64 as u64)), v70);
			v75 = mul_r(splat(4u32 as u32), v60);
			v79 = lda_u32(add64(v72, cat_w(add_r(v74, v75), R([vdupq_n_u32(0); 2]))), v70);
			v81 = bsl_r(v71, splat((0i64 as i32) as u32), bsl_r(v70, v79, v48));
			v82 = fla((cx.fp as u64).wrapping_add(11264), 8);
			v84 = cne_r(v81, splat((0i64 as i32) as u32));
			v85 = and_r(v3, v84);
			v86 = bic_r(v3, v84);
			v88 = bsl_r(v86, splat(0u32 as u32), bsl_r(v85, splat(1u32 as u32), v49));
			v89 = fla((cx.fp as u64).wrapping_add(11520), 8);
			i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v88, a4, a5, a6);
			v91 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(11520), &v3, 8);
			v94 = fla((cx.fp as u64).wrapping_add(11776), 8);
			v95 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v96 = v95;
			v97 = and_r(v3, v96);
			v98 = bic_r(v3, v96);
			v100 = bsl_r(v98, splat(0u32 as u32), bsl_r(v97, splat(1u32 as u32), v50));
			v101 = fla((cx.fp as u64).wrapping_add(12032), 8);
			i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v100, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(12032), &v3, 8);
			v105 = any(&v85);
			if v105 {
				'b7: {
					v107 = ld_u32(((cx.fp as u64).wrapping_add(11264)) as *const u8, iota(0), 8);
					v108 = add_r(v51, v107);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(11776)) as *const u8, iota(0), 8);
					v110 = add_r(v52, v109);
					v111 = lda_u64(a1, v85);
					v112 = lda_u64(a1, v85);
					v114 = lda_u32(add64(a1, splat64(16u64 as u64)), v85);
					v116 = lda_u32(add64(a1, splat64(20u64 as u64)), v85);
					v118 = lda_u32(add64(v112, splat64(16u64 as u64)), v85);
					v120 = cne_r(v118, splat(0u32 as u32));
					v121 = and_r(v85, v120);
					v122 = bic_r(v85, v120);
					v124 = bsl_r(v122, v114, bsl_r(v121, v116, v53));
					v125 = bsl_r(v85, v124, v54);
					v129 = lda_u32(add64(v111, cat_w(add_r(v125, v75), R([vdupq_n_u32(0); 2]))), v85);
					v130 = lda_u64(a1, v85);
					v132 = lda_u32(add64(a1, splat64(36u64 as u64)), v85);
					v133 = mul_r(splat(4u32 as u32), v108);
					sta_u32(add64(v130, cat_w(add_r(v132, v133), R([vdupq_n_u32(0); 2]))), v85, v129);
					v138 = lda_u64(a1, v85);
					v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v85);
					v143 = add64(v138, cat_w(add_r(v140, v133), R([vdupq_n_u32(0); 2])));
					v144 = and_r(v85, v96);
					v145 = bic_r(v85, v96);
					v147 = bsl_r(v145, splat(4294967295u32 as u32), bsl_r(v144, splat(1u32 as u32), v55));
					sta_u32(v143, v85, v147);
					v149 = lda_u64(a1, v85);
					v151 = lda_u32(add64(a1, splat64(48u64 as u64)), v85);
					sta_u32(add64(v149, cat_w(add_r(v151, v133), R([vdupq_n_u32(0); 2]))), v85, v110);
					v156 = add64(a0, splat64(184u64 as u64));
					v157 = lda_u64(v156, v144);
					v159 = lda_u32(add64(v157, splat64(12u64 as u64)), v144);
					v162 = and_r(v95, cne_r(v159, splat(0u32 as u32)));
					v163 = and_r(v85, v162);
					v164 = bic_r(v85, v162);
					v165 = any(&v163);
					if v165 {
						v181 = lda_u64(a1, v163);
						v183 = lda_u32(add64(a1, splat64(60u64 as u64)), v163);
						sta_u32(add64(v181, cat_w(add_r(v183, mul_r(splat(4u32 as u32), v110)), R([vdupq_n_u32(0); 2]))), v163, v129);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v191 = any(&v164);
				if v191 {
					v193 = and_r(v164, v96);
					v194 = any(&v193);
					if v194 {
						v197 = lda_u64(v156, v193);
						v199 = lda_u32(add64(v197, splat64(0u64 as u64)), v193);
						v200 = bsl_r(v193, v199, v56);
						(v203, v204, v205) = (v193, 0u32, v57);
						'l18: loop {
							v206 = any(&v203);
							if v206 {
								v209 = clt_r(splat(v204 as u32), v200);
								v210 = and_r(v203, v209);
								v211 = any(&v210);
								if v211 {
									v215 = (((a2.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
									v217 = bsl_r(v210, splat(((v215 as u32)) as u32), v205);
									v218 = ia71de32d4eb23f93(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v210, a0, v129, v204);
									v219 = add_r(v217, splat(40u32 as u32));
									v221 = i23dfe68ff4a6ff33(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v210, a2, v219, v110, v204, v218);
									if v211 {
										v224 = v204.wrapping_add(1u32);
										(v203, v204, v205) = (v210, v224, v217);
										continue 'l18;
									} else {
										(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v217);
										break 'b6;
									}
								} else {
									(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
									break 'b6;
								}
							} else {
								(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
								break 'b6;
							}
						}
					} else {
						(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
						break 'b6;
					}
				} else {
					(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
					break 'b6;
				}
			} else {
				(v168, v169, v170, v171, v172) = (v53, v54, v55, v56, v57);
				break 'b6;
			}
		}
		v173 = fla((cx.fp as u64).wrapping_add(11268), 8);
		v174 = ld_u32(((cx.fp as u64).wrapping_add(11268)) as *const u8, iota(0), 8);
		v175 = add_r(v51, v174);
		v176 = fla((cx.fp as u64).wrapping_add(11780), 8);
		v177 = ld_u32(((cx.fp as u64).wrapping_add(11780)) as *const u8, iota(0), 8);
		v178 = add_r(v52, v177);
		v179 = any(&v3);
		if v179 {
			v227 = v47.wrapping_add(a5);
			if v179 {
				if ((v227 < 64u32)) {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v227, v81, v88, v100, v175, v178, v168, v169, v170, v171, v172);
					continue 'l1;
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

