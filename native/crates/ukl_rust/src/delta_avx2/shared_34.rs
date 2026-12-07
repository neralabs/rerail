//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74504069115e1cb1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v28: R<1>;
	let mut v59: R<1>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v127: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v132: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v158: R<1>;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v171: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v192: u32;
	let mut v195: u32;
	let mut v199: u32;
	let mut v203: u32;
	let mut v204: bool;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v255: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v220: u32;
	let mut v224: u32;
	let mut v225: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v270: bool;
	let mut v317: bool;
	let mut v243: bool;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v234: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: u32;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v274: u64;
	let mut v275: u32;
	let mut v280: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v290: u32;
	let mut v294: u32;
	let mut v295: bool;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v248: R<1>;
	let mut v250: u32;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v326: u32;
	let mut v330: u32;
	let mut v331: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v337: u32;
	let mut v339: bool;
	let mut v367: bool;
	let mut v304: u32;
	let mut v342: bool;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v378: u32;
	let mut v382: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v402: R<1>;
	let mut v403: u32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v312: u32;
	let mut v353: u64;
	let mut v354: u32;
	let mut v409: bool;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v362: u32;
	let mut v399: u32;
	let mut v424: u32;
	let mut v427: u32;
	let mut v431: u32;
	let mut v435: u32;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v444: bool;
	let mut v455: R<1>;
	let mut v456: u32;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v594: R<1>;
	let mut v595: u32;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v462: bool;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v608: bool;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v583: u32;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v475: u32;
	let mut v479: u32;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v493: u32;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: u32;
	let mut v625: u32;
	let mut v628: u32;
	let mut v632: u32;
	let mut v636: u32;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v644: R<1>;
	let mut v645: u32;
	let mut v646: i64;
	let mut v647: i32;
	let mut v648: i64;
	let mut v649: u32;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v966: u64;
	let mut v967: u32;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v673: bool;
	let mut v687: R<1>;
	let mut v688: u32;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v1008: u64;
	let mut v1009: u32;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v580: u32;
	let mut v520: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v697: bool;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v963: u32;
	let mut v541: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v553: u32;
	let mut v554: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v560: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v705: u32;
	let mut v710: u32;
	let mut v714: u32;
	let mut v715: u32;
	let mut v719: u32;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v733: u32;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: u32;
	let mut v566: u64;
	let mut v570: u32;
	let mut v573: bool;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v578: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v760: u64;
	let mut v762: u32;
	let mut v765: R<1>;
	let mut v766: u32;
	let mut v767: R<1>;
	let mut v960: u32;
	let mut v768: bool;
	let mut v796: bool;
	let mut v770: R<1>;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v771: R<1>;
	let mut v776: R<1>;
	let mut v777: bool;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v785: u64;
	let mut v786: u32;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: u32;
	let mut v791: R<1>;
	let mut v792: u32;
	let mut v794: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v808: bool;
	let mut v923: R<1>;
	let mut v924: u32;
	let mut v925: R<1>;
	let mut v848: R<1>;
	let mut v850: R<1>;
	let mut v855: bool;
	let mut v816: u32;
	let mut v818: R<1>;
	let mut v821: R<1>;
	let mut v926: bool;
	let mut v857: u64;
	let mut v859: u64;
	let mut v863: u32;
	let mut v864: u64;
	let mut v866: u32;
	let mut v867: bool;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v873: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v928: R<1>;
	let mut v879: u64;
	let mut v883: u32;
	let mut v886: bool;
	let mut v887: R<1>;
	let mut v890: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v828: u32;
	let mut v936: R<1>;
	let mut v939: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v902: R<1>;
	let mut v949: u32;
	let mut v952: R<1>;
	let mut v954: R<2>;
	let mut v955: R<1>;
	let mut v903: bool;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v916: R<1>;
	let mut v918: R<1>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 1]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(62976);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(46080), v28, v91.wrapping_sub(v92));
	v95 = fla((fp as u64).wrapping_add(7936), 176);
	v96 = (l64(v95)[first(&v28) & 7] as u64);
	core::ptr::copy((v96 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v98 = i1589d6829c219f01(cx, fp.wrapping_add(46080), v28, a27);
	if ((v98 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v102 = i31c96e1c255d59d3(cx, fp.wrapping_add(46080), v28, v98);
			v106 = a1.wrapping_add((((v98.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v109 = a2.wrapping_add(((v98.wrapping_mul(v89) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = a4.wrapping_add(v115);
			v117 = a5.wrapping_add(v115);
			v118 = v117.wrapping_add(360u64);
			v119 = (((v118 as u64)) as *const u32).read_unaligned();
			v120 = (v119 != 0u32);
			if v120 {
				v127 = v120;
				break 'b5;
			} else {
				v124 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v125 = (v124 != 0u32);
				v127 = v125;
				break 'b5;
			}
		}
		if v127 {
			return ;
		} else {
			v132 = add_r(splat(a27.wrapping_sub(v102).wrapping_mul(8u32) as u32), a28);
			v137 = (((v116.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v139 = cge_r(v132, splat(v137 as u32));
			v140 = and_r(v28, v139);
			v141 = bic_r(v28, v140);
			v142 = any(&v141);
			if v142 {
				v145 = cne_r(v132, splat(0u32 as u32));
				v146 = and_r(v141, v145);
				v147 = orr_r(v140, v146);
				v148 = bic_r(v141, v147);
				v149 = any(&v148);
				if v149 {
					v152 = fla((fp as u64).wrapping_add(26880), 216);
					v153 = (fp as u64).wrapping_add(26880);
					v154 = (fp as u64).wrapping_add(60928);
					i7457d82fbd447414(cx, fp.wrapping_add(46080), v148, splat64(v91 as u64), v109, v153.wrapping_sub(v154));
					v158 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(176u64)) as *const u8, iota(0), 216);
					v160 = (((v106.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v161 = i3da52405010071fc(cx, fp.wrapping_add(46080), v148, v91, v160);
					v162 = i9de0fb19874b829b(cx, fp.wrapping_add(46080), v148, v91, v109);
					v164 = (((v161.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_add(504u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					(v169, v170) = (v148, 0u32);
					'l12: loop {
						'b17: {
							v171 = any(&v169);
							if v171 {
								v186 = splat(if ((v170 < v162)) { u32::MAX } else { 0 });
								v187 = and_r(v169, v186);
								v188 = any(&v187);
								if v188 {
									'b21: {
										v192 = 2784u32.wrapping_add(16u32.wrapping_mul(v170));
										v195 = (((v161.wrapping_add(((v192 as u64))) as u64)) as *const u32).read_unaligned();
										v199 = (((v161.wrapping_add(((v192.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v203 = (((v161.wrapping_add(((v192.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v204 = (v203 == 0u32);
										if v204 {
											v208 = bsl_r(v187, splat(if ((v199 > 0u32)) { u32::MAX } else { 0 }), splat(if v204 { u32::MAX } else { 0 }));
											v211 = v208;
											break 'b21;
										} else {
											v211 = splat(if v204 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									'b31: {
										v212 = v211;
										v213 = and_r(v187, v212);
										v214 = any(&v213);
										if v214 {
											'b36: {
												v220 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v195)) as u64))) as u64)) as *const u32).read_unaligned();
												v224 = (((v161.wrapping_add(((v220.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v225 = (v224 != 0u32);
												v226 = splat(if v225 { u32::MAX } else { 0 });
												v227 = and_r(v213, v226);
												v228 = any(&v227);
												if v228 {
													v243 = i3ce3ad7665636a95(cx, fp.wrapping_add(46080), v227, v161, v220);
													v244 = bsl_r(v227, splat(if v243 { u32::MAX } else { 0 }), splat(if v225 { u32::MAX } else { 0 }));
													v247 = v244;
													break 'b36;
												} else {
													v247 = splat(if v225 { u32::MAX } else { 0 });
													break 'b36;
												}
											}
											v248 = bsl_r(v213, v247, splat(if false { u32::MAX } else { 0 }));
											v231 = v248;
											break 'b31;
										} else {
											v231 = splat(if false { u32::MAX } else { 0 });
											break 'b31;
										}
									}
									v234 = v161.wrapping_add(((v192.wrapping_add(8u32) as u64)));
									v235 = v231;
									v236 = bic_r(v187, v235);
									v238 = (words1(bsl_r(v236, splat(0u32 as u32), splat(1u32 as u32)))[first(&v187) & 7] as u32);
									(((v234 as u64)) as *mut u32).write_unaligned(v238);
									v240 = bic_r(v187, v147);
									v241 = any(&v240);
									if v241 {
										v250 = v170.wrapping_add(1u32);
										(v169, v170) = (v240, v250);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						v173 = v161.wrapping_add(492u64);
						v174 = (((v173 as u64)) as *const u32).read_unaligned();
						v175 = v174.wrapping_add(7u32);
						v178 = ((v175 & ((!7u32)))).wrapping_add(0u32);
						v179 = (fp as u64).wrapping_add(37888);
						v180 = (fp as u64).wrapping_add(49152);
						i963267d3b6075ce2(cx, fp.wrapping_add(46080), v148, v161, v162, v164, v178, v179.wrapping_sub(v180));
						if3e05f02836e3607(cx, fp.wrapping_add(46080), v148, v179);
						(v253, v254) = (v148, 0u32);
						'l20: loop {
							'b28: {
								v255 = any(&v253);
								if v255 {
									v258 = splat(if ((v254 < v162)) { u32::MAX } else { 0 });
									v259 = and_r(v253, v258);
									v260 = any(&v259);
									if v260 {
										'b39: {
											v264 = 2784u32.wrapping_add(16u32.wrapping_mul(v254));
											v267 = v161.wrapping_add(((v264.wrapping_add(8u32) as u64)));
											v268 = (((v267 as u64)) as *const u32).read_unaligned();
											v270 = (((v268 & 1u32)) != 0u32);
											if v270 {
												v274 = v161.wrapping_add(((v264 as u64)));
												v275 = (((v274 as u64)) as *const u32).read_unaligned();
												v280 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v275)) as u64))) as u64)) as *const u32).read_unaligned();
												v284 = (((v161.wrapping_add(((v280.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v285 = (((v274 as u64)) as *const u32).read_unaligned();
												v290 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v285)) as u64))) as u64)) as *const u32).read_unaligned();
												v294 = (((v161.wrapping_add(((v290.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v295 = i9e4d7d775c623fcc(cx, fp.wrapping_add(46080), v259, v179, v284, v294, true);
												v296 = bsl_r(v259, splat(if v295 { u32::MAX } else { 0 }), splat(if v270 { u32::MAX } else { 0 }));
												v299 = v296;
												break 'b39;
											} else {
												v299 = splat(if v270 { u32::MAX } else { 0 });
												break 'b39;
											}
										}
										'b49: {
											v300 = v299;
											v301 = and_r(v259, v300);
											v302 = any(&v301);
											if v302 {
												v304 = (((v267 as u64)) as *const u32).read_unaligned();
												(((v267 as u64)) as *mut u32).write_unaligned(((v304 | 2u32)));
												break 'b49;
											} else {
												break 'b49;
											}
										}
										v309 = bic_r(v259, v147);
										v310 = any(&v309);
										if v310 {
											v312 = v254.wrapping_add(1u32);
											(v253, v254) = (v309, v312);
											continue 'l20;
										} else {
											(v315, v316) = (v148, 0u32);
											break 'b28;
										}
									} else {
										(v315, v316) = (v148, 0u32);
										break 'b28;
									}
								} else {
									(v315, v316) = (v148, 0u32);
									break 'b28;
								}
							}
							'l28: loop {
								'b42: {
									v317 = any(&v315);
									if v317 {
										v320 = splat(if ((v316 < v162)) { u32::MAX } else { 0 });
										v321 = and_r(v315, v320);
										v322 = any(&v321);
										if v322 {
											'b50: {
												v326 = 2784u32.wrapping_add(16u32.wrapping_mul(v316));
												v330 = (((v161.wrapping_add(((v326.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v331 = (v330 == 0u32);
												v332 = splat(if v331 { u32::MAX } else { 0 });
												v333 = and_r(v321, v332);
												v337 = (((base_on(&v333, (v161.wrapping_add(((v326.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v339 = (v331 & ((v337 > 0u32)));
												if v339 {
													v342 = ifec6e8ea3526b709(cx, fp.wrapping_add(46080), v321, v179, v316);
													v343 = bsl_r(v321, splat(if v342 { u32::MAX } else { 0 }), splat(if v339 { u32::MAX } else { 0 }));
													v346 = v343;
													break 'b50;
												} else {
													v346 = splat(if v339 { u32::MAX } else { 0 });
													break 'b50;
												}
											}
											'b61: {
												v347 = v346;
												v348 = and_r(v321, v347);
												v349 = any(&v348);
												if v349 {
													v353 = v161.wrapping_add(((v326.wrapping_add(8u32) as u64)));
													v354 = (((v353 as u64)) as *const u32).read_unaligned();
													(((v353 as u64)) as *mut u32).write_unaligned(((v354 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v359 = bic_r(v321, v147);
											v360 = any(&v359);
											if v360 {
												v362 = v316.wrapping_add(1u32);
												(v315, v316) = (v359, v362);
												continue 'l28;
											} else {
												(v365, v366) = (v148, 0u32);
												break 'b42;
											}
										} else {
											(v365, v366) = (v148, 0u32);
											break 'b42;
										}
									} else {
										(v365, v366) = (v148, 0u32);
										break 'b42;
									}
								}
								'l42: loop {
									'b53: {
										v367 = any(&v365);
										if v367 {
											v372 = splat(if ((v366 < v162)) { u32::MAX } else { 0 });
											v373 = and_r(v365, v372);
											v374 = any(&v373);
											if v374 {
												'b62: {
													v378 = 2784u32.wrapping_add(16u32.wrapping_mul(v366));
													v382 = (((v161.wrapping_add(((v378.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v385 = splat(if ((((v382 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v386 = and_r(v373, v385);
													v387 = any(&v386);
													if v387 {
														(((v161.wrapping_add(((v378.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v396 = bic_r(v373, v147);
												v397 = any(&v396);
												if v397 {
													v399 = v366.wrapping_add(1u32);
													(v365, v366) = (v396, v399);
													continue 'l42;
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									if3e05f02836e3607(cx, fp.wrapping_add(46080), v148, v179);
									(v402, v403, v404, v405, v406, v407, v408) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									'l60: loop {
										'b71: {
											v409 = any(&v402);
											if v409 {
												v418 = splat(if ((v403 < v162)) { u32::MAX } else { 0 });
												v419 = and_r(v402, v418);
												v420 = any(&v419);
												if v420 {
													'b77: {
														v424 = 2784u32.wrapping_add(16u32.wrapping_mul(v403));
														v427 = (((v161.wrapping_add(((v424 as u64))) as u64)) as *const u32).read_unaligned();
														v431 = (((v161.wrapping_add(((v424.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v435 = (((v161.wrapping_add(((v424.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v437 = splat(if ((v435 != 0u32)) { u32::MAX } else { 0 });
														v438 = and_r(v419, v437);
														v439 = bic_r(v419, v438);
														v440 = bic_r(v439, v147);
														v441 = any(&v440);
														if v441 {
															v444 = i265d4bcb3eaf48ab(cx, fp.wrapping_add(46080), v440, v179, v403);
															(v455, v456, v457, v458, v459, v460, v461) = (v440, 0u32, v404, v405, v406, v407, v408);
															'l76: loop {
																v462 = any(&v455);
																if v462 {
																	v465 = splat(if ((v456 < v431)) { u32::MAX } else { 0 });
																	v466 = and_r(v455, v465);
																	v467 = any(&v466);
																	if v467 {
																		'b102: {
																			'b98: {
																				v475 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v427.wrapping_add(v456))) as u64))) as u64)) as *const u32).read_unaligned();
																				v479 = (((v161.wrapping_add(((v475.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v481 = splat(if ((v479 == 0u32)) { u32::MAX } else { 0 });
																				v482 = and_r(v466, v481);
																				v483 = bic_r(v466, v482);
																				v485 = splat(if ((v479 == 2u32)) { u32::MAX } else { 0 });
																				v486 = and_r(v483, v485);
																				v487 = bsl_r(v486, splat(3u32 as u32), splat(0u32 as u32));
																				v488 = orr_r(v482, v486);
																				v489 = bic_r(v483, v488);
																				v493 = (((base_on(&v489, (v161.wrapping_add(((v475.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v495 = splat(if ((v493 == 4294967295u32)) { u32::MAX } else { 0 });
																				v496 = bic_r(v489, v495);
																				v499 = (words1(bsl_r(v489, bsl_r(v496, splat(2u32 as u32), splat(1u32 as u32)), v487))[first(&v466) & 7] as u32);
																				if v444 {
																					if ((v499 == 3u32)) {
																						(v508, v509, v510, v511, v512) = (v457, v458, v459, v460, v461);
																						break 'b102;
																					} else {
																						break 'b98;
																					}
																				} else {
																					break 'b98;
																				}
																			}
																			if v467 {
																				'b116: {
																					if ((v499 == 0u32)) {
																						v520 = bsl_r(v466, add_r(v457, splat(1u32 as u32)), v457);
																						(v524, v525, v526, v527) = (v520, v458, v459, v460);
																						break 'b116;
																					} else {
																						if ((v499 == 1u32)) {
																							v531 = bsl_r(v466, add_r(v458, splat(1u32 as u32)), v458);
																							(v524, v525, v526, v527) = (v457, v531, v459, v460);
																							break 'b116;
																						} else {
																							if ((v499 == 2u32)) {
																								v536 = bsl_r(v466, add_r(v459, splat(1u32 as u32)), v459);
																								(v524, v525, v526, v527) = (v457, v458, v536, v460);
																								break 'b116;
																							} else {
																								v539 = bsl_r(v466, add_r(v460, splat(1u32 as u32)), v460);
																								(v524, v525, v526, v527) = (v457, v458, v459, v539);
																								break 'b116;
																							}
																						}
																					}
																				}
																				'b131: {
																					v528 = (v499 == 2u32);
																					if v528 {
																						'b134: {
																							v541 = (fp as u64).wrapping_add(46080);
																							core::ptr::copy((v179 as u64) as *const u8, (v541 as u64) as *mut u8, 24);
																							v543 = v475.wrapping_add(48u32);
																							v544 = (((v541 as u64)) as *const u64).read_unaligned();
																							v548 = (((v544.wrapping_add(((v543.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v549 = (((v541 as u64)) as *const u64).read_unaligned();
																							v553 = (((v549.wrapping_add(((v475.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v554 = (v548 == v553);
																							v555 = splat(if v554 { u32::MAX } else { 0 });
																							v556 = bic_r(v466, v555);
																							v557 = any(&v556);
																							if v557 {
																								v566 = (((v541 as u64)) as *const u64).read_unaligned();
																								v570 = (((v566.wrapping_add(((v543.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																								v573 = i9e4d7d775c623fcc(cx, fp.wrapping_add(48640), v556, v541, v548, v553, ((((v570 & 255u32)) == 255u32)));
																								v574 = bsl_r(v556, splat(if v573 { u32::MAX } else { 0 }), splat(if v554 { u32::MAX } else { 0 }));
																								v577 = v574;
																								break 'b134;
																							} else {
																								v577 = splat(if v554 { u32::MAX } else { 0 });
																								break 'b134;
																							}
																						}
																						v578 = bsl_r(v466, v577, splat(if v528 { u32::MAX } else { 0 }));
																						v560 = v578;
																						break 'b131;
																					} else {
																						v560 = splat(if v528 { u32::MAX } else { 0 });
																						break 'b131;
																					}
																				}
																				v561 = v560;
																				v562 = and_r(v466, v561);
																				v564 = bsl_r(v562, add_r(v461, splat(1u32 as u32)), v461);
																				(v508, v509, v510, v511, v512) = (v524, v525, v526, v527, v564);
																				break 'b102;
																			} else {
																				(v508, v509, v510, v511, v512) = (v457, v458, v459, v460, v461);
																				break 'b102;
																			}
																		}
																		v513 = bic_r(v466, v147);
																		v514 = any(&v513);
																		if v514 {
																			v580 = v456.wrapping_add(1u32);
																			(v455, v456, v457, v458, v459, v460, v461) = (v513, v580, v508, v509, v510, v511, v512);
																			continue 'l76;
																		} else {
																			(v447, v448, v449, v450, v451) = (v508, v509, v510, v511, v512);
																			break 'b77;
																		}
																	} else {
																		(v447, v448, v449, v450, v451) = (v457, v458, v459, v460, v461);
																		break 'b77;
																	}
																} else {
																	(v447, v448, v449, v450, v451) = (v457, v458, v459, v460, v461);
																	break 'b77;
																}
															}
														} else {
															(v447, v448, v449, v450, v451) = (v404, v405, v406, v407, v408);
															break 'b77;
														}
													}
													v452 = bic_r(v419, v147);
													v453 = any(&v452);
													if v453 {
														v583 = v403.wrapping_add(1u32);
														(v402, v403, v404, v405, v406, v407, v408) = (v452, v583, v447, v448, v449, v450, v451);
														continue 'l60;
													} else {
														(v411, v412, v413, v414, v415) = (v447, v448, v449, v451, v450);
														break 'b71;
													}
												} else {
													(v411, v412, v413, v414, v415) = (v404, v405, v406, v408, v407);
													break 'b71;
												}
											} else {
												(v411, v412, v413, v414, v415) = (v404, v405, v406, v408, v407);
												break 'b71;
											}
										}
										if v149 {
											v587 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v411));
											v589 = add_r(v587, mul_r(splat(4u32 as u32), v412));
											v591 = add_r(v589, mul_r(splat(4u32 as u32), v413));
											(v594, v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605, v606, v607) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v414, splat(0u32 as u32));
											'l78: loop {
												'b89: {
													v608 = any(&v594);
													if v608 {
														v619 = splat(if ((v595 < v162)) { u32::MAX } else { 0 });
														v620 = and_r(v594, v619);
														v621 = any(&v620);
														if v621 {
															'b99: {
																v625 = 2784u32.wrapping_add(16u32.wrapping_mul(v595));
																v628 = (((v161.wrapping_add(((v625 as u64))) as u64)) as *const u32).read_unaligned();
																v632 = (((v161.wrapping_add(((v625.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v636 = (((v161.wrapping_add(((v625.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v638 = splat(if ((v636 != 0u32)) { u32::MAX } else { 0 });
																v639 = and_r(v620, v638);
																v640 = any(&v639);
																if v640 {
																	v644 = bsl_r(v639, add_r(v596, splat(1u32 as u32)), v596);
																	v645 = (((fp as u64).wrapping_add(26880).wrapping_add(176u64).wrapping_add(first(&v639) as u64 * 216)) as *const u32).read_unaligned();
																	v646 = i5763a414063836ad(cx, fp.wrapping_add(46080), v639, v91, v645, v595, 0u32);
																	v647 = (v646 as i32);
																	v648 = i5763a414063836ad(cx, fp.wrapping_add(46080), v639, v91, v645, v595, 1u32);
																	v649 = (v648 as u32);
																	v650 = ceq_r(v597, splat(0u32 as u32));
																	v652 = orr_r(v650, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(splat(v647 as u32).0[r]), vreinterpretq_s32_u32(v598.0[r])) }]));
																	v653 = ceq_r(splat(v647 as u32), v598);
																	v657 = orr_r(v652, and_r(v653, clt_r(splat(v649 as u32), v599)));
																	v658 = and_r(v639, v657);
																	v659 = bsl_r(v658, splat(v647 as u32), v598);
																	v660 = bsl_r(v658, splat(v649 as u32), v599);
																	v661 = bsl_r(v658, splat(v636 as u32), v597);
																	(v664, v665, v666, v667, v668) = (v639, v644, v661, v659, v660);
																	break 'b99;
																} else {
																	(v664, v665, v666, v667, v668) = (v59, v596, v597, v598, v599);
																	break 'b99;
																}
															}
															'b113: {
																v669 = bic_r(v620, v664);
																v670 = bic_r(v669, v147);
																v671 = any(&v670);
																if v671 {
																	v673 = i265d4bcb3eaf48ab(cx, fp.wrapping_add(46080), v670, v179, v595);
																	(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696) = (v670, 0u32, v600, v601, v602, v603, v604, v605, v606, v607);
																	'l112: loop {
																		v697 = any(&v687);
																		if v697 {
																			v700 = splat(if ((v688 < v632)) { u32::MAX } else { 0 });
																			v701 = and_r(v687, v700);
																			v702 = any(&v701);
																			if v702 {
																				'b138: {
																					'b137: {
																						v705 = v628.wrapping_add(v688);
																						v710 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v705)) as u64))) as u64)) as *const u32).read_unaligned();
																						v714 = (((v161.wrapping_add(((v710.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v715 = v710.wrapping_add(48u32);
																						v719 = (((v161.wrapping_add(((v710.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v721 = splat(if ((v719 == 0u32)) { u32::MAX } else { 0 });
																						v722 = and_r(v701, v721);
																						v723 = bic_r(v701, v722);
																						v725 = splat(if ((v719 == 2u32)) { u32::MAX } else { 0 });
																						v726 = and_r(v723, v725);
																						v727 = bsl_r(v726, splat(3u32 as u32), splat(0u32 as u32));
																						v728 = orr_r(v722, v726);
																						v729 = bic_r(v723, v728);
																						v733 = (((base_on(&v729, (v161.wrapping_add(((v710.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v735 = splat(if ((v733 == 4294967295u32)) { u32::MAX } else { 0 });
																						v736 = bic_r(v729, v735);
																						v739 = (words1(bsl_r(v729, bsl_r(v736, splat(2u32 as u32), splat(1u32 as u32)), v727))[first(&v701) & 7] as u32);
																						if v673 {
																							if ((v739 == 3u32)) {
																								(v748, v749, v750, v751, v752, v753, v754, v755) = (v689, v690, v691, v692, v693, v694, v695, v696);
																								break 'b138;
																							} else {
																								break 'b137;
																							}
																						} else {
																							break 'b137;
																						}
																					}
																					if v702 {
																						v760 = (v710.wrapping_add(8u32) as u64);
																						v762 = (((v161.wrapping_add(v760) as u64)) as *const u32).read_unaligned();
																						(v765, v766, v767) = (v701, 0u32, splat(4294967295u32 as u32));
																						'l143: loop {
																							'b148: {
																								v768 = any(&v765);
																								if v768 {
																									'b149: {
																										v796 = (v766 < 8u32);
																										if v796 {
																											v800 = bsl_r(v765, ceq_r(v767, splat(4294967295u32 as u32)), splat(if v796 { u32::MAX } else { 0 }));
																											v803 = v800;
																											break 'b149;
																										} else {
																											v803 = splat(if v796 { u32::MAX } else { 0 });
																											break 'b149;
																										}
																									}
																									v804 = v803;
																									v805 = and_r(v765, v804);
																									v806 = any(&v805);
																									if v806 {
																										'b162: {
																											v808 = (v762 != 0u32);
																											if v808 {
																												v816 = (((v161.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v766))) as u64))) as u64)) as *const u32).read_unaligned();
																												v818 = bsl_r(v805, splat(if ((v816 == v762)) { u32::MAX } else { 0 }), splat(if v808 { u32::MAX } else { 0 }));
																												v821 = v818;
																												break 'b162;
																											} else {
																												v821 = splat(if v808 { u32::MAX } else { 0 });
																												break 'b162;
																											}
																										}
																										v822 = v821;
																										v823 = and_r(v805, v822);
																										v824 = bsl_r(v823, splat(v766 as u32), v767);
																										v825 = bic_r(v805, v147);
																										v826 = any(&v825);
																										if v826 {
																											v828 = v766.wrapping_add(1u32);
																											(v765, v766, v767) = (v825, v828, v824);
																											continue 'l143;
																										} else {
																											v770 = v824;
																											break 'b148;
																										}
																									} else {
																										v770 = v767;
																										break 'b148;
																									}
																								} else {
																									v770 = v767;
																									break 'b148;
																								}
																							}
																							'b154: {
																								v771 = bic_r(v701, v147);
																								if any(&v771) { (((v161.wrapping_add(((v710.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v770)[last(&v771)] as u32)); }
																								v776 = ceq_r(v770, splat(4294967295u32 as u32));
																								v777 = (v739 == 0u32);
																								v779 = and_r(v776, splat(if v777 { u32::MAX } else { 0 }));
																								v780 = and_r(v771, v779);
																								v782 = bsl_r(v780, add_r(v689, splat(1u32 as u32)), v689);
																								v785 = v161.wrapping_add(((v710.wrapping_add(28u32) as u64)));
																								v786 = (((base_on(&v771, (v785 as u64)) as u64)) as *const u32).read_unaligned();
																								v788 = cgt_r(splat(v786 as u32), v690);
																								v789 = and_r(v771, v788);
																								v790 = (((base_on(&v789, (v785 as u64)) as u64)) as *const u32).read_unaligned();
																								v791 = bsl_r(v789, splat(v790 as u32), v690);
																								v792 = ib66b28ff471ff25e(cx, fp.wrapping_add(46080), v771, v161, v710);
																								v794 = bsl_r(v771, add_r(v691, splat(v792 as u32)), v691);
																								if v777 {
																									v832 = bsl_r(v771, add_r(v692, splat(1u32 as u32)), v692);
																									v834 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v692));
																									{ let i = words1(v834); stj_u32(v771, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v841, v842, v843, v844, v845) = (v832, v693, v694, v695, v696);
																									break 'b154;
																								} else {
																									if ((v739 == 1u32)) {
																										v848 = bsl_r(v771, add_r(v693, splat(1u32 as u32)), v693);
																										v850 = add_r(v587, mul_r(splat(4u32 as u32), v693));
																										{ let i = words1(v850); stj_u32(v771, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v841, v842, v843, v844, v845) = (v692, v848, v694, v695, v696);
																										break 'b154;
																									} else {
																										'b167: {
																											v855 = (v739 == 2u32);
																											if v855 {
																												'b173: {
																													v857 = (fp as u64).wrapping_add(46080);
																													if any(&v771) { core::ptr::copy((v179 as u64) as *const u8, (v857 as u64) as *mut u8, 24); }
																													v859 = (((base_on(&v771, (v857 as u64)) as u64)) as *const u64).read_unaligned();
																													v863 = (((base_on(&v771, (v859.wrapping_add(((v715.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v864 = (((base_on(&v771, (v857 as u64)) as u64)) as *const u64).read_unaligned();
																													v866 = (((base_on(&v771, (v864.wrapping_add(v760) as u64)) as u64)) as *const u32).read_unaligned();
																													v867 = (v863 == v866);
																													v868 = splat(if v867 { u32::MAX } else { 0 });
																													v869 = bic_r(v771, v868);
																													v870 = any(&v869);
																													if v870 {
																														v879 = (((v857 as u64)) as *const u64).read_unaligned();
																														v883 = (((v879.wrapping_add(((v715.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																														v886 = i9e4d7d775c623fcc(cx, fp.wrapping_add(48640), v869, v857, v863, v866, ((((v883 & 255u32)) == 255u32)));
																														v887 = bsl_r(v869, splat(if v886 { u32::MAX } else { 0 }), splat(if v867 { u32::MAX } else { 0 }));
																														v890 = v887;
																														break 'b173;
																													} else {
																														v890 = splat(if v867 { u32::MAX } else { 0 });
																														break 'b173;
																													}
																												}
																												v891 = bsl_r(v771, v890, splat(if v855 { u32::MAX } else { 0 }));
																												v873 = v891;
																												break 'b167;
																											} else {
																												v873 = splat(if v855 { u32::MAX } else { 0 });
																												break 'b167;
																											}
																										}
																										'b180: {
																											v874 = v873;
																											v875 = and_r(v771, v874);
																											v876 = bic_r(v771, v874);
																											v877 = any(&v875);
																											if v877 {
																												v894 = bsl_r(v875, add_r(v694, splat(1u32 as u32)), v694);
																												v896 = add_r(v589, mul_r(splat(4u32 as u32), v694));
																												{ let i = words1(v896); stj_u32(v875, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v902 = v894;
																												break 'b180;
																											} else {
																												v902 = v694;
																												break 'b180;
																											}
																										}
																										v903 = any(&v876);
																										if v903 {
																											if v855 {
																												v908 = bsl_r(v876, add_r(v695, splat(1u32 as u32)), v695);
																												v910 = add_r(v589, mul_r(splat(4u32 as u32), v695));
																												{ let i = words1(v910); stj_u32(v876, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v841, v842, v843, v844, v845) = (v692, v693, v902, v908, v696);
																												break 'b154;
																											} else {
																												v916 = bsl_r(v876, add_r(v696, splat(1u32 as u32)), v696);
																												v918 = add_r(v591, mul_r(splat(4u32 as u32), v696));
																												{ let i = words1(v918); stj_u32(v876, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v841, v842, v843, v844, v845) = (v692, v693, v902, v695, v916);
																												break 'b154;
																											}
																										} else {
																											(v841, v842, v843, v844, v845) = (v692, v693, v902, v695, v696);
																											break 'b154;
																										}
																									}
																								}
																							}
																							(v923, v924, v925) = (v771, 0u32, splat(v715 as u32));
																							'l159: loop {
																								'b172: {
																									v926 = any(&v923);
																									if v926 {
																										v931 = splat(if ((v924 < v714)) { u32::MAX } else { 0 });
																										v932 = and_r(v923, v931);
																										v933 = any(&v932);
																										if v933 {
																											v936 = add_r(v925, splat(8u32 as u32));
																											v939 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v932, v936), 1);
																											v944 = bsl_r(v932, add_r(v925, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v939)))), v925);
																											v945 = bic_r(v932, v147);
																											v946 = any(&v945);
																											if v946 {
																												v949 = v924.wrapping_add(1u32);
																												(v923, v924, v925) = (v945, v949, v944);
																												continue 'l159;
																											} else {
																												v928 = v944;
																												break 'b172;
																											}
																										} else {
																											v928 = v925;
																											break 'b172;
																										}
																									} else {
																										v928 = v925;
																										break 'b172;
																									}
																								}
																								if v673 {
																									v952 = add_r(v928, splat(12u32 as u32));
																									v954 = add64(splat64(v161 as u64), cat_w(v952, R([vdupq_n_u32(0); 1])));
																									v955 = ld_u32(base_on(&v771, 0u64.wrapping_add((v161 as u64))), ix_on(v771, v952), 1);
																									{ let i = words1(v952); stj_u32(v771, orr_r(v955, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v748, v749, v750, v751, v752, v753, v754, v755) = (v782, v791, v794, v841, v842, v843, v844, v845);
																									break 'b138;
																								} else {
																									(v748, v749, v750, v751, v752, v753, v754, v755) = (v782, v791, v794, v841, v842, v843, v844, v845);
																									break 'b138;
																								}
																							}
																						}
																					} else {
																						(v748, v749, v750, v751, v752, v753, v754, v755) = (v689, v690, v691, v692, v693, v694, v695, v696);
																						break 'b138;
																					}
																				}
																				v756 = bic_r(v701, v147);
																				v757 = any(&v756);
																				if v757 {
																					v960 = v688.wrapping_add(1u32);
																					(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696) = (v756, v960, v748, v749, v750, v751, v752, v753, v754, v755);
																					continue 'l112;
																				} else {
																					(v676, v677, v678, v679, v680, v681, v682, v683) = (v748, v749, v750, v751, v752, v753, v754, v755);
																					break 'b113;
																				}
																			} else {
																				(v676, v677, v678, v679, v680, v681, v682, v683) = (v689, v690, v691, v692, v693, v694, v695, v696);
																				break 'b113;
																			}
																		} else {
																			(v676, v677, v678, v679, v680, v681, v682, v683) = (v689, v690, v691, v692, v693, v694, v695, v696);
																			break 'b113;
																		}
																	}
																} else {
																	(v676, v677, v678, v679, v680, v681, v682, v683) = (v600, v601, v602, v603, v604, v605, v606, v607);
																	break 'b113;
																}
															}
															v684 = bic_r(v620, v147);
															v685 = any(&v684);
															if v685 {
																v963 = v595.wrapping_add(1u32);
																(v594, v595, v596, v597, v598, v599, v600, v601, v602, v603, v604, v605, v606, v607) = (v684, v963, v665, v666, v667, v668, v676, v677, v678, v679, v680, v681, v682, v683);
																continue 'l78;
															} else {
																(v610, v611, v612, v613, v614, v615, v616) = (v665, v677, v676, v678, v666, v667, v668);
																break 'b89;
															}
														} else {
															(v610, v611, v612, v613, v614, v615, v616) = (v596, v601, v600, v602, v597, v598, v599);
															break 'b89;
														}
													} else {
														(v610, v611, v612, v613, v614, v615, v616) = (v596, v601, v600, v602, v597, v598, v599);
														break 'b89;
													}
												}
												if v149 {
													'b107: {
														v966 = v161.wrapping_add(476u64);
														v967 = ibb91816e976a488a(cx, fp.wrapping_add(46080), v148, v161, v162);
														(((v966 as u64)) as *mut u32).write_unaligned(v967);
														(((v161.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v148)] as u32));
														(((v161.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v611)[last(&v148)] as u32));
														(((v161.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v411)[last(&v148)] as u32));
														(((v165 as u64)) as *mut u32).write_unaligned(v166);
														(((v161.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v412)[last(&v148)] as u32));
														(((v161.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v587)[last(&v148)] as u32));
														(((v161.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v413)[last(&v148)] as u32));
														(((v161.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v589)[last(&v148)] as u32));
														(((v161.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v148)] as u32));
														(((v161.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v591)[last(&v148)] as u32));
														(((v161.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v612)[last(&v148)] as u32));
														(((v161.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v414)[last(&v148)] as u32));
														(((v161.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v613)[last(&v148)] as u32));
														v995 = cne_r(v614, splat(0u32 as u32));
														v996 = and_r(v148, v995);
														v997 = any(&v996);
														if v997 {
															(((v161.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v614)[last(&v996)] as u32));
															(((v161.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v615)[last(&v996)] as i32));
															(((v161.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v616)[last(&v996)] as u32));
															break 'b107;
														} else {
															break 'b107;
														}
													}
													v1008 = v117.wrapping_add(412u64);
													v1009 = (((v173 as u64)) as *const u32).read_unaligned();
													(((v1008 as u64)) as *mut u32).write_unaligned(v1009.wrapping_sub(320u32));
													v1013 = cne_r(v610, splat(0u32 as u32));
													v1014 = and_r(v148, v1013);
													v1015 = any(&v1014);
													if v1015 {
														(((v118 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v614))[last(&v1014)] as u32));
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
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74545e635a39fc7e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	'b3: {
		v16 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v39 = i6c2029adf23c09f0(cx, fp.wrapping_add(11264), v16, a0, a1);
		v40 = i103b8b3bce299b15(cx, fp.wrapping_add(11264), v16, a0);
		v42 = lda_u32(add64(v39, splat64(328u64 as u64)), v16);
		v44 = ceq_r(v42, splat(810440018u32 as u32));
		v45 = and_r(v16, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(v39, splat64(64u64 as u64)), v45);
			v50 = ceq_r(v49, splat(809911634u32 as u32));
			v51 = v50;
			v52 = and_r(v45, v51);
			v54 = lda_u32(add64(v39, splat64(68u64 as u64)), v52);
			v57 = and_r(v50, cgt_r(v54, splat(0u32 as u32)));
			v58 = and_r(v45, v57);
			v59 = bic_r(v45, v57);
			v61 = lda_u32(add64(v39, splat64(72u64 as u64)), v58);
			v62 = bsl_r(v59, splat(4294967295u32 as u32), v61);
			v63 = i14844103b0fe4958(cx, fp.wrapping_add(11264), v45, a0, v62);
			v65 = lda_u32(add64(v39, splat64(336u64 as u64)), v45);
			v67 = lda_u32(add64(v39, splat64(332u64 as u64)), v45);
			v69 = clt_r(v65, v67);
			v70 = bic_r(v45, v69);
			v72 = add_r(v63, bsl_r(v70, v67, v65));
			v73 = add64(v39, splat64(344u64 as u64));
			v74 = lda_u32(v73, v45);
			v76 = lda_u32(add64(v39, splat64(348u64 as u64)), v45);
			v77 = add64(v73, splat64(48u64 as u64));
			v78 = fla((fp as u64).wrapping_add(8704), 80);
			v79 = add64(splat64(a2 as u64), v78);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v77, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v63, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v72, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v74, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v45, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v108 = v45;
			break 'b3;
		} else {
			v108 = v20;
			break 'b3;
		}
	}
	v109 = bic_r(v16, v108);
	v110 = any(&v109);
	if v110 {
		v113 = lda_u64(add64(v39, splat64(336u64 as u64)), v109);
		v115 = add64(v39, v113);
		v117 = lda_u64(add64(v39, splat64(344u64 as u64)), v109);
		v119 = add64(v39, v117);
		v121 = lda_u64(add64(v39, splat64(352u64 as u64)), v109);
		v123 = add64(v39, v121);
		v125 = lda_u32(add64(v115, splat64(8u64 as u64)), v109);
		v127 = lda_u32(add64(v39, splat64(444u64 as u64)), v109);
		v128 = cne_r(v127, splat(0u32 as u32));
		v129 = v128;
		v130 = and_r(v109, v129);
		v131 = add64(v39, splat64(392u64 as u64));
		v132 = lda_u64(v131, v130);
		v135 = and_r(v128, ne64(v132, splat64(0u64 as u64)));
		v136 = and_r(v109, v135);
		v137 = bic_r(v109, v135);
		v138 = lda_u64(v131, v136);
		v141 = bsl_w(v137, splat64(0u64 as u64), add64(v39, v138));
		v142 = i7acbdd3063e0bc19(cx, fp.wrapping_add(11264), v109, v39);
		v144 = lda_u32(add64(v115, splat64(4u64 as u64)), v109);
		v147 = cne_r(and_r(v144, splat(64u32 as u32)), splat(0u32 as u32));
		v148 = and_r(v109, v147);
		v149 = bic_r(v109, v147);
		v151 = lda_u32(add64(v115, splat64(208u64 as u64)), v148);
		v152 = bsl_r(v149, splat(4294967295u32 as u32), v151);
		v153 = add64(v39, splat64(432u64 as u64));
		v154 = lda_u32(v153, v109);
		v156 = lda_u32(add64(v39, splat64(436u64 as u64)), v109);
		v157 = add64(v153, splat64(48u64 as u64));
		v158 = fla((fp as u64).wrapping_add(8704), 80);
		v159 = add64(splat64(a2 as u64), v158);
		stj_u64(v109, v115, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v119, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v157, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v141, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v127, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v142, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v156, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v109, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `ch_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7457d82fbd447414(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v0: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v48: u32;
	let mut v46: u32;
	let mut v54: u32;
	let mut v52: u32;
	let mut v60: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v78: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v96: u32;
	let mut v94: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	'b3: {
		v0 = k;
		v24 = (((a1 as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v41 = fla((fp as u64).wrapping_add(7936), 216);
		cpy(at((fp as u64).wrapping_add(7936), iota(0), 216), l64(a0), &v0, 176);
		if ((v24 == 18446744073709551615u64)) {
			v48 = 4294967295u32;
			break 'b3;
		} else {
			v46 = (v24 as u32);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		if ((v26 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b6;
		} else {
			v52 = (v26 as u32);
			v54 = v52;
			break 'b6;
		}
	}
	'b9: {
		if ((v28 == 18446744073709551615u64)) {
			v60 = 4294967295u32;
			break 'b9;
		} else {
			v58 = (v28 as u32);
			v60 = v58;
			break 'b9;
		}
	}
	'b12: {
		if ((v30 == 18446744073709551615u64)) {
			v66 = 4294967295u32;
			break 'b12;
		} else {
			v64 = (v30 as u32);
			v66 = v64;
			break 'b12;
		}
	}
	'b15: {
		if ((v32 == 18446744073709551615u64)) {
			v72 = 4294967295u32;
			break 'b15;
		} else {
			v70 = (v32 as u32);
			v72 = v70;
			break 'b15;
		}
	}
	'b18: {
		if ((v34 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v34 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		if ((v36 == 18446744073709551615u64)) {
			v84 = 4294967295u32;
			break 'b21;
		} else {
			v82 = (v36 as u32);
			v84 = v82;
			break 'b21;
		}
	}
	'b24: {
		if ((v38 == 18446744073709551615u64)) {
			v90 = 4294967295u32;
			break 'b24;
		} else {
			v88 = (v38 as u32);
			v90 = v88;
			break 'b24;
		}
	}
	'b27: {
		if ((v40 == 18446744073709551615u64)) {
			v96 = 4294967295u32;
			break 'b27;
		} else {
			v94 = (v40 as u32);
			v96 = v94;
			break 'b27;
		}
	}
	v97 = fla((fp as u64).wrapping_add(14848), 216);
	v98 = add64(splat64(a2 as u64), v97);
	v99 = add64(v98, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), at((fp as u64).wrapping_add(7936).wrapping_add(0u64), iota(0), 216), &v0, 176);
	stj_u32(v0, splat(v48 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v54 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v60 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v66 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v72 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v78 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v84 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v90 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v96 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7499c5532f0d43d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v100: u64;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v72: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v73: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	'b5: {
		v0 = k;
		v13 = add64(a0, splat64(200u64 as u64));
		v14 = fla((fp as u64).wrapping_add(11776), 56);
		cpy(at((fp as u64).wrapping_add(11776), iota(0), 56), l64(v13), &v0, 56);
		v16 = fla((fp as u64).wrapping_add(11828), 56);
		v17 = ld_u32(((fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v18 = ceq_r(v17, splat(2u32 as u32));
		v19 = v18;
		v20 = and_r(v0, v19);
		v21 = fla((fp as u64).wrapping_add(11820), 56);
		v22 = ld_u32(((fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v24 = and_r(v18, ceq_r(v22, splat(1u32 as u32)));
		v25 = v24;
		v26 = and_r(v0, v25);
		v27 = fla((fp as u64).wrapping_add(11816), 56);
		v28 = ld_u32(((fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v31 = and_r(v24, cne_r(v28, splat(0u32 as u32)));
		v32 = and_r(v0, v31);
		v33 = bic_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = fla((fp as u64).wrapping_add(9728), 4);
			v100 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v33, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v38 = i6b0d1a7527650094(cx, fp.wrapping_add(11776), v33, a0, a1, a2, a3, v100);
			v40 = ceq_r(v38, splat(4294967295u32 as u32));
			v41 = and_r(v33, v40);
			v42 = orr_r(v32, v41);
			v43 = bic_r(v33, v42);
			v44 = any(&v43);
			if v44 {
				v49 = fla((fp as u64).wrapping_add(17408), 56);
				cpy(at((fp as u64).wrapping_add(17408), iota(0), 56), l64(v13), &v43, 56);
				v51 = ld_u64(((fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v52 = fla((fp as u64).wrapping_add(17440), 56);
				v53 = ld_u32(((fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v58 = lda_u32_o(add64(v51, mul64(cat_w(add_r(v53, a3), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v43);
				v59 = i1a9b9e697edaab4d(cx, fp.wrapping_add(19968), v43, a0, v58);
				v60 = add64(a0, splat64(216u64 as u64));
				v61 = lda_u64(v60, v43);
				v64 = lda_u32_o(add64(v61, cat_w(v38, R([vdupq_n_u32(0); 1]))), v43);
				(v67, v68, v69) = (v43, v64, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v70 = any(&v67);
						if v70 {
							v76 = cne_r(v68, splat(0u32 as u32));
							v77 = and_r(v67, v76);
							v78 = any(&v77);
							if v78 {
								v81 = sub_r(v68, splat(1u32 as u32));
								v82 = ie9659d80926ac8a9(cx, fp.wrapping_add(11776), v77, a0, a1, a2, v59, v81);
								v83 = v82;
								v84 = and_r(v77, v83);
								v86 = bsl_r(v84, add_r(v69, splat(1u32 as u32)), v69);
								v87 = bic_r(v77, v42);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(v60, v87);
									v92 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v97 = lda_u32(add64(v91, cat_w(add_r(v92, mul_r(splat(4u32 as u32), v81)), R([vdupq_n_u32(0); 1]))), v87);
									(v67, v68, v69) = (v87, v97, v86);
									continue 'l6;
								} else {
									v72 = v86;
									break 'b11;
								}
							} else {
								v72 = v69;
								break 'b11;
							}
						} else {
							v72 = v69;
							break 'b11;
						}
					}
					v73 = bsl_r(v43, v72, splat(0u32 as u32));
					v47 = v73;
					break 'b5;
				}
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v47 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v47;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75292d8800a24250(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v69: u32;
	let mut v51: bool;
	let mut v65: u64;
	let mut v66: u32;
	'b4: {
		v1 = k;
		v16 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = v16.wrapping_add(8u32.wrapping_mul(a3));
		v19 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v1, a0, v18, 0u32, 4u32);
		v20 = (v19 as u32);
		v21 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v1, a0, v18, 4u32, 4u32);
		v22 = (v21 as u32);
		v24 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
		v25 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v1, a0, v20, v24, 4u32);
		v26 = (v25 as u32);
		v28 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v1, a0, v20, v24.wrapping_add(4u32), 4u32);
		v29 = (v28 as u32);
		if ((v26 < v29)) {
			(v32, v33) = (v26, v29);
			'l3: loop {
				'b9: {
					v35 = v32.wrapping_add(v33).wrapping_shr(1u32 as u32);
					v37 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v1, a0, v22, 8u32.wrapping_mul(v35), 4u32);
					if ((((v37 as u32)) < a4)) {
						v46 = v35.wrapping_add(1u32);
						(v49, v50) = (v46, v33);
						break 'b9;
					} else {
						(v49, v50) = (v32, v35);
						break 'b9;
					}
				}
				v51 = any(&v1);
				if v51 {
					if ((v49 < v50)) {
						(v32, v33) = (v49, v50);
						continue 'l3;
					} else {
						v41 = v49;
						break 'b4;
					}
				} else {
					v41 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = v26;
			break 'b4;
		}
	}
	'b12: {
		if ((v41 < v29)) {
			v58 = 8u32.wrapping_mul(v41);
			v59 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v1, a0, v22, v58, 4u32);
			if ((((v59 as u32)) == a4)) {
				v65 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v1, a0, v22, v58.wrapping_add(4u32), 4u32);
				v66 = (v65 as u32);
				v69 = v66;
				break 'b12;
			} else {
				v69 = 0u32;
				break 'b12;
			}
		} else {
			v69 = 0u32;
			break 'b12;
		}
	}
	return v69;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75437aae14c30e74(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> u64 {
	let mut v14: u64;
	let mut v21: u64;
	let mut v28: u64;
	let mut v35: u64;
	v14 = (0u64 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(0u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32));
	v21 = (v14 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(6u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32));
	v28 = (v21 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(12u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32));
	v35 = (v28 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(18u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32));
	return ((v35 | 1u64.wrapping_shl(((((((((a2.wrapping_shr(24u64 as u32) as u32)) & 63u32)) & 63u32)) as u64)) as u32)));
}

