//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if18c5b61aa32abab(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v602: R<1>;
	let mut v603: u32;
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
	let mut v462: bool;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v616: bool;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v591: u32;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v475: u32;
	let mut v479: u32;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v633: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v644: u32;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v496: u32;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v652: R<1>;
	let mut v653: u32;
	let mut v654: i64;
	let mut v655: i32;
	let mut v656: i64;
	let mut v657: u32;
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
	let mut v1010: u64;
	let mut v1011: u32;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v681: bool;
	let mut v695: R<1>;
	let mut v696: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v1052: u64;
	let mut v1053: u32;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v705: bool;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v1007: u32;
	let mut v549: u64;
	let mut v551: u32;
	let mut v552: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v561: u32;
	let mut v562: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v568: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v713: u32;
	let mut v718: u32;
	let mut v722: u32;
	let mut v723: u32;
	let mut v727: u32;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v574: u64;
	let mut v578: u32;
	let mut v581: bool;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v588: u32;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v744: u32;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v752: R<1>;
	let mut v586: R<1>;
	let mut v755: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v766: u64;
	let mut v768: u32;
	let mut v782: R<1>;
	let mut v783: u32;
	let mut v784: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v785: bool;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v816: bool;
	let mut v787: R<1>;
	let mut v1004: u32;
	let mut v820: R<1>;
	let mut v823: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v798: R<1>;
	let mut v801: u64;
	let mut v802: u32;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: u32;
	let mut v807: R<1>;
	let mut v808: u32;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v860: R<1>;
	let mut v828: bool;
	let mut v861: bool;
	let mut v836: u32;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v884: R<1>;
	let mut v967: R<1>;
	let mut v968: u32;
	let mut v969: R<1>;
	let mut v848: u32;
	let mut v885: bool;
	let mut v970: bool;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v972: R<1>;
	let mut v893: u64;
	let mut v895: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v902: u32;
	let mut v903: bool;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v909: R<1>;
	let mut v980: R<1>;
	let mut v983: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: bool;
	let mut v915: u64;
	let mut v919: u32;
	let mut v922: bool;
	let mut v923: R<1>;
	let mut v926: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v993: u32;
	let mut v996: R<1>;
	let mut v998: R<2>;
	let mut v999: R<1>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v947: R<1>;
	let mut v949: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v959: R<1>;
	let mut v961: R<1>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 1]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(62976);
	i9698089b3dd3cd53(cx, fp.wrapping_add(46080), v28, v91.wrapping_sub(v92));
	v95 = fla((fp as u64).wrapping_add(7936), 176);
	v96 = (l64(v95)[first(&v28) & 15] as u64);
	core::ptr::copy((v96 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v98 = iaa5f307f01ec3341(cx, fp.wrapping_add(46080), v28, a27);
	if ((v98 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v102 = id1ba8af78dbc54b1(cx, fp.wrapping_add(46080), v28, v98);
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
			v132 = add_r(splat(a27.wrapping_sub(v102).wrapping_mul(16u32) as u32), a28);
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
					ie1931bfcb663c16a(cx, fp.wrapping_add(46080), v148, splat64(v91 as u64), v109, v153.wrapping_sub(v154));
					v158 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(176u64)) as *const u8, iota(0), 216);
					v160 = (((v106.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v161 = i69bb0c54529c180e(cx, fp.wrapping_add(46080), v148, v91, v160);
					v162 = i94742f559b22bb17(cx, fp.wrapping_add(46080), v148, v91, v109);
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
													v243 = i3b442b49b50bbfdd(cx, fp.wrapping_add(46080), v227, v161, v220);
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
									v238 = (words1(bsl_r(v236, splat(0u32 as u32), splat(1u32 as u32)))[first(&v187) & 15] as u32);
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
						ie2c77d47fc316ca4(cx, fp.wrapping_add(46080), v148, v161, v162, v164, v178, v179.wrapping_sub(v180));
						i2b32f9f3c8a32fee(cx, fp.wrapping_add(46080), v148, v179);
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
												v295 = ibcc64b78523ac610(cx, fp.wrapping_add(46080), v259, v179, v284, v294, true);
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
													v342 = if1bb00911bc82125(cx, fp.wrapping_add(46080), v321, v179, v316);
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
									i2b32f9f3c8a32fee(cx, fp.wrapping_add(46080), v148, v179);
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
															v444 = i6f1b422eb35386f1(cx, fp.wrapping_add(46080), v440, v179, v403);
															(v455, v456, v457, v458, v459, v460, v461) = (v440, 0u32, v404, v405, v406, v407, v408);
															'l76: loop {
																v462 = any(&v455);
																if v462 {
																	v465 = splat(if ((v456 < v431)) { u32::MAX } else { 0 });
																	v466 = and_r(v455, v465);
																	v467 = any(&v466);
																	if v467 {
																		'b96: {
																			v475 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v427.wrapping_add(v456))) as u64))) as u64)) as *const u32).read_unaligned();
																			v479 = (((v161.wrapping_add(((v475.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v481 = splat(if ((v479 == 0u32)) { u32::MAX } else { 0 });
																			v482 = and_r(v466, v481);
																			v483 = bic_r(v466, v482);
																			v484 = any(&v483);
																			if v484 {
																				v488 = splat(if ((v479 == 2u32)) { u32::MAX } else { 0 });
																				v489 = and_r(v483, v488);
																				v490 = bsl_r(v489, splat(3u32 as u32), splat(0u32 as u32));
																				v491 = orr_r(v482, v489);
																				v492 = bic_r(v483, v491);
																				v496 = (((base_on(&v492, (v161.wrapping_add(((v475.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v498 = splat(if ((v496 == 4294967295u32)) { u32::MAX } else { 0 });
																				v499 = bic_r(v492, v498);
																				v501 = bsl_r(v492, bsl_r(v499, splat(2u32 as u32), splat(1u32 as u32)), v490);
																				v504 = v501;
																				break 'b96;
																			} else {
																				v504 = splat(0u32 as u32);
																				break 'b96;
																			}
																		}
																		'b105: {
																			if v444 {
																				v507 = bsl_r(v466, ceq_r(v504, splat(3u32 as u32)), splat(if v444 { u32::MAX } else { 0 }));
																				v510 = v507;
																				break 'b105;
																			} else {
																				v510 = splat(if v444 { u32::MAX } else { 0 });
																				break 'b105;
																			}
																		}
																		'b118: {
																			v511 = v510;
																			v512 = and_r(v466, v511);
																			v513 = bic_r(v466, v512);
																			v514 = bic_r(v513, v147);
																			v515 = any(&v514);
																			if v515 {
																				'b123: {
																					v518 = ceq_r(v504, splat(0u32 as u32));
																					v519 = and_r(v514, v518);
																					v520 = bic_r(v514, v518);
																					v522 = bsl_r(v519, add_r(v457, splat(1u32 as u32)), v457);
																					v524 = ceq_r(v504, splat(1u32 as u32));
																					v525 = and_r(v520, v524);
																					v526 = bic_r(v520, v524);
																					v528 = bsl_r(v525, add_r(v458, splat(1u32 as u32)), v458);
																					v529 = ceq_r(v504, splat(2u32 as u32));
																					v530 = v529;
																					v531 = and_r(v526, v530);
																					v532 = bic_r(v526, v530);
																					v534 = bsl_r(v531, add_r(v459, splat(1u32 as u32)), v459);
																					v536 = bsl_r(v532, add_r(v460, splat(1u32 as u32)), v460);
																					v537 = and_r(v514, v530);
																					v538 = any(&v537);
																					if v538 {
																						'b128: {
																							v549 = (fp as u64).wrapping_add(46080);
																							core::ptr::copy((v179 as u64) as *const u8, (v549 as u64) as *mut u8, 24);
																							v551 = v475.wrapping_add(48u32);
																							v552 = (((v549 as u64)) as *const u64).read_unaligned();
																							v556 = (((v552.wrapping_add(((v551.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v557 = (((v549 as u64)) as *const u64).read_unaligned();
																							v561 = (((v557.wrapping_add(((v475.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v562 = (v556 == v561);
																							v563 = splat(if v562 { u32::MAX } else { 0 });
																							v564 = bic_r(v537, v563);
																							v565 = any(&v564);
																							if v565 {
																								v574 = (((v549 as u64)) as *const u64).read_unaligned();
																								v578 = (((v574.wrapping_add(((v551.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																								v581 = ibcc64b78523ac610(cx, fp.wrapping_add(48640), v564, v549, v556, v561, ((((v578 & 255u32)) == 255u32)));
																								v582 = bsl_r(v564, splat(if v581 { u32::MAX } else { 0 }), splat(if v562 { u32::MAX } else { 0 }));
																								v585 = v582;
																								break 'b128;
																							} else {
																								v585 = splat(if v562 { u32::MAX } else { 0 });
																								break 'b128;
																							}
																						}
																						v586 = bsl_r(v537, v585, v529);
																						v568 = v586;
																						break 'b123;
																					} else {
																						v568 = v529;
																						break 'b123;
																					}
																				}
																				v569 = v568;
																				v570 = and_r(v514, v569);
																				v572 = bsl_r(v570, add_r(v461, splat(1u32 as u32)), v461);
																				(v541, v542, v543, v544, v545) = (v522, v528, v534, v536, v572);
																				break 'b118;
																			} else {
																				(v541, v542, v543, v544, v545) = (v457, v458, v459, v460, v461);
																				break 'b118;
																			}
																		}
																		v546 = bic_r(v466, v147);
																		v547 = any(&v546);
																		if v547 {
																			v588 = v456.wrapping_add(1u32);
																			(v455, v456, v457, v458, v459, v460, v461) = (v546, v588, v541, v542, v543, v544, v545);
																			continue 'l76;
																		} else {
																			(v447, v448, v449, v450, v451) = (v541, v542, v543, v544, v545);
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
														v591 = v403.wrapping_add(1u32);
														(v402, v403, v404, v405, v406, v407, v408) = (v452, v591, v447, v448, v449, v450, v451);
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
											v595 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v411));
											v597 = add_r(v595, mul_r(splat(4u32 as u32), v412));
											v599 = add_r(v597, mul_r(splat(4u32 as u32), v413));
											(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v414, splat(0u32 as u32));
											'l78: loop {
												'b89: {
													v616 = any(&v602);
													if v616 {
														v627 = splat(if ((v603 < v162)) { u32::MAX } else { 0 });
														v628 = and_r(v602, v627);
														v629 = any(&v628);
														if v629 {
															'b97: {
																v633 = 2784u32.wrapping_add(16u32.wrapping_mul(v603));
																v636 = (((v161.wrapping_add(((v633 as u64))) as u64)) as *const u32).read_unaligned();
																v640 = (((v161.wrapping_add(((v633.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v644 = (((v161.wrapping_add(((v633.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v646 = splat(if ((v644 != 0u32)) { u32::MAX } else { 0 });
																v647 = and_r(v628, v646);
																v648 = any(&v647);
																if v648 {
																	v652 = bsl_r(v647, add_r(v604, splat(1u32 as u32)), v604);
																	v653 = (((fp as u64).wrapping_add(26880).wrapping_add(176u64).wrapping_add(first(&v647) as u64 * 216)) as *const u32).read_unaligned();
																	v654 = id46c6e8018bebb2d(cx, fp.wrapping_add(46080), v647, v91, v653, v603, 0u32);
																	v655 = (v654 as i32);
																	v656 = id46c6e8018bebb2d(cx, fp.wrapping_add(46080), v647, v91, v653, v603, 1u32);
																	v657 = (v656 as u32);
																	v658 = ceq_r(v605, splat(0u32 as u32));
																	v660 = orr_r(v658, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(splat(v655 as u32).0[r]), vreinterpretq_s32_u32(v606.0[r])) }]));
																	v661 = ceq_r(splat(v655 as u32), v606);
																	v665 = orr_r(v660, and_r(v661, clt_r(splat(v657 as u32), v607)));
																	v666 = and_r(v647, v665);
																	v667 = bsl_r(v666, splat(v655 as u32), v606);
																	v668 = bsl_r(v666, splat(v657 as u32), v607);
																	v669 = bsl_r(v666, splat(v644 as u32), v605);
																	(v672, v673, v674, v675, v676) = (v647, v652, v669, v667, v668);
																	break 'b97;
																} else {
																	(v672, v673, v674, v675, v676) = (v59, v604, v605, v606, v607);
																	break 'b97;
																}
															}
															'b107: {
																v677 = bic_r(v628, v672);
																v678 = bic_r(v677, v147);
																v679 = any(&v678);
																if v679 {
																	v681 = i6f1b422eb35386f1(cx, fp.wrapping_add(46080), v678, v179, v603);
																	(v695, v696, v697, v698, v699, v700, v701, v702, v703, v704) = (v678, 0u32, v608, v609, v610, v611, v612, v613, v614, v615);
																	'l106: loop {
																		v705 = any(&v695);
																		if v705 {
																			v708 = splat(if ((v696 < v640)) { u32::MAX } else { 0 });
																			v709 = and_r(v695, v708);
																			v710 = any(&v709);
																			if v710 {
																				'b129: {
																					v713 = v636.wrapping_add(v696);
																					v718 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v713)) as u64))) as u64)) as *const u32).read_unaligned();
																					v722 = (((v161.wrapping_add(((v718.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v723 = v718.wrapping_add(48u32);
																					v727 = (((v161.wrapping_add(((v718.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v729 = splat(if ((v727 == 0u32)) { u32::MAX } else { 0 });
																					v730 = and_r(v709, v729);
																					v731 = bic_r(v709, v730);
																					v732 = any(&v731);
																					if v732 {
																						v736 = splat(if ((v727 == 2u32)) { u32::MAX } else { 0 });
																						v737 = and_r(v731, v736);
																						v738 = bsl_r(v737, splat(3u32 as u32), splat(0u32 as u32));
																						v739 = orr_r(v730, v737);
																						v740 = bic_r(v731, v739);
																						v744 = (((base_on(&v740, (v161.wrapping_add(((v718.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v746 = splat(if ((v744 == 4294967295u32)) { u32::MAX } else { 0 });
																						v747 = bic_r(v740, v746);
																						v749 = bsl_r(v740, bsl_r(v747, splat(2u32 as u32), splat(1u32 as u32)), v738);
																						v752 = v749;
																						break 'b129;
																					} else {
																						v752 = splat(0u32 as u32);
																						break 'b129;
																					}
																				}
																				'b132: {
																					if v681 {
																						v755 = bsl_r(v709, ceq_r(v752, splat(3u32 as u32)), splat(if v681 { u32::MAX } else { 0 }));
																						v758 = v755;
																						break 'b132;
																					} else {
																						v758 = splat(if v681 { u32::MAX } else { 0 });
																						break 'b132;
																					}
																				}
																				'b136: {
																					v759 = v758;
																					v760 = and_r(v709, v759);
																					v761 = bic_r(v709, v760);
																					v762 = bic_r(v761, v147);
																					v763 = any(&v762);
																					if v763 {
																						v766 = (v718.wrapping_add(8u32) as u64);
																						v768 = (((v161.wrapping_add(v766) as u64)) as *const u32).read_unaligned();
																						(v782, v783, v784) = (v762, 0u32, splat(4294967295u32 as u32));
																						'l135: loop {
																							'b143: {
																								v785 = any(&v782);
																								if v785 {
																									'b144: {
																										v816 = (v783 < 8u32);
																										if v816 {
																											v820 = bsl_r(v782, ceq_r(v784, splat(4294967295u32 as u32)), splat(if v816 { u32::MAX } else { 0 }));
																											v823 = v820;
																											break 'b144;
																										} else {
																											v823 = splat(if v816 { u32::MAX } else { 0 });
																											break 'b144;
																										}
																									}
																									v824 = v823;
																									v825 = and_r(v782, v824);
																									v826 = any(&v825);
																									if v826 {
																										'b154: {
																											v828 = (v768 != 0u32);
																											if v828 {
																												v836 = (((v161.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v783))) as u64))) as u64)) as *const u32).read_unaligned();
																												v838 = bsl_r(v825, splat(if ((v836 == v768)) { u32::MAX } else { 0 }), splat(if v828 { u32::MAX } else { 0 }));
																												v841 = v838;
																												break 'b154;
																											} else {
																												v841 = splat(if v828 { u32::MAX } else { 0 });
																												break 'b154;
																											}
																										}
																										v842 = v841;
																										v843 = and_r(v825, v842);
																										v844 = bsl_r(v843, splat(v783 as u32), v784);
																										v845 = bic_r(v825, v147);
																										v846 = any(&v845);
																										if v846 {
																											v848 = v783.wrapping_add(1u32);
																											(v782, v783, v784) = (v845, v848, v844);
																											continue 'l135;
																										} else {
																											v787 = v844;
																											break 'b143;
																										}
																									} else {
																										v787 = v784;
																										break 'b143;
																									}
																								} else {
																									v787 = v784;
																									break 'b143;
																								}
																							}
																							'b149: {
																								(((v161.wrapping_add(((v718.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v787)[last(&v762)] as u32));
																								v792 = ceq_r(v787, splat(4294967295u32 as u32));
																								v793 = ceq_r(v752, splat(0u32 as u32));
																								v795 = and_r(v792, v793);
																								v796 = and_r(v762, v795);
																								v798 = bsl_r(v796, add_r(v697, splat(1u32 as u32)), v697);
																								v801 = v161.wrapping_add(((v718.wrapping_add(28u32) as u64)));
																								v802 = (((v801 as u64)) as *const u32).read_unaligned();
																								v804 = cgt_r(splat(v802 as u32), v698);
																								v805 = and_r(v762, v804);
																								v806 = (((base_on(&v805, (v801 as u64)) as u64)) as *const u32).read_unaligned();
																								v807 = bsl_r(v805, splat(v806 as u32), v698);
																								v808 = i4d3ada8e43571ba4(cx, fp.wrapping_add(46080), v762, v161, v718);
																								v810 = bsl_r(v762, add_r(v699, splat(v808 as u32)), v699);
																								v811 = v793;
																								v812 = and_r(v762, v811);
																								v813 = bic_r(v762, v811);
																								v814 = any(&v812);
																								if v814 {
																									v852 = bsl_r(v812, add_r(v700, splat(1u32 as u32)), v700);
																									v854 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v700));
																									{ let i = words1(v854); stj_u32(v812, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v860 = v852;
																									break 'b149;
																								} else {
																									v860 = v700;
																									break 'b149;
																								}
																							}
																							'b157: {
																								v861 = any(&v813);
																								if v861 {
																									'b160: {
																										v864 = ceq_r(v752, splat(1u32 as u32));
																										v865 = and_r(v813, v864);
																										v866 = bic_r(v813, v864);
																										v867 = any(&v865);
																										if v867 {
																											v876 = bsl_r(v865, add_r(v701, splat(1u32 as u32)), v701);
																											v878 = add_r(v595, mul_r(splat(4u32 as u32), v701));
																											{ let i = words1(v878); stj_u32(v865, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v884 = v876;
																											break 'b160;
																										} else {
																											v884 = v701;
																											break 'b160;
																										}
																									}
																									v885 = any(&v866);
																									if v885 {
																										'b173: {
																											v887 = ceq_r(v752, splat(2u32 as u32));
																											v888 = v887;
																											v889 = and_r(v866, v888);
																											v890 = any(&v889);
																											if v890 {
																												'b178: {
																													v893 = (fp as u64).wrapping_add(46080);
																													core::ptr::copy((v179 as u64) as *const u8, (v893 as u64) as *mut u8, 24);
																													v895 = (((v893 as u64)) as *const u64).read_unaligned();
																													v899 = (((v895.wrapping_add(((v723.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																													v900 = (((v893 as u64)) as *const u64).read_unaligned();
																													v902 = (((v900.wrapping_add(v766) as u64)) as *const u32).read_unaligned();
																													v903 = (v899 == v902);
																													v904 = splat(if v903 { u32::MAX } else { 0 });
																													v905 = bic_r(v889, v904);
																													v906 = any(&v905);
																													if v906 {
																														v915 = (((v893 as u64)) as *const u64).read_unaligned();
																														v919 = (((v915.wrapping_add(((v723.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																														v922 = ibcc64b78523ac610(cx, fp.wrapping_add(48640), v905, v893, v899, v902, ((((v919 & 255u32)) == 255u32)));
																														v923 = bsl_r(v905, splat(if v922 { u32::MAX } else { 0 }), splat(if v903 { u32::MAX } else { 0 }));
																														v926 = v923;
																														break 'b178;
																													} else {
																														v926 = splat(if v903 { u32::MAX } else { 0 });
																														break 'b178;
																													}
																												}
																												v927 = bsl_r(v889, v926, v887);
																												v909 = v927;
																												break 'b173;
																											} else {
																												v909 = v887;
																												break 'b173;
																											}
																										}
																										'b181: {
																											v910 = v909;
																											v911 = and_r(v866, v910);
																											v912 = bic_r(v866, v910);
																											v913 = any(&v911);
																											if v913 {
																												v930 = bsl_r(v911, add_r(v702, splat(1u32 as u32)), v702);
																												v932 = add_r(v597, mul_r(splat(4u32 as u32), v702));
																												{ let i = words1(v932); stj_u32(v911, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v938 = v930;
																												break 'b181;
																											} else {
																												v938 = v702;
																												break 'b181;
																											}
																										}
																										v939 = any(&v912);
																										if v939 {
																											'b186: {
																												v941 = and_r(v912, v888);
																												v942 = bic_r(v912, v888);
																												v943 = any(&v941);
																												if v943 {
																													v947 = bsl_r(v941, add_r(v703, splat(1u32 as u32)), v703);
																													v949 = add_r(v597, mul_r(splat(4u32 as u32), v703));
																													{ let i = words1(v949); stj_u32(v941, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																													v955 = v947;
																													break 'b186;
																												} else {
																													v955 = v703;
																													break 'b186;
																												}
																											}
																											v956 = any(&v942);
																											if v956 {
																												v959 = bsl_r(v942, add_r(v704, splat(1u32 as u32)), v704);
																												v961 = add_r(v599, mul_r(splat(4u32 as u32), v704));
																												{ let i = words1(v961); stj_u32(v942, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v870, v871, v872, v873) = (v884, v938, v955, v959);
																												break 'b157;
																											} else {
																												(v870, v871, v872, v873) = (v884, v938, v955, v704);
																												break 'b157;
																											}
																										} else {
																											(v870, v871, v872, v873) = (v884, v938, v703, v704);
																											break 'b157;
																										}
																									} else {
																										(v870, v871, v872, v873) = (v884, v702, v703, v704);
																										break 'b157;
																									}
																								} else {
																									(v870, v871, v872, v873) = (v701, v702, v703, v704);
																									break 'b157;
																								}
																							}
																							(v967, v968, v969) = (v762, 0u32, splat(v723 as u32));
																							'l161: loop {
																								'b170: {
																									v970 = any(&v967);
																									if v970 {
																										v975 = splat(if ((v968 < v722)) { u32::MAX } else { 0 });
																										v976 = and_r(v967, v975);
																										v977 = any(&v976);
																										if v977 {
																											v980 = add_r(v969, splat(8u32 as u32));
																											v983 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v976, v980), 1);
																											v988 = bsl_r(v976, add_r(v969, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v983)))), v969);
																											v989 = bic_r(v976, v147);
																											v990 = any(&v989);
																											if v990 {
																												v993 = v968.wrapping_add(1u32);
																												(v967, v968, v969) = (v989, v993, v988);
																												continue 'l161;
																											} else {
																												v972 = v988;
																												break 'b170;
																											}
																										} else {
																											v972 = v969;
																											break 'b170;
																										}
																									} else {
																										v972 = v969;
																										break 'b170;
																									}
																								}
																								if v681 {
																									v996 = add_r(v972, splat(12u32 as u32));
																									v998 = add64(splat64(v161 as u64), cat_w(v996, R([vdupq_n_u32(0); 1])));
																									v999 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v762, v996), 1);
																									{ let i = words1(v996); stj_u32(v762, orr_r(v999, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v771, v772, v773, v774, v775, v776, v777, v778) = (v798, v807, v810, v860, v870, v871, v872, v873);
																									break 'b136;
																								} else {
																									(v771, v772, v773, v774, v775, v776, v777, v778) = (v798, v807, v810, v860, v870, v871, v872, v873);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v771, v772, v773, v774, v775, v776, v777, v778) = (v697, v698, v699, v700, v701, v702, v703, v704);
																						break 'b136;
																					}
																				}
																				v779 = bic_r(v709, v147);
																				v780 = any(&v779);
																				if v780 {
																					v1004 = v696.wrapping_add(1u32);
																					(v695, v696, v697, v698, v699, v700, v701, v702, v703, v704) = (v779, v1004, v771, v772, v773, v774, v775, v776, v777, v778);
																					continue 'l106;
																				} else {
																					(v684, v685, v686, v687, v688, v689, v690, v691) = (v771, v772, v773, v774, v775, v776, v777, v778);
																					break 'b107;
																				}
																			} else {
																				(v684, v685, v686, v687, v688, v689, v690, v691) = (v697, v698, v699, v700, v701, v702, v703, v704);
																				break 'b107;
																			}
																		} else {
																			(v684, v685, v686, v687, v688, v689, v690, v691) = (v697, v698, v699, v700, v701, v702, v703, v704);
																			break 'b107;
																		}
																	}
																} else {
																	(v684, v685, v686, v687, v688, v689, v690, v691) = (v608, v609, v610, v611, v612, v613, v614, v615);
																	break 'b107;
																}
															}
															v692 = bic_r(v628, v147);
															v693 = any(&v692);
															if v693 {
																v1007 = v603.wrapping_add(1u32);
																(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615) = (v692, v1007, v673, v674, v675, v676, v684, v685, v686, v687, v688, v689, v690, v691);
																continue 'l78;
															} else {
																(v618, v619, v620, v621, v622, v623, v624) = (v673, v685, v684, v686, v674, v675, v676);
																break 'b89;
															}
														} else {
															(v618, v619, v620, v621, v622, v623, v624) = (v604, v609, v608, v610, v605, v606, v607);
															break 'b89;
														}
													} else {
														(v618, v619, v620, v621, v622, v623, v624) = (v604, v609, v608, v610, v605, v606, v607);
														break 'b89;
													}
												}
												if v149 {
													'b104: {
														v1010 = v161.wrapping_add(476u64);
														v1011 = i2caa4d0c5fd4cf2d(cx, fp.wrapping_add(46080), v148, v161, v162);
														(((v1010 as u64)) as *mut u32).write_unaligned(v1011);
														(((v161.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v618)[last(&v148)] as u32));
														(((v161.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v619)[last(&v148)] as u32));
														(((v161.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v411)[last(&v148)] as u32));
														(((v165 as u64)) as *mut u32).write_unaligned(v166);
														(((v161.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v412)[last(&v148)] as u32));
														(((v161.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v148)] as u32));
														(((v161.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v413)[last(&v148)] as u32));
														(((v161.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v597)[last(&v148)] as u32));
														(((v161.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v148)] as u32));
														(((v161.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v599)[last(&v148)] as u32));
														(((v161.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v620)[last(&v148)] as u32));
														(((v161.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v414)[last(&v148)] as u32));
														(((v161.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v621)[last(&v148)] as u32));
														v1039 = cne_r(v622, splat(0u32 as u32));
														v1040 = and_r(v148, v1039);
														v1041 = any(&v1040);
														if v1041 {
															(((v161.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v622)[last(&v1040)] as u32));
															(((v161.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v623)[last(&v1040)] as i32));
															(((v161.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v624)[last(&v1040)] as u32));
															break 'b104;
														} else {
															break 'b104;
														}
													}
													v1052 = v117.wrapping_add(412u64);
													v1053 = (((v173 as u64)) as *const u32).read_unaligned();
													(((v1052 as u64)) as *mut u32).write_unaligned(v1053.wrapping_sub(320u32));
													v1057 = cne_r(v618, splat(0u32 as u32));
													v1058 = and_r(v148, v1057);
													v1059 = any(&v1058);
													if v1059 {
														(((v118 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v622))[last(&v1058)] as u32));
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

/// `ch_negates_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1bb00911bc82125(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: bool;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: u32;
	let mut v59: u32;
	let mut v66: R<1>;
	let mut v88: u32;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: u32;
	let mut v96: bool;
	let mut v81: bool;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v71: R<1>;
	let mut v100: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v24 = v18.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a1)) as u64)));
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v30 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((v18.wrapping_add(((v30.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((v24 as u64)) as *const u32).read_unaligned();
		v40 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v35)) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = v40.wrapping_add(48u32);
		v45 = (((v18.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v45)) {
			(v48, v49, v50, v51) = (v41, v7, 0u32, v17);
			'l3: loop {
				'b12: {
					'b9: {
						v55 = (((v18.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v59 = (((v18.wrapping_add(((v48.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v59.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v59 & 255u32)) == 255u32)) {
								'b13: {
									if ((v55 == v34)) {
										break 'b13;
									} else {
										v81 = ibcc64b78523ac610(cx, fp.wrapping_add(3584), v3, a0, v55, v34, true);
										if v81 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v71 = orr_r(v49, v3);
								(v94, v95, v96) = (v71, v48, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v88 = (((v18.wrapping_add(((v48.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = v48.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v88))));
					(v94, v95, v96) = (v49, v92, v51);
					break 'b12;
				}
				v97 = bic_r(v3, v94);
				v98 = any(&v97);
				if v98 {
					v100 = v50.wrapping_add(1u32);
					if v98 {
						if ((v100 < v45)) {
							(v48, v49, v50, v51) = (v95, v94, v100, v96);
							continue 'l3;
						} else {
							(v64, v65) = (v94, v96);
							break 'b4;
						}
					} else {
						(v64, v65) = (v94, v96);
						break 'b4;
					}
				} else {
					(v64, v65) = (v94, v96);
					break 'b4;
				}
			}
		} else {
			(v64, v65) = (v7, v17);
			break 'b4;
		}
	}
	v66 = bic_r(v3, v64);
	return (if any(&v66) { false } else { v65 });
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1e27bb20ac56f52(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v49 = any(&v48);
					if v49 {
						v53 = ceq_r(a0, splat(4u32 as u32));
						v54 = and_r(v48, v53);
						v55 = v20;
						v60 = bsl_w(v54, sub64(v55, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
						v61 = orr_r(v47, v54);
						v62 = bic_r(v48, v61);
						v65 = bsl_w(v62, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v60);
						v27 = v65;
						break 'b5;
					} else {
						v27 = v46;
						break 'b5;
					}
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `k0_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1fdf3d2c52f50ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) {
	let mut v6: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v56: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v95: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v118: u32;
	let mut v128: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words1(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v52 = add_r(v29, splat(a3 as u32));
						(v28, v29) = (v40, v52);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v56 = a0.wrapping_add(((v26 as u64)));
					(((v56 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v66 = 0u32;
						'l14: loop {
							v67 = v56.wrapping_add(8u64);
							(((v67.wrapping_add(((2u32.wrapping_mul(v66) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v95 = v66.wrapping_add(1u32);
								if v36 {
									if ((v95 < 4u32)) {
										v66 = v95;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v81 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v81.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v87 = a0.wrapping_add(360u64);
				(((v87 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v103 = 384u32;
						'l26: loop {
							'b31: {
								v107 = (((a0.wrapping_add(((v103.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v107 <= 4u32)) {
									v118 = (((a0.wrapping_add(((v103 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v118 != 4294967295u32)) {
										ied8e7f8b0b7589cf(cx, fp.wrapping_add(2048), v35, a0, v103);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v128 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v132 = (((a0.wrapping_add(((v103.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = v103.wrapping_add(32u32);
								v135 = 4u32.wrapping_mul(v128).wrapping_add(7u32);
								v138 = v133.wrapping_add(((v135 & ((!7u32)))));
								v140 = v138.wrapping_add(8u32.wrapping_mul(v132));
								if v36 {
									if ((v140 < v26)) {
										v103 = v140;
										continue 'l26;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if215c7e4912f6f13(cx: Cx) {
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
	ic68ad0c950383813(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2270bb2e6bd3a50(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2374874c24be4e3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	let mut v17: u32;
	'b3: {
		v1 = k;
		v8 = iab6a4a441abbd52e(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
		v10 = (v8.wrapping_shr(32u64 as u32) as u32);
		v12 = ibe68cd73f23d0125(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
		if ((v12 < 1u32)) {
			v17 = 1u32;
			break 'b3;
		} else {
			v17 = v12;
			break 'b3;
		}
	}
	return v17;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2ad5947ac2cd3cc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((fp as u64).wrapping_add(8192), 368);
					v34 = lda_u32(v21, v26);
					v35 = fla((fp as u64).wrapping_add(19968), 368);
					v36 = (l64(a0)[first(&v26) & 15] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words1(v34)[first(&v26) & 15] as u32);
						v44 = (fp as u64).wrapping_add(19968);
						v45 = (fp as u64).wrapping_add(63488);
						iec84beb711f7d96c(cx, fp.wrapping_add(32768), v26, a0, v43, 0u32, a1, 1u32, a2, v44.wrapping_sub(v45));
						break 'b8;
					} else {
						v49 = (words1(v34)[first(&v26) & 15] as u32);
						v50 = (fp as u64).wrapping_add(19968);
						v51 = (fp as u64).wrapping_add(63488);
						ie26031a9437c3a48(cx, fp.wrapping_add(32768), v26, v36, v49, 0u32, a1, 1u32, a2, v50.wrapping_sub(v51));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v26, 368);
				v56 = ibb35b829372768e5(cx, fp.wrapping_add(32768), v26, v33);
				(v58, v59, v60, v61) = (v26, v56, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v62 = any(&v58);
						if v62 {
							v70 = cne_r(v59, splat(4294967295u32 as u32));
							v71 = and_r(v58, v70);
							v72 = any(&v71);
							if v72 {
								'b17: {
									v75 = lda_u32(v21, v71);
									v76 = id9ebca369a132131(cx, fp.wrapping_add(32768), v71, a0, v75, v59, splat(2u32 as u32));
									v77 = eq64(v76, a3);
									v78 = v77;
									v79 = and_r(v71, v78);
									v80 = any(&v79);
									if v80 {
										v83 = lda_u32(v21, v79);
										v84 = id9ebca369a132131(cx, fp.wrapping_add(32768), v79, a0, v83, v59, splat(3u32 as u32));
										v86 = bsl_r(v79, eq64(v84, a4), v77);
										v89 = v86;
										break 'b17;
									} else {
										v89 = v77;
										break 'b17;
									}
								}
								'b20: {
									v90 = v89;
									v91 = and_r(v71, v90);
									v92 = any(&v91);
									if v92 {
										v94 = lda_u32(v21, v91);
										v95 = id9ebca369a132131(cx, fp.wrapping_add(32768), v91, a0, v94, v59, splat(4u32 as u32));
										v97 = bsl_r(v91, eq64(v95, a5), v89);
										v100 = v97;
										break 'b20;
									} else {
										v100 = v89;
										break 'b20;
									}
								}
								'b23: {
									v101 = v100;
									v102 = and_r(v71, v101);
									v103 = any(&v102);
									if v103 {
										v105 = lda_u32(v21, v102);
										v106 = id9ebca369a132131(cx, fp.wrapping_add(32768), v102, a0, v105, v59, splat(5u32 as u32));
										v108 = bsl_r(v102, (lo::<1, 2>(v106)), v60);
										v109 = orr_r(v61, v102);
										(v112, v113) = (v109, v108);
										break 'b23;
									} else {
										(v112, v113) = (v61, v60);
										break 'b23;
									}
								}
								v114 = bic_r(v71, v112);
								v115 = any(&v114);
								if v115 {
									v117 = ibb35b829372768e5(cx, fp.wrapping_add(32768), v114, v33);
									(v58, v59, v60, v61) = (v114, v117, v113, v112);
									continue 'l9;
								} else {
									(v64, v65) = (v112, v113);
									break 'b14;
								}
							} else {
								(v64, v65) = (v61, v60);
								break 'b14;
							}
						} else {
							(v64, v65) = (v61, v60);
							break 'b14;
						}
					}
					v66 = bic_r(v26, v64);
					v67 = bsl_r(v66, splat(4294967295u32 as u32), v65);
					v31 = v67;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i40e9c99405faa334(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2b98c307ce79191(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2d83acb3227f129(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v186: R<1>;
	let mut v193: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v195: R<1>;
	let mut v289: R<1>;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i8f83d4e606c4f511(cx, fp.wrapping_add(37376), v62, v28, a3, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i54be84cb35f42a82(cx, fp.wrapping_add(37376), v90, a0, v28, a3, a4, a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 1]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(11776), 368);
					v141 = fla((fp as u64).wrapping_add(23552), 368);
					v142 = (fp as u64).wrapping_add(23552);
					v143 = (fp as u64).wrapping_add(55296);
					i7faec7db9b615954(cx, fp.wrapping_add(37376), v32, a0, a6, v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v32, 368);
					v147 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12056), 368);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 1]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v159 = ibb35b829372768e5(cx, fp.wrapping_add(37376), v32, v140);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i2a01775d7c16df3c(cx, fp.wrapping_add(37376), v220, a0, v28, a3, a6, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i74db6cd26e93dfc0(cx, fp.wrapping_add(37376), v220, a0, v28, a3, a6, v163, and_r(R([{ let r = 0usize; vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i2a01775d7c16df3c(cx, fp.wrapping_add(37376), v244, a0, v28, a3, a6, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 1]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i2a01775d7c16df3c(cx, fp.wrapping_add(37376), v276, a0, v28, a3, a6, v163, v191);
																			v281 = i54be84cb35f42a82(cx, fp.wrapping_add(37376), v276, a0, v28, a3, a4, a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = ibb35b829372768e5(cx, fp.wrapping_add(37376), v187, v140);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `intern_made_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if34ab309eb67f873(cx: Cx) {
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
	i87c4ab23ad6d0969(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if34b2cbe02c8d5c7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if37a809a14f19673(cx: Cx) {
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
	i2540b32594061c9e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3ba7c6434e34896(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(40u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = i40c50ecf4b6b1230(cx, fp.wrapping_add(1536), v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = i40c50ecf4b6b1230(cx, fp.wrapping_add(1536), v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i9b4b3f9e34d9e902(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3c3c963410d6e3f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i813ac22a88cb1bcb(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i75facd77699aae80(cx, fp.wrapping_add(4608), v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i9e84d3184e9083d8(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if40747fb98c4123d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	'b3: {
		v2 = k;
		v11 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32_o(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v16);
			v27 = i955d823a0c6dc6ee(cx, fp.wrapping_add(10240), v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if40f7c1d940643f6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4747390ca7ab635(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i8206c2cb42be1555(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = if7ec550a0579596f(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

