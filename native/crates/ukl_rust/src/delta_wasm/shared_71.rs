//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id7cdba35c0760545(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v28: R<2>;
	let mut v59: R<2>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<4>;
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
	let mut v132: R<2>;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v158: R<2>;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: R<2>;
	let mut v170: u32;
	let mut v171: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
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
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v255: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v220: u32;
	let mut v224: u32;
	let mut v225: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v270: bool;
	let mut v317: bool;
	let mut v243: bool;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v234: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: u32;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v274: u64;
	let mut v275: u32;
	let mut v280: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v290: u32;
	let mut v294: u32;
	let mut v295: bool;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v248: R<2>;
	let mut v250: u32;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v326: u32;
	let mut v330: u32;
	let mut v331: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v337: u32;
	let mut v339: bool;
	let mut v367: bool;
	let mut v304: u32;
	let mut v342: bool;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v378: u32;
	let mut v382: u32;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v402: R<2>;
	let mut v403: u32;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v312: u32;
	let mut v353: u64;
	let mut v354: u32;
	let mut v409: bool;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v362: u32;
	let mut v399: u32;
	let mut v424: u32;
	let mut v427: u32;
	let mut v431: u32;
	let mut v435: u32;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v444: bool;
	let mut v455: R<2>;
	let mut v456: u32;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v587: R<2>;
	let mut v589: R<2>;
	let mut v591: R<2>;
	let mut v594: R<2>;
	let mut v595: u32;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v462: bool;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v608: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v583: u32;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v475: u32;
	let mut v479: u32;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v493: u32;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: u32;
	let mut v625: u32;
	let mut v628: u32;
	let mut v632: u32;
	let mut v636: u32;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v644: R<2>;
	let mut v645: u32;
	let mut v646: i64;
	let mut v647: i32;
	let mut v648: i64;
	let mut v649: u32;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v966: u64;
	let mut v967: u32;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v673: bool;
	let mut v687: R<2>;
	let mut v688: u32;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v1008: u64;
	let mut v1009: u32;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v580: u32;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v697: bool;
	let mut v684: R<2>;
	let mut v685: bool;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: bool;
	let mut v963: u32;
	let mut v541: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v553: u32;
	let mut v554: bool;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v560: R<2>;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v705: u32;
	let mut v710: u32;
	let mut v714: u32;
	let mut v715: u32;
	let mut v719: u32;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v733: u32;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v739: u32;
	let mut v566: u64;
	let mut v570: u32;
	let mut v573: bool;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v578: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v760: u64;
	let mut v762: u32;
	let mut v765: R<2>;
	let mut v766: u32;
	let mut v767: R<2>;
	let mut v960: u32;
	let mut v768: bool;
	let mut v796: bool;
	let mut v770: R<2>;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v771: R<2>;
	let mut v776: R<2>;
	let mut v777: bool;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v785: u64;
	let mut v786: u32;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: u32;
	let mut v791: R<2>;
	let mut v792: u32;
	let mut v794: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v808: bool;
	let mut v923: R<2>;
	let mut v924: u32;
	let mut v925: R<2>;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v855: bool;
	let mut v816: u32;
	let mut v818: R<2>;
	let mut v821: R<2>;
	let mut v926: bool;
	let mut v857: u64;
	let mut v859: u64;
	let mut v863: u32;
	let mut v864: u64;
	let mut v866: u32;
	let mut v867: bool;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v873: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: bool;
	let mut v928: R<2>;
	let mut v879: u64;
	let mut v883: u32;
	let mut v886: bool;
	let mut v887: R<2>;
	let mut v890: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v828: u32;
	let mut v936: R<2>;
	let mut v939: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v902: R<2>;
	let mut v949: u32;
	let mut v952: R<2>;
	let mut v954: R<4>;
	let mut v955: R<2>;
	let mut v903: bool;
	let mut v908: R<2>;
	let mut v910: R<2>;
	let mut v916: R<2>;
	let mut v918: R<2>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 2]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(62976);
	ifda0216f638d56dc(cx, fp.wrapping_add(46080), v28, v91.wrapping_sub(v92));
	v95 = fla((fp as u64).wrapping_add(7936), 176);
	v96 = (l64(v95)[first(&v28) & 7] as u64);
	core::ptr::copy((v96 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v98 = ic2c17aa8155b9af3(cx, fp.wrapping_add(46080), v28, a27);
	if ((v98 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v102 = ib9bd12cf59c960a7(cx, fp.wrapping_add(46080), v28, v98);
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
					ic61a8b5bf0000455(cx, fp.wrapping_add(46080), v148, splat64(v91 as u64), v109, v153.wrapping_sub(v154));
					v158 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(176u64)) as *const u8, iota(0), 216);
					v160 = (((v106.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v161 = if4efe24dd03617c6(cx, fp.wrapping_add(46080), v148, v91, v160);
					v162 = i87b0855cf99d6315(cx, fp.wrapping_add(46080), v148, v91, v109);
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
													v243 = i1b29bb8c80bf4452(cx, fp.wrapping_add(46080), v227, v161, v220);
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
									v238 = (words2(bsl_r(v236, splat(0u32 as u32), splat(1u32 as u32)))[first(&v187) & 7] as u32);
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
						i7fe0da3e2e1e677b(cx, fp.wrapping_add(46080), v148, v161, v162, v164, v178, v179.wrapping_sub(v180));
						i60fb9c5fcfb8d846(cx, fp.wrapping_add(46080), v148, v179);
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
												v295 = i273c5eb020c2e9d2(cx, fp.wrapping_add(46080), v259, v179, v284, v294, true);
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
													v342 = if7e27833ce0f01f8(cx, fp.wrapping_add(46080), v321, v179, v316);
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
									i60fb9c5fcfb8d846(cx, fp.wrapping_add(46080), v148, v179);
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
															v444 = i6e8c7b87e232e04a(cx, fp.wrapping_add(46080), v440, v179, v403);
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
																				v499 = (words2(bsl_r(v489, bsl_r(v496, splat(2u32 as u32), splat(1u32 as u32)), v487))[first(&v466) & 7] as u32);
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
																								v573 = i273c5eb020c2e9d2(cx, fp.wrapping_add(48640), v556, v541, v548, v553, ((((v570 & 255u32)) == 255u32)));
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
																	v646 = ibe3165bddf80fd75(cx, fp.wrapping_add(46080), v639, v91, v645, v595, 0u32);
																	v647 = (v646 as i32);
																	v648 = ibe3165bddf80fd75(cx, fp.wrapping_add(46080), v639, v91, v645, v595, 1u32);
																	v649 = (v648 as u32);
																	v650 = ceq_r(v597, splat(0u32 as u32));
																	v652 = orr_r(v650, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(splat(v647 as u32).0[r]), vreinterpretq_s32_u32(v598.0[r])); r += 1; } R(_o) }));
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
																	v673 = i6e8c7b87e232e04a(cx, fp.wrapping_add(46080), v670, v179, v595);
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
																						v739 = (words2(bsl_r(v729, bsl_r(v736, splat(2u32 as u32), splat(1u32 as u32)), v727))[first(&v701) & 7] as u32);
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
																								if any(&v771) { (((v161.wrapping_add(((v710.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v770)[last(&v771)] as u32)); }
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
																								v792 = i59ea1f512f47d581(cx, fp.wrapping_add(46080), v771, v161, v710);
																								v794 = bsl_r(v771, add_r(v691, splat(v792 as u32)), v691);
																								if v777 {
																									v832 = bsl_r(v771, add_r(v692, splat(1u32 as u32)), v692);
																									v834 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v692));
																									{ let i = words2(v834); stj_u32(v771, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v841, v842, v843, v844, v845) = (v832, v693, v694, v695, v696);
																									break 'b154;
																								} else {
																									if ((v739 == 1u32)) {
																										v848 = bsl_r(v771, add_r(v693, splat(1u32 as u32)), v693);
																										v850 = add_r(v587, mul_r(splat(4u32 as u32), v693));
																										{ let i = words2(v850); stj_u32(v771, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																														v886 = i273c5eb020c2e9d2(cx, fp.wrapping_add(48640), v869, v857, v863, v866, ((((v883 & 255u32)) == 255u32)));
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
																												{ let i = words2(v896); stj_u32(v875, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												{ let i = words2(v910); stj_u32(v876, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v841, v842, v843, v844, v845) = (v692, v693, v902, v908, v696);
																												break 'b154;
																											} else {
																												v916 = bsl_r(v876, add_r(v696, splat(1u32 as u32)), v696);
																												v918 = add_r(v591, mul_r(splat(4u32 as u32), v696));
																												{ let i = words2(v918); stj_u32(v876, splat(v705 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									v954 = add64(splat64(v161 as u64), cat_w(v952, R([vdupq_n_u32(0); 2])));
																									v955 = ld_u32(base_on(&v771, 0u64.wrapping_add((v161 as u64))), ix_on(v771, v952), 1);
																									{ let i = words2(v952); stj_u32(v771, orr_r(v955, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
														v967 = i871276be422b5314(cx, fp.wrapping_add(46080), v148, v161, v162);
														(((v966 as u64)) as *mut u32).write_unaligned(v967);
														(((v161.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v610)[last(&v148)] as u32));
														(((v161.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v611)[last(&v148)] as u32));
														(((v161.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v411)[last(&v148)] as u32));
														(((v165 as u64)) as *mut u32).write_unaligned(v166);
														(((v161.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v412)[last(&v148)] as u32));
														(((v161.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v587)[last(&v148)] as u32));
														(((v161.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v413)[last(&v148)] as u32));
														(((v161.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v589)[last(&v148)] as u32));
														(((v161.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v148)] as u32));
														(((v161.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v591)[last(&v148)] as u32));
														(((v161.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v612)[last(&v148)] as u32));
														(((v161.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v414)[last(&v148)] as u32));
														(((v161.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v613)[last(&v148)] as u32));
														v995 = cne_r(v614, splat(0u32 as u32));
														v996 = and_r(v148, v995);
														v997 = any(&v996);
														if v997 {
															(((v161.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v614)[last(&v996)] as u32));
															(((v161.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v615)[last(&v996)] as i32));
															(((v161.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v616)[last(&v996)] as u32));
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
														(((v118 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v614))[last(&v1014)] as u32));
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

/// `ord_a1`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id7d911a710746459(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `po_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id7db9c088ecd55ef(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: i64;
	let mut v22: i64;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v16 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v22 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(a2, splat(64u32 as u32));
		v27 = and_r(v0, v26);
		v28 = bic_r(v0, v26);
		v29 = any(&v27);
		if v29 {
			v31 = v18.wrapping_add(1960u32);
			v32 = add_r(splat(v31 as u32), a2);
			v35 = ldg_u8_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v27, v32), 1);
			v36 = v35;
			v39 = v36;
			break 'b3;
		} else {
			v39 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v40 = bsl_r(v28, splat(255u32 as u32), v39);
		v42 = cne_r(v40, splat(255u32 as u32));
		v43 = and_r(v0, v42);
		v44 = bic_r(v0, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ic607d969f5d65876(cx, fp.wrapping_add(10240), v44, a0, a1, a2);
			v48 = i42e89271ff32c68a(cx, fp.wrapping_add(17920), v44, a0, v24, v47, 2u32);
			v49 = i42e89271ff32c68a(cx, fp.wrapping_add(17920), v44, a0, v24, v47, 3u32);
			v50 = ic88df87b49afeac9(cx, fp.wrapping_add(10240), v44, a0, v20, v22, v48, v49);
			v51 = bsl_r(v44, v50, v40);
			v54 = v51;
			break 'b6;
		} else {
			v54 = v40;
			break 'b6;
		}
	}
	return v54;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id808c249fe724e62(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i3d0fe73d67b81ed7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id85bd2b83bc8837d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = iaa91dd1641fdc468(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8638605772bc12b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i2e403043d0174257(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `merge_pscan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8772da31d43050a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	id5edeafcd1a6fe17(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `room_of_room_of_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8a5d4015a6ffde3(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i4cb49f8bc571d349(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `packed_perm`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8beeaa530abdc1f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v9, v13);
			'l3: loop {
				'b7: {
					v34 = v24.wrapping_add(((v29.wrapping_mul(200u32) as u64)));
					v36 = (((v34.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v36 == a1)) {
						v46 = orr_r(v30, v5);
						(v49, v50) = (v46, v34);
						break 'b7;
					} else {
						(v49, v50) = (v30, v31);
						break 'b7;
					}
				}
				v51 = bic_r(v5, v49);
				v52 = any(&v51);
				if v52 {
					v54 = v29.wrapping_add(1u32);
					if v52 {
						if ((v54 < v26)) {
							(v29, v30, v31) = (v54, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v9, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v5, v39);
	return (if any(&v41) { 0u64 } else { v40 });
}

/// `enc_raw`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8c84bf4b40c1e80(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v22 = lda_u32(a1, v0);
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u32(add64(a1, splat64(16u64 as u64)), v25);
			v30 = add_r(v29, a2);
			v32 = lda_u32(add64(a1, splat64(4u64 as u64)), v25);
			v33 = ibd5f0490148fcbfe(cx, fp.wrapping_add(13312), v25, a0, v30, v32);
			(v36, v37) = (v25, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u32(a1, v38);
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(a1, splat64(12u64 as u64));
					v51 = lda_u32(v50, v44);
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32_o(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 2]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words2(v67); let w1 = words2(v68); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = lda_u32(v50, v44);
					v73 = i4a784940ba2dc954(cx, fp.wrapping_add(13312), v44, v71, v72);
					v74 = ibd5f0490148fcbfe(cx, fp.wrapping_add(13312), v44, a0, v69, v73);
					v75 = bsl_w(v44, v74, v37);
					v76 = orr_r(v36, v44);
					(v79, v80) = (v76, v75);
					break 'b9;
				} else {
					(v79, v80) = (v36, v37);
					break 'b9;
				}
			}
			v81 = bic_r(v38, v79);
			v82 = any(&v81);
			if v82 {
				'b14: {
					v84 = lda_u32(a1, v81);
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = lda_u32(add64(a1, splat64(12u64 as u64)), v87);
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32_o(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 2]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words2(v108); let w1 = words2(v109); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v80);
						v113 = orr_r(v79, v87);
						(v116, v117) = (v113, v112);
						break 'b14;
					} else {
						(v116, v117) = (v79, v80);
						break 'b14;
					}
				}
				v118 = bic_r(v81, v116);
				v119 = any(&v118);
				if v119 {
					'b19: {
						v121 = lda_u32(a1, v118);
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = lda_u32(add64(a1, splat64(12u64 as u64)), v124);
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64_o(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 2]))), v124);
							v143 = bsl_w(v124, v142, v117);
							v144 = orr_r(v116, v124);
							(v147, v148) = (v144, v143);
							break 'b19;
						} else {
							(v147, v148) = (v116, v117);
							break 'b19;
						}
					}
					v149 = bic_r(v118, v147);
					v150 = any(&v149);
					if v150 {
						v153 = lda_u64(add64(a0, splat64(248u64 as u64)), v149);
						v155 = lda_u32(add64(a0, splat64(300u64 as u64)), v149);
						v157 = lda_u32(add64(a1, splat64(12u64 as u64)), v149);
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32_o(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
						v48 = v169;
						break 'b8;
					} else {
						v48 = v148;
						break 'b8;
					}
				} else {
					v48 = v117;
					break 'b8;
				}
			} else {
				v48 = v80;
				break 'b8;
			}
		} else {
			v48 = v37;
			break 'b8;
		}
	}
	return v48;
}

/// `phase_sketch`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8e3541ad6f1f47c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<2>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v162: u64;
	let mut v163: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v157: R<2>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v185: u32;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v194: i64;
	let mut v197: i32;
	let mut v201: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(208u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = i3156f28262064e8b(cx, fp.wrapping_add(19456), v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64_o(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<2, 4>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32_o(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 2]))), v36);
				v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32_o(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32_o(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v94 = lda_u32_o(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 2]))), v86);
				v99 = bsl_r(v86, (lo::<2, 4>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32_o(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 7] as u64);
			v109 = (words2(v67)[first(&v72) & 7] as u32);
			v110 = (words2(v69)[first(&v72) & 7] as u32);
			i0531ef2cfca8cb69(cx, fp.wrapping_add(19456), v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				ia044eaf466229b48(cx, fp.wrapping_add(19456), v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 7] as u64);
						v140 = (words2(v67)[first(&v127) & 7] as u32);
						v141 = (words2(v69)[first(&v127) & 7] as u32);
						v142 = i965783460106d071(cx, fp.wrapping_add(21504), v127, v31, v139, v140, v141, true);
						v143 = ceq_r(v142, R([vdupq_n_u32(0); 2]));
						v144 = v143;
						v145 = and_r(v127, v144);
						v146 = any(&v145);
						if v146 {
							ia044eaf466229b48(cx, fp.wrapping_add(21504), v145, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v157 = bsl_r(v127, v143, v70);
					v149 = v157;
					break 'b19;
				} else {
					v149 = v70;
					break 'b19;
				}
			}
			v150 = v149;
			v151 = and_r(v123, v150);
			v152 = any(&v151);
			if v152 {
				ia044eaf466229b48(cx, fp.wrapping_add(19456), v151, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((fp as u64).wrapping_add(10496), 248);
		v133 = (l64(a0)[first(&v6) & 7] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			v162 = (fp as u64).wrapping_add(10496);
			v163 = (fp as u64).wrapping_add(36864);
			i5db8fa699aa311f7(cx, fp.wrapping_add(19456), v6, a0, splat64(a1 as u64), v162.wrapping_sub(v163));
			break 'b25;
		} else {
			v167 = (fp as u64).wrapping_add(10496);
			v168 = (fp as u64).wrapping_add(36864);
			i8f26251ff5afb659(cx, fp.wrapping_add(19456), v6, v133, a1, v167.wrapping_sub(v168));
			break 'b25;
		}
	}
	'b28: {
		id6bf27fe01a1195b(cx, fp.wrapping_add(19456), v6, v31, v132, a3, a4, a5, a6);
		v173 = lda_u32(v32, v6);
		v174 = (words2(v173)[first(&v6) & 7] as u32);
		ia5021d2cc59cd600(cx, fp.wrapping_add(19456), v6, v31, a0, v174, a1, v120, a3, a4, a5, a6);
		v176 = i9a34a74751afeb50(cx, fp.wrapping_add(19456), v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v178 = a7.wrapping_add(0u64);
			v179 = idcd0d21278213a65(cx, fp.wrapping_add(19456), v123, a8, 1u32, v176, 8u32);
			(((v178 as u64)) as *mut u32).write_unaligned((words2(v179)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v185 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v185 == 4294967295u32)) {
		return ;
	} else {
		v189 = i9a34a74751afeb50(cx, fp.wrapping_add(19456), v6, v31, a1, v185, a4, a5, a6);
		if v124 {
			v191 = v117.wrapping_add(216u32);
			v194 = (((v191 & ((!0u32)))) as i64);
			v197 = (((a1.wrapping_add(((v191 as u64))) as u64)) as *const i32).read_unaligned();
			v201 = (v194.wrapping_add((((v197 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i755e00f258ba7ce4(cx, fp.wrapping_add(19456), v123, a1, v201.wrapping_add(8u32.wrapping_mul(a3)), splat(v185 as u32), v176, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id90055e26520bd70(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u64(a0, v3);
			v30 = add64(a0, splat64(8u64 as u64));
			v31 = lda_u32(v30, v3);
			v35 = lda_u32_o(add64(v29, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v36 = lda_u64(a0, v3);
			v37 = lda_u32(v30, v3);
			v41 = lda_u32_o(add64(v36, cat_w(add_r(v37, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v42 = add_r(v35, v41);
			v43 = lda_u64(a0, v3);
			v44 = lda_u32(v30, v3);
			v48 = lda_u32_o(add64(v43, cat_w(add_r(v44, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v49 = lda_u32(v30, v3);
			v50 = add_r(v49, splat(80u32 as u32));
			v53 = and_r(v50, splat(((!7u32)) as u32));
			v54 = lda_u64(a0, v3);
			v57 = lda_u32_o(add64(v54, cat_w(v50, R([vdupq_n_u32(0); 2]))), v3);
			v60 = add_r(v53, mul_r(v57, splat((8i64 as i32) as u32)));
			v62 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v64 = and_r((lo::<2, 4>(a2)), v48);
			(v70, v71, v72, v73) = (v3, v64, splat(v17 as u32), v7);
			'l3: loop {
				'b9: {
					v74 = lda_u64(a0, v70);
					v76 = add_r(v60, mul_r(splat(8u32 as u32), v71));
					v79 = lda_u32(add64(v74, cat_w(v76, R([vdupq_n_u32(0); 2]))), v70);
					v81 = ceq_r(v79, splat(0u32 as u32));
					v82 = and_r(v70, v81);
					v83 = bsl_r(v82, splat(4294967295u32 as u32), v72);
					v84 = orr_r(v73, v82);
					v85 = bic_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						'b10: {
							v88 = sub_r(v79, splat(1u32 as u32));
							v89 = lda_u64(a0, v85);
							v93 = lda_u32(add64(v89, cat_w(add_r(v76, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v85);
							v94 = ceq_r(v93, v62);
							v96 = and_r(v94, cge_r(v88, v35));
							v98 = and_r(v96, clt_r(v88, v42));
							v99 = v98;
							v100 = and_r(v85, v99);
							v101 = any(&v100);
							if v101 {
								v110 = ibd60956337d6ca95(cx, fp.wrapping_add(4096), v100, a0, sub_r(v88, v35), a1);
								v111 = bsl_r(v100, v110, v98);
								v114 = v111;
								break 'b10;
							} else {
								v114 = v98;
								break 'b10;
							}
						}
						v115 = v114;
						v116 = and_r(v85, v115);
						v117 = bsl_r(v116, v88, v83);
						v118 = orr_r(v84, v116);
						(v104, v105) = (v118, v117);
						break 'b9;
					} else {
						(v104, v105) = (v84, v83);
						break 'b9;
					}
				}
				v106 = bic_r(v70, v104);
				v107 = any(&v106);
				if v107 {
					v121 = and_r(add_r(v71, splat(1u32 as u32)), v48);
					if v107 {
						(v70, v71, v72, v73) = (v106, v121, v105, v104);
						continue 'l3;
					} else {
						v68 = v105;
						break 'b4;
					}
				} else {
					v68 = v105;
					break 'b4;
				}
			}
		} else {
			v66 = i790c138cdc9b0089(cx, fp.wrapping_add(0), v3, v18, v22, a2);
			v68 = v66;
			break 'b4;
		}
	}
	return v68;
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id9593beec4cf73cf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u64) {
	let mut v0: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v24 = fla((fp as u64).wrapping_add(9728), 280);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 280), l64(a0), &v0, 176);
	v26 = add64(v24, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), l64(a4), &v0, 56);
	v28 = fla((fp as u64).wrapping_add(18944), 280);
	v29 = add64(splat64(a11 as u64), v28);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 280), &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id97c77068fe33fd1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v33: R<4>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		stg_u64_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v22, 1, v0, a3);
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 2]))));
		stg_u32_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v29, 1, v0, (lo::<2, 4>(a3)));
		return ;
	}
}

/// `k0_index_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id9abca0a2f7fc2ca(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = ie7cc1f6abb289822(cx, fp.wrapping_add(2560), v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let mut b = bits(&v41); let mut o = [0; 8]; if b != 0 { let _ix = words2(v46); let _ab: u64 = 0u64.wrapping_add((v45 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `atom_is`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id9c5007c7d95fb54(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: i32;
	let mut v27: i32;
	let mut v29: i32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v53: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v82: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = false;
		v17 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v21 = v17.wrapping_add(88u32);
		v24 = (((v21 & ((!0u32)))) as i32);
		v27 = (((v18.wrapping_add(((v21 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = v24.wrapping_add(v27.wrapping_mul((1i64 as i32)));
		v30 = (v29 as u32);
		v32 = ceq_r(a1, splat(0u32 as u32));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = i0cf2ddb1bb2239bd(cx, fp.wrapping_add(4096), v33, a0, sub_r(a1, splat(1u32 as u32)));
			v38 = bsl_r(v33, v37, splat(0u32 as u32));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v42 = i0cf2ddb1bb2239bd(cx, fp.wrapping_add(4096), v2, a0, a1);
	v43 = fla((fp as u64).wrapping_add(2304), 4);
	{ let p = ((fp as u64).wrapping_add(2304)) as *mut u32; let v: R<2> = splat(v20 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v46, v47, v48, v49, v50) = (v2, splat(v11 as u32), v41, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla((fp as u64).wrapping_add(2560), 4);
				v61 = idd8532fac769043d(cx, fp.wrapping_add(4096), v46, splat64(a2 as u64), v43, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, 0u32, v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(splat(v74 as u32), v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v42);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = add_r(splat(v30 as u32), v75);
									v96 = ld_u8(base_on(&v92, 0u64.wrapping_add((v18 as u64))), ix_on(v92, v93), 1);
									v97 = v96;
									v98 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560)) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v99 = 8u32.wrapping_mul(v74);
									v104 = orr_r(v90, cne_r(v97, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v98.0[r], vdupq_n_s32(-(((v99 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32))));
									v105 = and_r(v86, v104);
									v106 = bsl_r(v105, splat(if false { u32::MAX } else { 0 }), v76);
									v107 = orr_r(v77, v105);
									v108 = bic_r(v86, v107);
									v109 = any(&v108);
									if v109 {
										v112 = v74.wrapping_add(1u32);
										v114 = bsl_r(v108, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v108, v112, v114, v106, v107);
										continue 'l10;
									} else {
										(v80, v81) = (v107, v106);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v42)), v49);
	}
}

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ida205f87425ddb9c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i1b0aca9a8d57514d(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i132158ab95b6793b(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	return v5.wrapping_add(v6);
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ida552083cfe787b5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v53: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		ic4b0088e2dc91b26(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i19f34fa7df511e7d(cx, fp.wrapping_add(32768), v2, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i7e06558401bb4de0(cx, fp.wrapping_add(32768), v2, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v51 = 2u32.wrapping_mul(v40).wrapping_mul(v42);
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `sk_rank_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ida555ce6dd11b3bd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v32: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: u32;
	let mut v47: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	'b4: {
		v6 = k;
		v17 = ic284b7d0f97dad70(cx, fp.wrapping_add(2560), v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (v17.wrapping_shr(56u64 as u32) as u32);
		v22 = (v17.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v22 & 9223372036854775808u64)) == 0u64)) {
			(v26, v27) = (v22, 0u32);
			'l3: loop {
				v28 = v26.wrapping_shl(1u64 as u32);
				v29 = v27.wrapping_add(1u32);
				v30 = any(&v6);
				if v30 {
					if ((((v28 & 9223372036854775808u64)) == 0u64)) {
						(v26, v27) = (v28, v29);
						continue 'l3;
					} else {
						v32 = v29;
						break 'b4;
					}
				} else {
					v32 = v29;
					break 'b4;
				}
			}
		} else {
			v32 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v33 = v32.wrapping_add(1u32);
		v34 = v20.wrapping_mul(32u32);
		if ((v33 < 32u32)) {
			v47 = v33;
			break 'b11;
		} else {
			v47 = 32u32;
			break 'b11;
		}
	}
	v52 = v18.wrapping_add((((v34.wrapping_add(v47).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v53 = (a2 as u32);
	v54 = (((v52 as u64)) as *const u32).read_unaligned();
	(((v52 as u64)) as *mut u32).write_unaligned(v54.wrapping_add(v53));
	return ;
}

/// `sk_vput`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idaca70592dabdca0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v13: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v36: R<4>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v10); stj_u8(v22, and_r(lo::<2, 4>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 2])));
		stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v13, 1, v2, and_r(lo::<2, 4>(v9), splat(0xff)));
		return v14;
	}
}

/// `wv_room_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idae23045843a1f61(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u64, a5: u64) -> bool {
	let mut v3: R<2>;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v50: bool;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	'b3: {
		v3 = k;
		v19 = a1.wrapping_add(324u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v27.wrapping_shr(28u32 as u32) != 9u32)) {
			v50 = false;
			break 'b3;
		} else {
			if ((((v27 & 268435455u32)) == 0u32)) {
				v50 = false;
				break 'b3;
			} else {
				v36 = (((v19 as u64)) as *const u32).read_unaligned();
				v43 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v44 = i9d6ae28b94ead122(cx, fp.wrapping_add(2560), v3, a0, v43, a3);
				v47 = (((a0.wrapping_add(((v44 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 != 9u32)) {
					v50 = false;
					break 'b3;
				} else {
					v55 = a0.wrapping_add(((v44.wrapping_add(24u32) as u64)));
					v56 = (((v55 as u64)) as *const u32).read_unaligned();
					if ((v56 == 4294967295u32)) {
						v50 = false;
						break 'b3;
					} else {
						v60 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v60);
						v62 = (((a4 as u64)) as *const u32).read_unaligned();
						v63 = 4u32.wrapping_add(v62);
						v64 = (((v19 as u64)) as *const u32).read_unaligned();
						v71 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v64.wrapping_mul(a2).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
						(((a5 as u64)) as *mut u32).write_unaligned(v71);
						v50 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v50;
}

