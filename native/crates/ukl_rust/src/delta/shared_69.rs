//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe extern "C" fn id7c94b0585d67a39(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v599: R<2>;
	let mut v602: R<2>;
	let mut v603: u32;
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
	let mut v462: bool;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v616: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v591: u32;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v475: u32;
	let mut v479: u32;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v633: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v644: u32;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v496: u32;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v652: R<2>;
	let mut v653: u32;
	let mut v654: i64;
	let mut v655: i32;
	let mut v656: i64;
	let mut v657: u32;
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
	let mut v1010: u64;
	let mut v1011: u32;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v681: bool;
	let mut v695: R<2>;
	let mut v696: u32;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v1052: u64;
	let mut v1053: u32;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v705: bool;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v1007: u32;
	let mut v549: u64;
	let mut v551: u32;
	let mut v552: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v561: u32;
	let mut v562: bool;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v568: R<2>;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v713: u32;
	let mut v718: u32;
	let mut v722: u32;
	let mut v723: u32;
	let mut v727: u32;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v574: u64;
	let mut v578: u32;
	let mut v581: bool;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v588: u32;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v744: u32;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v749: R<2>;
	let mut v752: R<2>;
	let mut v586: R<2>;
	let mut v755: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v766: u64;
	let mut v768: u32;
	let mut v782: R<2>;
	let mut v783: u32;
	let mut v784: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v785: bool;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v816: bool;
	let mut v787: R<2>;
	let mut v1004: u32;
	let mut v820: R<2>;
	let mut v823: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v798: R<2>;
	let mut v801: u64;
	let mut v802: u32;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: u32;
	let mut v807: R<2>;
	let mut v808: u32;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v860: R<2>;
	let mut v828: bool;
	let mut v861: bool;
	let mut v836: u32;
	let mut v838: R<2>;
	let mut v841: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: bool;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v876: R<2>;
	let mut v878: R<2>;
	let mut v884: R<2>;
	let mut v967: R<2>;
	let mut v968: u32;
	let mut v969: R<2>;
	let mut v848: u32;
	let mut v885: bool;
	let mut v970: bool;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v972: R<2>;
	let mut v893: u64;
	let mut v895: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v902: u32;
	let mut v903: bool;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: bool;
	let mut v909: R<2>;
	let mut v980: R<2>;
	let mut v983: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: bool;
	let mut v915: u64;
	let mut v919: u32;
	let mut v922: bool;
	let mut v923: R<2>;
	let mut v926: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v993: u32;
	let mut v996: R<2>;
	let mut v998: R<4>;
	let mut v999: R<2>;
	let mut v927: R<2>;
	let mut v930: R<2>;
	let mut v932: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: bool;
	let mut v947: R<2>;
	let mut v949: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v959: R<2>;
	let mut v961: R<2>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 2]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(62976);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(46080), v28[0], v28[1], v91.wrapping_sub(v92));
	v95 = fla((fp as u64).wrapping_add(7936), 176);
	v96 = (l64(v95)[first(&v28) & 7] as u64);
	core::ptr::copy((v96 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v98 = i21caf6f2fed31640(cx, fp.wrapping_add(46080), v28[0], v28[1], a27);
	if ((v98 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v102 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46080), v28[0], v28[1], v98);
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
					{ let c0: R<4> = splat64(v91 as u64); ieb2c265ed62fc45c(cx, fp.wrapping_add(46080), v148[0], v148[1], c0[0], c0[1], c0[2], c0[3], v109, v153.wrapping_sub(v154)) };
					v158 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(176u64)) as *const u8, iota(0), 216);
					v160 = (((v106.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v161 = ifb64803d849ff25c(cx, fp.wrapping_add(46080), v148[0], v148[1], v91, v160);
					v162 = i35af8be4738521ce(cx, fp.wrapping_add(46080), v148[0], v148[1], v91, v109);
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
													v243 = ie743a79a1ae80d14(cx, fp.wrapping_add(46080), v227[0], v227[1], v161, v220);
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
						ie3ee402d372d00e7(cx, fp.wrapping_add(46080), v148[0], v148[1], v161, v162, v164, v178, v179.wrapping_sub(v180));
						i96446e0bec891740(cx, fp.wrapping_add(46080), v148[0], v148[1], v179);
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
												v295 = i388d279e1a2b232b(cx, fp.wrapping_add(46080), v259[0], v259[1], v179, v284, v294, true);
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
													v342 = i315162c4a3a47ddb(cx, fp.wrapping_add(46080), v321[0], v321[1], v179, v316);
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
									i96446e0bec891740(cx, fp.wrapping_add(46080), v148[0], v148[1], v179);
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
															v444 = i3f501fa8bb6dd254(cx, fp.wrapping_add(46080), v440[0], v440[1], v179, v403);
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
																								v581 = i388d279e1a2b232b(cx, fp.wrapping_add(48640), v564[0], v564[1], v549, v556, v561, ((((v578 & 255u32)) == 255u32)));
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
																	v654 = i480533afc1ac7d1b(cx, fp.wrapping_add(46080), v647[0], v647[1], v91, v653, v603, 0u32);
																	v655 = (v654 as i32);
																	v656 = i480533afc1ac7d1b(cx, fp.wrapping_add(46080), v647[0], v647[1], v91, v653, v603, 1u32);
																	v657 = (v656 as u32);
																	v658 = ceq_r(v605, splat(0u32 as u32));
																	v660 = orr_r(v658, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(splat(v655 as u32).0[r]), vreinterpretq_s32_u32(v606.0[r])); r += 1; } R(_o) }));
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
																	v681 = i3f501fa8bb6dd254(cx, fp.wrapping_add(46080), v678[0], v678[1], v179, v603);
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
																								(((v161.wrapping_add(((v718.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v787)[last(&v762)] as u32));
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
																								v808 = i845122a0d6174191(cx, fp.wrapping_add(46080), v762[0], v762[1], v161, v718);
																								v810 = bsl_r(v762, add_r(v699, splat(v808 as u32)), v699);
																								v811 = v793;
																								v812 = and_r(v762, v811);
																								v813 = bic_r(v762, v811);
																								v814 = any(&v812);
																								if v814 {
																									v852 = bsl_r(v812, add_r(v700, splat(1u32 as u32)), v700);
																									v854 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v700));
																									{ let i = words2(v854); stj_u32(v812, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																											{ let i = words2(v878); stj_u32(v865, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																														v922 = i388d279e1a2b232b(cx, fp.wrapping_add(48640), v905[0], v905[1], v893, v899, v902, ((((v919 & 255u32)) == 255u32)));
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
																												{ let i = words2(v932); stj_u32(v911, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																													{ let i = words2(v949); stj_u32(v941, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												{ let i = words2(v961); stj_u32(v942, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									v998 = add64(splat64(v161 as u64), cat_w(v996, R([vdupq_n_u32(0); 2])));
																									v999 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v762, v996), 1);
																									{ let i = words2(v996); stj_u32(v762, orr_r(v999, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
														v1011 = i8051177e941b15c5(cx, fp.wrapping_add(46080), v148[0], v148[1], v161, v162);
														(((v1010 as u64)) as *mut u32).write_unaligned(v1011);
														(((v161.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v618)[last(&v148)] as u32));
														(((v161.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v619)[last(&v148)] as u32));
														(((v161.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v411)[last(&v148)] as u32));
														(((v165 as u64)) as *mut u32).write_unaligned(v166);
														(((v161.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v412)[last(&v148)] as u32));
														(((v161.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v595)[last(&v148)] as u32));
														(((v161.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v413)[last(&v148)] as u32));
														(((v161.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v597)[last(&v148)] as u32));
														(((v161.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v148)] as u32));
														(((v161.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v599)[last(&v148)] as u32));
														(((v161.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v620)[last(&v148)] as u32));
														(((v161.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v414)[last(&v148)] as u32));
														(((v161.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v621)[last(&v148)] as u32));
														v1039 = cne_r(v622, splat(0u32 as u32));
														v1040 = and_r(v148, v1039);
														v1041 = any(&v1040);
														if v1041 {
															(((v161.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v622)[last(&v1040)] as u32));
															(((v161.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v623)[last(&v1040)] as i32));
															(((v161.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v624)[last(&v1040)] as u32));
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
														(((v118 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v622))[last(&v1058)] as u32));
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

/// `cache_commit_commit_items`'s chunk of every lane.
pub(super) unsafe fn id7d3aa0be9a1fb3a(cx: Cx) {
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
	i76d5a8609f0e8f0e(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `delta_start`, called.
pub(super) unsafe extern "C" fn id7e3f3608323407a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = if29bf7ac1a461212(cx, fp.wrapping_add(7168), v28[0], v28[1], a0, v17[0], v17[1]);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i53756064951ef786(cx, fp.wrapping_add(7168), v38[0], v38[1], v32[0], v32[1], v32[2], v32[3]);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn id800ccd59a2b2174(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = id1a837e201567824(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

