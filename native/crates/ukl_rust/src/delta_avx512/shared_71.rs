//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie65b0ff2524311ca(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v25: R<1>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v92: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v191: R<1>;
	let mut v207: u32;
	let mut v208: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v211: bool;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v223: u32;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: bool;
	let mut v251: u32;
	let mut v252: bool;
	let mut v255: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v271: u32;
	let mut v273: u32;
	let mut v279: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v295: R<1>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v303: u32;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v330: R<1>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v780: R<2>;
	let mut v313: u32;
	let mut v315: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v331: bool;
	let mut v784: R<1>;
	let mut v785: u32;
	let mut v786: R<1>;
	let mut v318: u32;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v333: R<1>;
	let mut v787: bool;
	let mut v938: R<1>;
	let mut v939: u32;
	let mut v940: R<1>;
	let mut v346: u32;
	let mut v352: u32;
	let mut v353: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v789: R<1>;
	let mut v941: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v803: u32;
	let mut v804: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: bool;
	let mut v943: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v421: bool;
	let mut v807: u32;
	let mut v814: u32;
	let mut v817: R<1>;
	let mut v820: R<1>;
	let mut v841: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v844: u32;
	let mut v848: R<2>;
	let mut v951: u32;
	let mut v952: bool;
	let mut v367: u32;
	let mut v373: u32;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v852: R<1>;
	let mut v853: u32;
	let mut v854: R<1>;
	let mut v855: R<2>;
	let mut v960: R<1>;
	let mut v956: bool;
	let mut v958: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: u32;
	let mut v431: u32;
	let mut v432: u32;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v825: u32;
	let mut v827: R<1>;
	let mut v830: R<1>;
	let mut v856: bool;
	let mut v928: u32;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v992: u32;
	let mut v993: R<2>;
	let mut v995: R<2>;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v397: R<1>;
	let mut v450: bool;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v968: u32;
	let mut v974: u64;
	let mut v978: R<1>;
	let mut v981: R<1>;
	let mut v999: R<1>;
	let mut v1000: u32;
	let mut v1001: R<1>;
	let mut v401: u64;
	let mut v402: u64;
	let mut v406: u32;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v834: u32;
	let mut v864: u32;
	let mut v865: bool;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v1002: bool;
	let mut v1115: u64;
	let mut v1116: u64;
	let mut v412: R<1>;
	let mut v414: u32;
	let mut v462: u32;
	let mut v464: u32;
	let mut v469: u32;
	let mut v473: u32;
	let mut v476: R<1>;
	let mut v477: u32;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v454: bool;
	let mut v881: R<1>;
	let mut v869: u32;
	let mut v876: u32;
	let mut v879: R<1>;
	let mut v985: u32;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1004: R<1>;
	let mut v480: bool;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v1018: u32;
	let mut v1019: bool;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v564: R<1>;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v886: u32;
	let mut v888: R<1>;
	let mut v891: R<1>;
	let mut v1022: bool;
	let mut v1024: R<1>;
	let mut v1027: R<1>;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1044: u32;
	let mut v1045: u32;
	let mut v1049: R<2>;
	let mut v493: u32;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1053: R<1>;
	let mut v1054: u32;
	let mut v1055: R<1>;
	let mut v1056: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v498: bool;
	let mut v554: u32;
	let mut v575: u64;
	let mut v576: bool;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v911: R<1>;
	let mut v912: R<2>;
	let mut v1035: u32;
	let mut v1057: bool;
	let mut v1107: u32;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v580: R<1>;
	let mut v916: u32;
	let mut v918: R<1>;
	let mut v919: u32;
	let mut v922: R<2>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: bool;
	let mut v551: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v517: u32;
	let mut v583: u32;
	let mut v584: u64;
	let mut v587: R<1>;
	let mut v588: u32;
	let mut v925: u32;
	let mut v1065: u32;
	let mut v1066: bool;
	let mut v522: u32;
	let mut v525: u32;
	let mut v589: bool;
	let mut v1073: R<1>;
	let mut v1070: bool;
	let mut v1071: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v529: bool;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v615: R<1>;
	let mut v616: u32;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v1081: u32;
	let mut v1087: u64;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1094: R<1>;
	let mut v1096: R<2>;
	let mut v1099: R<1>;
	let mut v1100: R<2>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v612: u32;
	let mut v619: bool;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v537: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v1104: u32;
	let mut v628: u32;
	let mut v630: u32;
	let mut v635: u32;
	let mut v639: u32;
	let mut v642: R<1>;
	let mut v643: u32;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v659: u32;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v664: bool;
	let mut v768: u32;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v765: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v677: R<1>;
	let mut v682: u32;
	let mut v683: u64;
	let mut v685: u32;
	let mut v690: u32;
	let mut v693: u32;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v704: R<1>;
	let mut v706: R<2>;
	let mut v709: R<1>;
	let mut v713: R<1>;
	let mut v717: R<1>;
	let mut v719: R<2>;
	let mut v736: R<1>;
	let mut v737: u32;
	let mut v738: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v753: u32;
	let mut v754: R<1>;
	let mut v758: R<1>;
	let mut v759: bool;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v762: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(49152);
	i9698089b3dd3cd53(cx, fp.wrapping_add(32256), v25, v87.wrapping_sub(v88));
	v91 = fla((fp as u64).wrapping_add(7936), 176);
	v92 = (l64(v91)[first(&v25) & 15] as u64);
	core::ptr::copy((v92 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = iaa5f307f01ec3341(cx, fp.wrapping_add(32256), v25, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = id1ba8af78dbc54b1(cx, fp.wrapping_add(32256), v25, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v85) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v114 = v113.wrapping_add(360u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v25, v135);
			v137 = bic_r(v25, v136);
			v138 = any(&v137);
			if v138 {
				v141 = cne_r(v128, splat(0u32 as u32));
				v142 = and_r(v137, v141);
				v143 = orr_r(v136, v142);
				v144 = bic_r(v137, v143);
				v145 = any(&v144);
				if v145 {
					v149 = (((v102.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v150 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v149);
					v152 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v152);
					v155 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v155);
					v158 = (((v102.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v159 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v158);
					v161 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v162 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v161);
					v164 = (((v102.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v165 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v164);
					v166 = (((v105 as u64)) as *const u32).read_unaligned();
					v168 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = v102.wrapping_add(56u64);
					v172 = (((v171 as u64)) as *const u32).read_unaligned();
					v173 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v172);
					v174 = v102.wrapping_add(60u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v175);
					v178 = (((v102.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v179 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v178);
					v180 = (fp as u64).wrapping_add(22528);
					v181 = (fp as u64).wrapping_add(35840);
					ibad9249afcfc8cc0(cx, fp.wrapping_add(32256), v144, v102, v173, v176, 5u32, v168, 2u32, v179, v180.wrapping_sub(v181));
					(v186, v187, v188) = (v144, 0u32, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v189 = any(&v186);
							if v189 {
								v202 = splat(if ((v187 < v170)) { u32::MAX } else { 0 });
								v203 = and_r(v186, v202);
								v204 = any(&v203);
								if v204 {
									'b22: {
										v207 = i40af7ba909de078b(cx, fp.wrapping_add(32256), v203, v150, v159, v162, v187, v166, v168);
										v208 = (v207 != 4294967295u32);
										if v208 {
											v211 = iebab1baf95e7af4a(cx, fp.wrapping_add(32256), v203, v150, v159, v162, v187, v166);
											v212 = bsl_r(v203, splat(if v211 { u32::MAX } else { 0 }), splat(if v208 { u32::MAX } else { 0 }));
											v215 = v212;
											break 'b22;
										} else {
											v215 = splat(if v208 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									v216 = v215;
									v217 = and_r(v203, v216);
									v219 = bsl_r(v217, add_r(v188, splat(1u32 as u32)), v188);
									v220 = bic_r(v203, v143);
									v221 = any(&v220);
									if v221 {
										v223 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v220, v223, v219);
										continue 'l12;
									} else {
										v191 = v219;
										break 'b17;
									}
								} else {
									v191 = v188;
									break 'b17;
								}
							} else {
								v191 = v188;
								break 'b17;
							}
						}
						'b23: {
							v192 = (((v171 as u64)) as *const u32).read_unaligned();
							v193 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v144, v87, v192);
							v195 = (((v193.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v196 = cgt_r(v191, splat(0u32 as u32));
							v197 = v196;
							v198 = and_r(v144, v197);
							v199 = any(&v198);
							if v199 {
								v230 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v195 as u32), v191))), R([vdupq_n_u32(0); 1])))[first(&v198) & 15] as u64);
								v231 = i5f240ef7425503f3(cx, fp.wrapping_add(32256), v198, v113, 14u32, v230);
								v233 = bsl_r(v198, splat(if ((!v231)) { u32::MAX } else { 0 }), v196);
								v236 = v233;
								break 'b23;
							} else {
								v236 = v196;
								break 'b23;
							}
						}
						v237 = v236;
						v238 = and_r(v144, v237);
						v239 = orr_r(v143, v238);
						v240 = bic_r(v144, v239);
						v241 = any(&v240);
						if v241 {
							'b30: {
								v243 = (((v171 as u64)) as *const u32).read_unaligned();
								v244 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v240, v87, v243);
								v246 = (((v244.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v247 = (v246 != 0u32);
								if v247 {
									v251 = (((v244.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v252 = (v251 == 0u32);
									v255 = v252;
									break 'b30;
								} else {
									v255 = v247;
									break 'b30;
								}
							}
							'b35: {
								v256 = splat(if v255 { u32::MAX } else { 0 });
								v257 = and_r(v240, v256);
								v258 = any(&v257);
								if v258 {
									'b37: {
										if v258 {
											(v266, v267, v268, v269) = (v257, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l36: loop {
												'b48: {
													v271 = v168.wrapping_mul(8u32).wrapping_add(v267);
													v273 = (((base_on(&v266, (v159.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v279 = (((base_on(&v266, (v159.wrapping_add(((v273.wrapping_add(128u32.wrapping_mul(v271)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v282 = splat(if ((!((v279 != 0u32)))) { u32::MAX } else { 0 });
													v283 = and_r(v266, v282);
													v284 = bic_r(v266, v283);
													v285 = bic_r(v284, v239);
													v286 = any(&v285);
													if v286 {
														v295 = bsl_r(v285, splat(if true { u32::MAX } else { 0 }), v268);
														v300 = (((v102.wrapping_add((((5u32.wrapping_add(v267) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v301 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v285, v87, v300);
														v303 = (((v301.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														if ((v303 == 810440018u32)) {
															v313 = (((v301.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v315 = bsl_r(v285, add_r(v269, splat(v313 as u32)), v269);
															(v307, v308) = (v295, v315);
															break 'b48;
														} else {
															(v307, v308) = (v295, v269);
															break 'b48;
														}
													} else {
														(v307, v308) = (v268, v269);
														break 'b48;
													}
												}
												v309 = bic_r(v266, v239);
												v310 = any(&v309);
												if v310 {
													v318 = v267.wrapping_add(1u32);
													if v310 {
														if ((v318 < 8u32)) {
															(v266, v267, v268, v269) = (v309, v318, v307, v308);
															continue 'l36;
														} else {
															(v288, v289) = (v308, v307);
															break 'b37;
														}
													} else {
														(v288, v289) = (v308, v307);
														break 'b37;
													}
												} else {
													(v288, v289) = (v308, v307);
													break 'b37;
												}
											}
										} else {
											(v288, v289) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b37;
										}
									}
									v290 = bic_r(v257, v239);
									v291 = any(&v290);
									if v291 {
										(v328, v329, v330) = (v290, 0u32, v288);
										'l49: loop {
											'b63: {
												v331 = any(&v328);
												if v331 {
													v339 = (((v159.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v341 = splat(if ((v329 < v339)) { u32::MAX } else { 0 });
													v342 = and_r(v328, v341);
													v343 = any(&v342);
													if v343 {
														'b78: {
															v346 = 8u32.wrapping_mul(v329);
															v352 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v346.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v353 = (v352 != 4294967295u32);
															if v353 {
																v358 = bsl_r(v342, splat(if ((v352.checked_div(8u32).unwrap_or(0) == v168)) { u32::MAX } else { 0 }), splat(if v353 { u32::MAX } else { 0 }));
																v361 = v358;
																break 'b78;
															} else {
																v361 = splat(if v353 { u32::MAX } else { 0 });
																break 'b78;
															}
														}
														'b99: {
															v362 = v361;
															v363 = and_r(v342, v362);
															v364 = any(&v363);
															if v364 {
																v367 = (((v159.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v373 = (((v159.wrapping_add(((v367.wrapping_add(128u32.wrapping_mul(v352)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v375 = bsl_r(v363, splat(if ((v373 != 0u32)) { u32::MAX } else { 0 }), v361);
																v378 = v375;
																break 'b99;
															} else {
																v378 = v361;
																break 'b99;
															}
														}
														'b125: {
															v379 = v378;
															v380 = and_r(v342, v379);
															v381 = any(&v380);
															if v381 {
																'b138: {
																	v388 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v346.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v389 = (fp as u64).wrapping_add(32256);
																	core::ptr::copy((v87 as u64) as *const u8, (v389 as u64) as *mut u8, 176);
																	v392 = splat(if ((v388 == 4294967295u32)) { u32::MAX } else { 0 });
																	v393 = bic_r(v380, v392);
																	v394 = any(&v393);
																	if v394 {
																		v401 = (fp as u64).wrapping_add(38144);
																		v402 = (fp as u64).wrapping_add(50176);
																		i89cc533816c5fea5(cx, fp.wrapping_add(41472), v393, v389, v388, v401.wrapping_sub(v402));
																		v406 = (((v401.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v407 = bsl_r(v393, splat(v406 as u32), splat(0u32 as u32));
																		v410 = v407;
																		break 'b138;
																	} else {
																		v410 = splat(0u32 as u32);
																		break 'b138;
																	}
																}
																v412 = bsl_r(v380, add_r(v330, v410), v330);
																v397 = v412;
																break 'b125;
															} else {
																v397 = v330;
																break 'b125;
															}
														}
														v398 = bic_r(v342, v239);
														v399 = any(&v398);
														if v399 {
															v414 = v329.wrapping_add(1u32);
															(v328, v329, v330) = (v398, v414, v397);
															continue 'l49;
														} else {
															v333 = v397;
															break 'b63;
														}
													} else {
														v333 = v330;
														break 'b63;
													}
												} else {
													v333 = v330;
													break 'b63;
												}
											}
											v334 = v289;
											v335 = and_r(v290, v334);
											v336 = any(&v335);
											if v336 {
												(v419, v420) = (v335, splat(16u32 as u32));
												'l79: loop {
													'b102: {
														v421 = any(&v419);
														if v421 {
															v436 = clt_r(v420, mul_r(splat(2u32 as u32), v333));
															v437 = and_r(v419, v436);
															v438 = any(&v437);
															if v438 {
																v442 = bsl_r(v437, mul_r(v420, splat(2u32 as u32)), v420);
																v443 = bic_r(v437, v239);
																(v419, v420) = (v443, v442);
																continue 'l79;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v423 = bic_r(v335, v239);
													v425 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v420));
													v426 = add_r(v425, splat(4u32 as u32));
													v427 = add_r(v426, splat(160u32 as u32));
													v429 = (((base_on(&v423, (v150.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v431 = (((base_on(&v423, (v150.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v432 = v429.wrapping_add(v431);
													(v446, v447, v448, v449) = (v423, 0u32, splat(0u32 as u32), v427);
													'l113: loop {
														'b143: {
															v450 = any(&v446);
															if v450 {
																v457 = splat(if ((v447 < v432)) { u32::MAX } else { 0 });
																v458 = and_r(v446, v457);
																v459 = any(&v458);
																if v459 {
																	v462 = ic0f2cdac92411d79(cx, fp.wrapping_add(32256), v458, v150, v447);
																	v464 = (((v150.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v469 = (((v150.wrapping_add(((v464.wrapping_add(4u32.wrapping_mul(v462)) as u64))) as u64)) as *const u32).read_unaligned();
																	v473 = (((v150.wrapping_add(((v469.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v476, v477, v478, v479) = (v458, 1u32, v448, v449);
																	'l150: loop {
																		'b169: {
																			v480 = any(&v476);
																			if v480 {
																				v488 = splat(if ((v477 < v473)) { u32::MAX } else { 0 });
																				v489 = and_r(v476, v488);
																				v490 = any(&v489);
																				if v490 {
																					'b189: {
																						v493 = ib01c93f096d69e81(cx, fp.wrapping_add(32256), v489, v150, v159, v168, v447, v477);
																						if ((v493 == 0u32)) {
																							(v503, v504) = (v478, v479);
																							break 'b189;
																						} else {
																							v498 = i35ce078d7becc98a(cx, fp.wrapping_add(32256), v489, v150, v159, v168, v447, v477, v493);
																							if ((!v498)) {
																								(v503, v504) = (v478, v479);
																								break 'b189;
																							} else {
																								if v490 {
																									'b218: {
																										v514 = (((v102.wrapping_add((((5u32.wrapping_add(((v493.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v515 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v489, v87, v514);
																										v517 = (((v515.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v517 == 810440018u32)) {
																											v522 = (((v515.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v525 = v522;
																											break 'b218;
																										} else {
																											v525 = 0u32;
																											break 'b218;
																										}
																									}
																									(v527, v528) = (v489, splat(16u32 as u32));
																									'l222: loop {
																										'b236: {
																											v529 = any(&v527);
																											if v529 {
																												v541 = clt_r(v528, splat(2u32.wrapping_mul(v525) as u32));
																												v542 = and_r(v527, v541);
																												v543 = any(&v542);
																												if v543 {
																													v547 = bsl_r(v542, mul_r(v528, splat(2u32 as u32)), v528);
																													v548 = bic_r(v542, v239);
																													(v527, v528) = (v548, v547);
																													continue 'l222;
																												} else {
																													break 'b236;
																												}
																											} else {
																												break 'b236;
																											}
																										}
																										v531 = bic_r(v489, v239);
																										v533 = bsl_r(v531, add_r(v478, splat(1u32 as u32)), v478);
																										v537 = bsl_r(v531, add_r(v479, mul_r(splat(4u32 as u32), add_r(v528, splat(v525 as u32)))), v479);
																										(v503, v504) = (v533, v537);
																										break 'b189;
																									}
																								} else {
																									(v503, v504) = (v478, v479);
																									break 'b189;
																								}
																							}
																						}
																					}
																					v505 = bic_r(v489, v239);
																					v506 = any(&v505);
																					if v506 {
																						v551 = v477.wrapping_add(1u32);
																						(v476, v477, v478, v479) = (v505, v551, v503, v504);
																						continue 'l150;
																					} else {
																						(v482, v483) = (v503, v504);
																						break 'b169;
																					}
																				} else {
																					(v482, v483) = (v478, v479);
																					break 'b169;
																				}
																			} else {
																				(v482, v483) = (v478, v479);
																				break 'b169;
																			}
																		}
																		v484 = bic_r(v458, v239);
																		v485 = any(&v484);
																		if v485 {
																			v554 = v447.wrapping_add(1u32);
																			(v446, v447, v448, v449) = (v484, v554, v482, v483);
																			continue 'l113;
																		} else {
																			(v452, v453) = (v482, v483);
																			break 'b143;
																		}
																	}
																} else {
																	(v452, v453) = (v448, v449);
																	break 'b143;
																}
															} else {
																(v452, v453) = (v448, v449);
																break 'b143;
															}
														}
														v454 = any(&v423);
														if v454 {
															'b170: {
																v558 = cgt_r(v452, splat(8u32 as u32));
																v559 = and_r(v423, v558);
																v560 = any(&v559);
																if v560 {
																	{ let mut b = bits(&v559); if b != 0 { let a = [(v244.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																	(((v114 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v567 = orr_r(v239, v559);
																	v570 = v567;
																	break 'b170;
																} else {
																	v570 = v239;
																	break 'b170;
																}
															}
															v571 = bic_r(v423, v570);
															v572 = any(&v571);
															if v572 {
																v575 = (l64(cat_w(v453, R([vdupq_n_u32(0); 1])))[first(&v571) & 15] as u64);
																v576 = i5f240ef7425503f3(cx, fp.wrapping_add(32256), v571, v113, 15u32, v575);
																if ((!v576)) {
																	v580 = orr_r(v570, v571);
																	v262 = v580;
																	break 'b35;
																} else {
																	if v572 {
																		v583 = (((v174 as u64)) as *const u32).read_unaligned();
																		v584 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v571, v87, v583);
																		(v587, v588) = (v571, 0u32);
																		'l215: loop {
																			'b225: {
																				v589 = any(&v587);
																				if v589 {
																					v598 = clt_r(splat(v588 as u32), v420);
																					v599 = and_r(v587, v598);
																					v600 = any(&v599);
																					if v600 {
																						(((v584.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v588)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v608 = bic_r(v599, v570);
																						v609 = any(&v608);
																						if v609 {
																							v612 = v588.wrapping_add(1u32);
																							(v587, v588) = (v608, v612);
																							continue 'l215;
																						} else {
																							break 'b225;
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			(((v584.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v571)] as u32));
																			stg_u32_o((0u64.wrapping_add((v584 as u64))) as *mut u8, v425, 1, v571, v452);
																			(v615, v616, v617, v618) = (v571, 0u32, splat(0u32 as u32), v427);
																			'l232: loop {
																				'b243: {
																					v619 = any(&v615);
																					if v619 {
																						v623 = splat(if ((v616 < v432)) { u32::MAX } else { 0 });
																						v624 = and_r(v615, v623);
																						v625 = any(&v624);
																						if v625 {
																							v628 = ic0f2cdac92411d79(cx, fp.wrapping_add(32256), v624, v150, v616);
																							v630 = (((v150.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v635 = (((v150.wrapping_add(((v630.wrapping_add(4u32.wrapping_mul(v628)) as u64))) as u64)) as *const u32).read_unaligned();
																							v639 = (((v150.wrapping_add(((v635.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v642, v643, v644, v645) = (v624, 1u32, v617, v618);
																							'l244: loop {
																								'b251: {
																									v646 = any(&v642);
																									if v646 {
																										v654 = splat(if ((v643 < v639)) { u32::MAX } else { 0 });
																										v655 = and_r(v642, v654);
																										v656 = any(&v655);
																										if v656 {
																											'b256: {
																												v659 = ib01c93f096d69e81(cx, fp.wrapping_add(32256), v655, v150, v159, v168, v616, v643);
																												if ((v659 == 0u32)) {
																													(v669, v670) = (v644, v645);
																													break 'b256;
																												} else {
																													v664 = i35ce078d7becc98a(cx, fp.wrapping_add(32256), v655, v150, v159, v168, v616, v643, v659);
																													if ((!v664)) {
																														(v669, v670) = (v644, v645);
																														break 'b256;
																													} else {
																														if v656 {
																															'b265: {
																																v674 = v659.wrapping_sub(1u32);
																																v675 = (v674 & 255u32);
																																v677 = add_r(v426, mul_r(splat(20u32 as u32), v644));
																																v682 = (((v102.wrapping_add((((5u32.wrapping_add(v675) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v683 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v655, v87, v682);
																																v685 = (((v683.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v685 == 810440018u32)) {
																																	v690 = (((v683.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v693 = v690;
																																	break 'b265;
																																} else {
																																	v693 = 0u32;
																																	break 'b265;
																																}
																															}
																															(v695, v696) = (v655, splat(16u32 as u32));
																															'l266: loop {
																																'b271: {
																																	v697 = any(&v695);
																																	if v697 {
																																		v726 = clt_r(v696, splat(2u32.wrapping_mul(v693) as u32));
																																		v727 = and_r(v695, v726);
																																		v728 = any(&v727);
																																		if v728 {
																																			v732 = bsl_r(v727, mul_r(v696, splat(2u32 as u32)), v696);
																																			v733 = bic_r(v727, v570);
																																			(v695, v696) = (v733, v732);
																																			continue 'l266;
																																		} else {
																																			break 'b271;
																																		}
																																	} else {
																																		break 'b271;
																																	}
																																}
																																v699 = bic_r(v655, v570);
																																v700 = add_r(v677, splat(0u32 as u32));
																																{ let i = words1(v700); stj_u32(v699, splat(v675 as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v704 = add_r(v677, splat(4u32 as u32));
																																v706 = add64(splat64(v584 as u64), cat_w(v704, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v704); stj_u32(v699, splat(v674.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v709 = add_r(v677, splat(8u32 as u32));
																																{ let i = words1(v709); stj_u32(v699, v696, |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v713 = add_r(v677, splat(12u32 as u32));
																																{ let i = words1(v713); stj_u32(v699, v645, |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v717 = add_r(v677, splat(16u32 as u32));
																																v719 = add64(splat64(v584 as u64), cat_w(v717, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v717); stj_u32(v699, add_r(v645, mul_r(splat(4u32 as u32), v696)), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v736, v737) = (v699, 0u32);
																																'l272: loop {
																																	'b277: {
																																		v738 = any(&v736);
																																		if v738 {
																																			v748 = clt_r(splat(v737 as u32), v696);
																																			v749 = and_r(v736, v748);
																																			v750 = any(&v749);
																																			if v750 {
																																				v753 = 4u32.wrapping_mul(v737);
																																				v754 = add_r(v645, splat(v753 as u32));
																																				{ let i = words1(v754); stj_u32(v749, splat(0u32 as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v758 = bic_r(v749, v570);
																																				v759 = any(&v758);
																																				if v759 {
																																					v762 = v737.wrapping_add(1u32);
																																					(v736, v737) = (v758, v762);
																																					continue 'l272;
																																				} else {
																																					break 'b277;
																																				}
																																			} else {
																																				break 'b277;
																																			}
																																		} else {
																																			break 'b277;
																																		}
																																	}
																																	v743 = bsl_r(v699, add_r(v645, mul_r(splat(4u32 as u32), add_r(v696, splat(v693 as u32)))), v645);
																																	v745 = bsl_r(v699, add_r(v644, splat(1u32 as u32)), v644);
																																	(v669, v670) = (v745, v743);
																																	break 'b256;
																																}
																															}
																														} else {
																															(v669, v670) = (v644, v645);
																															break 'b256;
																														}
																													}
																												}
																											}
																											v671 = bic_r(v655, v570);
																											v672 = any(&v671);
																											if v672 {
																												v765 = v643.wrapping_add(1u32);
																												(v642, v643, v644, v645) = (v671, v765, v669, v670);
																												continue 'l244;
																											} else {
																												(v648, v649) = (v669, v670);
																												break 'b251;
																											}
																										} else {
																											(v648, v649) = (v644, v645);
																											break 'b251;
																										}
																									} else {
																										(v648, v649) = (v644, v645);
																										break 'b251;
																									}
																								}
																								v650 = bic_r(v624, v570);
																								v651 = any(&v650);
																								if v651 {
																									v768 = v616.wrapping_add(1u32);
																									(v615, v616, v617, v618) = (v650, v768, v648, v649);
																									continue 'l232;
																								} else {
																									break 'b243;
																								}
																							}
																						} else {
																							break 'b243;
																						}
																					} else {
																						break 'b243;
																					}
																				}
																				if v572 {
																					(((v244.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v571)] as u32));
																					v262 = v570;
																					break 'b35;
																				} else {
																					v262 = v570;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v262 = v570;
																		break 'b35;
																	}
																}
															} else {
																v262 = v570;
																break 'b35;
															}
														} else {
															v262 = v239;
															break 'b35;
														}
													}
												}
											} else {
												v262 = v239;
												break 'b35;
											}
										}
									} else {
										v262 = v239;
										break 'b35;
									}
								} else {
									v262 = v239;
									break 'b35;
								}
							}
							v263 = bic_r(v240, v262);
							v264 = any(&v263);
							if v264 {
								'b51: {
									if v264 {
										(v777, v778) = (0u32, splat64(0u64 as u64));
										'l50: loop {
											(v784, v785, v786) = (v263, 0u32, splat(0u32 as u32));
											'l56: loop {
												'b75: {
													v787 = any(&v784);
													if v787 {
														v798 = splat(if ((v785 < v170)) { u32::MAX } else { 0 });
														v799 = and_r(v784, v798);
														v800 = any(&v799);
														if v800 {
															'b91: {
																v803 = i162b4cda9d78b1d1(cx, fp.wrapping_add(32256), v799, v87, v150, v153, v156, v159, v180, v162, v165, v785, v166, v168);
																v804 = (v803 != 4294967295u32);
																if v804 {
																	v807 = i0949a91ac987cc63(cx, fp.wrapping_add(34304), v799, v150, v159, v162, v785, v166);
																	v814 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v807).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v817 = bsl_r(v799, splat(if ((v814.checked_rem(8u32).unwrap_or(0) == v777)) { u32::MAX } else { 0 }), splat(if v804 { u32::MAX } else { 0 }));
																	v820 = v817;
																	break 'b91;
																} else {
																	v820 = splat(if v804 { u32::MAX } else { 0 });
																	break 'b91;
																}
															}
															'b114: {
																v821 = v820;
																v822 = and_r(v799, v821);
																v823 = any(&v822);
																if v823 {
																	v825 = i4aa08574dad442eb(cx, fp.wrapping_add(32256), v822, v165, v803);
																	v827 = bsl_r(v822, add_r(v786, splat(v825 as u32)), v786);
																	v830 = v827;
																	break 'b114;
																} else {
																	v830 = v786;
																	break 'b114;
																}
															}
															v831 = bic_r(v799, v262);
															v832 = any(&v831);
															if v832 {
																v834 = v785.wrapping_add(1u32);
																(v784, v785, v786) = (v831, v834, v830);
																continue 'l56;
															} else {
																v789 = v830;
																break 'b75;
															}
														} else {
															v789 = v786;
															break 'b75;
														}
													} else {
														v789 = v786;
														break 'b75;
													}
												}
												'b94: {
													v791 = ceq_r(v789, splat(0u32 as u32));
													v792 = and_r(v263, v791);
													v793 = bic_r(v263, v792);
													v794 = bic_r(v793, v262);
													v795 = any(&v794);
													if v795 {
														'b105: {
															v841 = (((v102.wrapping_add((((5u32.wrapping_add(v777) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v842 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v794, v87, v841);
															v843 = (words1(v789)[first(&v794) & 15] as u32);
															v844 = i373146bebd102060(cx, fp.wrapping_add(32256), v794, v842, v843);
															if ((v844 == 4294967295u32)) {
																(v852, v853, v854, v855) = (v794, 0u32, splat(268435455u32 as u32), v778);
																break 'b105;
															} else {
																(v852, v853, v854, v855) = (v794, 0u32, splat(v844 as u32), v778);
																break 'b105;
															}
														}
														'l105: loop {
															v856 = any(&v852);
															if v856 {
																v859 = splat(if ((v853 < v170)) { u32::MAX } else { 0 });
																v860 = and_r(v852, v859);
																v861 = any(&v860);
																if v861 {
																	'b153: {
																		v864 = i162b4cda9d78b1d1(cx, fp.wrapping_add(32256), v860, v87, v150, v153, v156, v159, v180, v162, v165, v853, v166, v168);
																		v865 = (v864 == 4294967295u32);
																		if v865 {
																			v881 = splat(if v865 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v869 = i0949a91ac987cc63(cx, fp.wrapping_add(34304), v860, v150, v159, v162, v853, v166);
																			v876 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v869).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v879 = bsl_r(v860, splat(if ((v876.checked_rem(8u32).unwrap_or(0) != v777)) { u32::MAX } else { 0 }), splat(if v865 { u32::MAX } else { 0 }));
																			v881 = v879;
																			break 'b153;
																		}
																	}
																	'b171: {
																		v882 = v881;
																		v883 = bic_r(v860, v882);
																		v884 = any(&v883);
																		if v884 {
																			v886 = i4aa08574dad442eb(cx, fp.wrapping_add(32256), v883, v165, v864);
																			v888 = bsl_r(v883, splat(if ((v886 == 0u32)) { u32::MAX } else { 0 }), v881);
																			v891 = v888;
																			break 'b171;
																		} else {
																			v891 = v881;
																			break 'b171;
																		}
																	}
																	'b196: {
																		v892 = v891;
																		v893 = and_r(v860, v892);
																		v894 = bic_r(v860, v893);
																		v895 = bic_r(v894, v262);
																		v896 = any(&v895);
																		if v896 {
																			(((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v864).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v854)[last(&v895)] as u32));
																			v906 = cne_r(v854, splat(268435455u32 as u32));
																			v907 = and_r(v895, v906);
																			v908 = any(&v907);
																			if v908 {
																				v916 = i4aa08574dad442eb(cx, fp.wrapping_add(32256), v907, v165, v864);
																				v918 = bsl_r(v907, add_r(v854, splat(v916 as u32)), v854);
																				v919 = i4aa08574dad442eb(cx, fp.wrapping_add(32256), v907, v165, v864);
																				v922 = bsl_w(v907, add64(v855, splat64(((v919 as u64)) as u64)), v855);
																				(v911, v912) = (v918, v922);
																				break 'b196;
																			} else {
																				(v911, v912) = (v854, v855);
																				break 'b196;
																			}
																		} else {
																			(v911, v912) = (v854, v855);
																			break 'b196;
																		}
																	}
																	v913 = bic_r(v860, v262);
																	v914 = any(&v913);
																	if v914 {
																		v925 = v853.wrapping_add(1u32);
																		(v852, v853, v854, v855) = (v913, v925, v911, v912);
																		continue 'l105;
																	} else {
																		v848 = v912;
																		break 'b94;
																	}
																} else {
																	v848 = v855;
																	break 'b94;
																}
															} else {
																v848 = v855;
																break 'b94;
															}
														}
													} else {
														v848 = v778;
														break 'b94;
													}
												}
												if v264 {
													v928 = v777.wrapping_add(1u32);
													if v264 {
														if ((v928 < 8u32)) {
															(v777, v778) = (v928, v848);
															continue 'l50;
														} else {
															v780 = v848;
															break 'b51;
														}
													} else {
														v780 = v848;
														break 'b51;
													}
												} else {
													v780 = v848;
													break 'b51;
												}
											}
										}
									} else {
										v780 = splat64(0u64 as u64);
										break 'b51;
									}
								}
								if v264 {
									(v938, v939, v940) = (v263, 0u32, splat(v195 as u32));
									'l66: loop {
										'b86: {
											v941 = any(&v938);
											if v941 {
												v946 = splat(if ((v939 < v170)) { u32::MAX } else { 0 });
												v947 = and_r(v938, v946);
												v948 = any(&v947);
												if v948 {
													'b108: {
														v951 = i40af7ba909de078b(cx, fp.wrapping_add(32256), v947, v150, v159, v162, v939, v166, v168);
														v952 = (v951 == 4294967295u32);
														if v952 {
															v960 = splat(if v952 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v956 = iebab1baf95e7af4a(cx, fp.wrapping_add(32256), v947, v150, v159, v162, v939, v166);
															v958 = bsl_r(v947, splat(if ((!v956)) { u32::MAX } else { 0 }), splat(if v952 { u32::MAX } else { 0 }));
															v960 = v958;
															break 'b108;
														}
													}
													'b134: {
														v961 = v960;
														v962 = and_r(v947, v961);
														v963 = bic_r(v947, v962);
														v964 = bic_r(v963, v262);
														v965 = any(&v964);
														if v965 {
															v968 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v974 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v968.wrapping_mul(v939).wrapping_add(3u32))) as u64)));
															(((v974 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v940))[last(&v964)] as u32));
															v978 = bsl_r(v964, add_r(v940, splat(1u32 as u32)), v940);
															v981 = v978;
															break 'b134;
														} else {
															v981 = v940;
															break 'b134;
														}
													}
													v982 = bic_r(v947, v262);
													v983 = any(&v982);
													if v983 {
														v985 = v939.wrapping_add(1u32);
														(v938, v939, v940) = (v982, v985, v981);
														continue 'l66;
													} else {
														v943 = v981;
														break 'b86;
													}
												} else {
													v943 = v940;
													break 'b86;
												}
											} else {
												v943 = v940;
												break 'b86;
											}
										}
										if v264 {
											'b122: {
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v943)[last(&v263)] as u32));
												if v264 {
													(v992, v993) = (0u32, v780);
													'l121: loop {
														(v999, v1000, v1001) = (v263, 0u32, splat(0u32 as u32));
														'l135: loop {
															'b156: {
																v1002 = any(&v999);
																if v1002 {
																	v1013 = splat(if ((v1000 < v170)) { u32::MAX } else { 0 });
																	v1014 = and_r(v999, v1013);
																	v1015 = any(&v1014);
																	if v1015 {
																		'b172: {
																			v1018 = i40af7ba909de078b(cx, fp.wrapping_add(32256), v1014, v150, v159, v162, v1000, v166, v168);
																			v1019 = (v1018 == v992);
																			if v1019 {
																				v1022 = iebab1baf95e7af4a(cx, fp.wrapping_add(32256), v1014, v150, v159, v162, v1000, v166);
																				v1024 = bsl_r(v1014, splat(if ((!v1022)) { u32::MAX } else { 0 }), splat(if v1019 { u32::MAX } else { 0 }));
																				v1027 = v1024;
																				break 'b172;
																			} else {
																				v1027 = splat(if v1019 { u32::MAX } else { 0 });
																				break 'b172;
																			}
																		}
																		v1028 = v1027;
																		v1029 = and_r(v1014, v1028);
																		v1031 = bsl_r(v1029, add_r(v1001, splat(1u32 as u32)), v1001);
																		v1032 = bic_r(v1014, v262);
																		v1033 = any(&v1032);
																		if v1033 {
																			v1035 = v1000.wrapping_add(1u32);
																			(v999, v1000, v1001) = (v1032, v1035, v1031);
																			continue 'l135;
																		} else {
																			v1004 = v1031;
																			break 'b156;
																		}
																	} else {
																		v1004 = v1001;
																		break 'b156;
																	}
																} else {
																	v1004 = v1001;
																	break 'b156;
																}
															}
															'b175: {
																v1006 = ceq_r(v1004, splat(0u32 as u32));
																v1007 = and_r(v263, v1006);
																v1008 = bic_r(v263, v1007);
																v1009 = bic_r(v1008, v262);
																v1010 = any(&v1009);
																if v1010 {
																	'b186: {
																		v1042 = (((v102.wrapping_add((((5u32.wrapping_add(v992) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v1043 = i69bb0c54529c180e(cx, fp.wrapping_add(32256), v1009, v87, v1042);
																		v1044 = (words1(v1004)[first(&v1009) & 15] as u32);
																		v1045 = i373146bebd102060(cx, fp.wrapping_add(32256), v1009, v1043, v1044);
																		if ((v1045 == 4294967295u32)) {
																			(v1053, v1054, v1055, v1056) = (v1009, 0u32, splat(268435455u32 as u32), v993);
																			break 'b186;
																		} else {
																			(v1053, v1054, v1055, v1056) = (v1009, 0u32, splat(v1045 as u32), v993);
																			break 'b186;
																		}
																	}
																	'l186: loop {
																		v1057 = any(&v1053);
																		if v1057 {
																			v1060 = splat(if ((v1054 < v170)) { u32::MAX } else { 0 });
																			v1061 = and_r(v1053, v1060);
																			v1062 = any(&v1061);
																			if v1062 {
																				'b221: {
																					v1065 = i40af7ba909de078b(cx, fp.wrapping_add(32256), v1061, v150, v159, v162, v1054, v166, v168);
																					v1066 = (v1065 != v992);
																					if v1066 {
																						v1073 = splat(if v1066 { u32::MAX } else { 0 });
																						break 'b221;
																					} else {
																						v1070 = iebab1baf95e7af4a(cx, fp.wrapping_add(32256), v1061, v150, v159, v162, v1054, v166);
																						v1071 = bsl_r(v1061, splat(if v1070 { u32::MAX } else { 0 }), splat(if v1066 { u32::MAX } else { 0 }));
																						v1073 = v1071;
																						break 'b221;
																					}
																				}
																				'b233: {
																					v1074 = v1073;
																					v1075 = and_r(v1061, v1074);
																					v1076 = bic_r(v1061, v1075);
																					v1077 = bic_r(v1076, v262);
																					v1078 = any(&v1077);
																					if v1078 {
																						v1081 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1087 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1081.wrapping_mul(v1054).wrapping_add(3u32))) as u64)));
																						(((v1087 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1055))[last(&v1077)] as u32));
																						v1091 = cne_r(v1055, splat(268435455u32 as u32));
																						v1092 = and_r(v1077, v1091);
																						v1094 = bsl_r(v1092, add_r(v1055, splat(1u32 as u32)), v1055);
																						v1096 = bsl_w(v1092, add64(v1056, splat64(1u64 as u64)), v1056);
																						(v1099, v1100) = (v1094, v1096);
																						break 'b233;
																					} else {
																						(v1099, v1100) = (v1055, v1056);
																						break 'b233;
																					}
																				}
																				v1101 = bic_r(v1061, v262);
																				v1102 = any(&v1101);
																				if v1102 {
																					v1104 = v1054.wrapping_add(1u32);
																					(v1053, v1054, v1055, v1056) = (v1101, v1104, v1099, v1100);
																					continue 'l186;
																				} else {
																					v1049 = v1100;
																					break 'b175;
																				}
																			} else {
																				v1049 = v1056;
																				break 'b175;
																			}
																		} else {
																			v1049 = v1056;
																			break 'b175;
																		}
																	}
																} else {
																	v1049 = v993;
																	break 'b175;
																}
															}
															if v264 {
																v1107 = v992.wrapping_add(1u32);
																if v264 {
																	if ((v1107 < 8u32)) {
																		(v992, v993) = (v1107, v1049);
																		continue 'l121;
																	} else {
																		v995 = v1049;
																		break 'b122;
																	}
																} else {
																	v995 = v1049;
																	break 'b122;
																}
															} else {
																v995 = v1049;
																break 'b122;
															}
														}
													}
												} else {
													v995 = v780;
													break 'b122;
												}
											}
											if v264 {
												v1115 = v244.wrapping_add(344u64);
												v1116 = (((v1115 as u64)) as *const u64).read_unaligned();
												(((v1115 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1116 as u64), v995))[last(&v263)] as u64));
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
			} else {
				return ;
			}
		}
	}
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie673b77202252c12(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: R<1>;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v80: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v80, 1, v51, a6);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6b0b377fec46735(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i77acd0abf819d48b(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `ch_keep`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6c8a2a9a40edbe2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v19: u32;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v62: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v64: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v90: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v105: i64;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v168: R<2>;
	let mut v173: R<1>;
	let mut v243: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v180: R<2>;
	let mut v186: R<2>;
	let mut v193: R<1>;
	let mut v194: u32;
	let mut v195: R<1>;
	let mut v191: R<1>;
	let mut v255: R<2>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v196: bool;
	let mut v262: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v238: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v307: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v308: u64;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v264: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v291: R<2>;
	let mut v294: R<1>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v235: u32;
	let mut v304: u32;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v37 = (l64(a0)[first(&v3) & 15] as u64);
		v39 = eq64(a0, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = (l64(a1)[first(&v3) & 15] as u64);
		v43 = eq64(a1, splat64(v41 as u64));
		v44 = bic_r(v3, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a4)[first(&v3) & 15] as u64);
		v48 = eq64(a4, splat64(v46 as u64));
		v49 = bic_r(v3, v48);
		v50 = orr_r(v45, v49);
		v51 = any(&v50);
		if v51 {
			v53 = ic7520f1524462589(cx, fp.wrapping_add(11776), v3, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v59, v60, v61) = (v3, v53, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v62 = any(&v59);
					if v62 {
						v71 = cne_r(v60, splat(4294967295u32 as u32));
						v72 = and_r(v59, v71);
						v73 = any(&v72);
						if v73 {
							'b13: {
								v77 = clt_r(v61, splat(64u32 as u32));
								v78 = and_r(v72, v77);
								v79 = any(&v78);
								if v79 {
									sta_u32(add64(a4, cat_w(add_r(a5, mul_r(splat(4u32 as u32), v61)), R([vdupq_n_u32(0); 1]))), v78, v60);
									break 'b13;
								} else {
									break 'b13;
								}
							}
							v90 = bsl_r(v72, add_r(v61, splat(1u32 as u32)), v61);
							if v73 {
								v92 = add64(a0, splat64(180u64 as u64));
								v93 = lda_u32(v92, v72);
								v94 = id9ebca369a132131(cx, fp.wrapping_add(19456), v72, a0, v93, v60, splat(2u32 as u32));
								v95 = lda_u32(v92, v72);
								v96 = id9ebca369a132131(cx, fp.wrapping_add(19456), v72, a0, v95, v60, splat(3u32 as u32));
								v97 = ic7520f1524462589(cx, fp.wrapping_add(11776), v72, a0, a2, a3, splat(if false { u32::MAX } else { 0 }), v94, v96);
								(v59, v60, v61) = (v72, v97, v90);
								continue 'l3;
							} else {
								v64 = v90;
								break 'b9;
							}
						} else {
							v64 = v61;
							break 'b9;
						}
					} else {
						v64 = v61;
						break 'b9;
					}
				}
				v66 = clt_r(v64, splat(64u32 as u32));
				v67 = bic_r(v3, v66);
				v68 = bsl_r(v67, splat(64u32 as u32), v64);
				(v100, v101, v102) = (v3, 0u32, splat(0u32 as u32));
				'l12: loop {
					'b20: {
						v103 = any(&v100);
						if v103 {
							v113 = clt_r(splat(v101 as u32), v68);
							v114 = and_r(v100, v113);
							v115 = any(&v114);
							if v115 {
								'b25: {
									v122 = lda_u32(add64(a4, cat_w(add_r(a5, splat(4u32.wrapping_mul(v101) as u32)), R([vdupq_n_u32(0); 1]))), v114);
									v123 = add64(a0, splat64(180u64 as u64));
									v124 = lda_u32(v123, v114);
									v125 = id9ebca369a132131(cx, fp.wrapping_add(19456), v114, a0, v124, v122, splat(2u32 as u32));
									v126 = lda_u32(v123, v114);
									v127 = id9ebca369a132131(cx, fp.wrapping_add(19456), v114, a0, v126, v122, splat(3u32 as u32));
									v128 = i1dae55981a333c35(cx, fp.wrapping_add(11776), v114, a0, a2, a3, v125, v127);
									v129 = fla((fp as u64).wrapping_add(9728), 4);
									v130 = lda_u32(v123, v114);
									v131 = id9ebca369a132131(cx, fp.wrapping_add(11776), v114, a0, v130, v122, splat(5u32 as u32));
									{ let v: R<2> = v131; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v114, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v114, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
									v133 = add_r(a5, splat(1688u32 as u32));
									v134 = 8u32.wrapping_mul(v101);
									v137 = add64(a4, cat_w(add_r(v133, splat(v134 as u32)), R([vdupq_n_u32(0); 1])));
									v138 = lda_u32(v123, v114);
									v139 = id9ebca369a132131(cx, fp.wrapping_add(11776), v114, a0, v138, v122, splat(4u32 as u32));
									sta_u64(v137, v114, v139);
									v144 = add64(a4, cat_w(add_r(add_r(a5, splat(2200u32 as u32)), splat(v134 as u32)), R([vdupq_n_u32(0); 1])));
									v145 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									sta_u64(v144, v114, v145);
									v150 = add64(a4, cat_w(add_r(add_r(a5, splat(2712u32 as u32)), splat(v101 as u32)), R([vdupq_n_u32(0); 1])));
									v151 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v152 = ida8d96b1318bb928(cx, fp.wrapping_add(11776), v114, a0, v151);
									v153 = v152;
									v154 = bic_r(v114, v153);
									sta_u8(v150, v114, and_r(bsl_r(v154, splat(0u32 as u32), splat(1u32 as u32)), splat(0xff)));
									v160 = cgt_r(add_r(v102, v128), splat(128u32 as u32));
									v161 = and_r(v114, v160);
									v162 = any(&v161);
									if v162 {
										v168 = add64(a4, cat_w(add_r(add_r(a5, splat(256u32 as u32)), splat(v101 as u32)), R([vdupq_n_u32(0); 1])));
										sta_u8(v168, v161, splat(((255u32 as u8)) as u32));
										v173 = v161;
										break 'b25;
									} else {
										v173 = v10;
										break 'b25;
									}
								}
								'b32: {
									v174 = bic_r(v114, v173);
									v175 = any(&v174);
									if v175 {
										v180 = add64(a4, cat_w(add_r(add_r(a5, splat(256u32 as u32)), splat(v101 as u32)), R([vdupq_n_u32(0); 1])));
										sta_u8(v180, v174, and_r(v128, splat(0xff)));
										v186 = add64(a4, cat_w(add_r(add_r(a5, splat(320u32 as u32)), splat(v101 as u32)), R([vdupq_n_u32(0); 1])));
										sta_u8(v186, v174, and_r(v102, splat(0xff)));
										(v193, v194, v195) = (v174, 0u32, v102);
										'l31: loop {
											v196 = any(&v193);
											if v196 {
												v199 = clt_r(splat(v194 as u32), v128);
												v200 = and_r(v193, v199);
												v201 = any(&v200);
												if v201 {
													'b49: {
														v204 = i27f5510789fd87cb(cx, fp.wrapping_add(11776), v200, a0, a1, a2, a3, v122, splat(v194 as u32));
														v205 = fla((fp as u64).wrapping_add(10496), 4);
														v307 = (fp as u64).wrapping_add(10496);
														{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v200, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v200, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
														v208 = ceq_r(v204, splat(4294967295u32 as u32));
														v209 = bic_r(v200, v208);
														v210 = any(&v209);
														if v210 {
															v214 = ib4d7c972b7a2274f(cx, fp.wrapping_add(11776), v209, a0, a2, cat_w(v204, R([vdupq_n_u32(0); 1])), v307);
															v215 = bsl_r(v209, v214, splat(254u32 as u32));
															v218 = v215;
															break 'b49;
														} else {
															v218 = splat(254u32 as u32);
															break 'b49;
														}
													}
													v222 = add64(a4, cat_w(add_r(add_r(a5, splat(384u32 as u32)), v195), R([vdupq_n_u32(0); 1])));
													sta_u8(v222, v200, and_r(v218, splat(0xff)));
													v225 = add_r(a5, splat(512u32 as u32));
													v229 = add64(a4, cat_w(add_r(v225, mul_r(splat(8u32 as u32), v195)), R([vdupq_n_u32(0); 1])));
													v230 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													sta_u64(v229, v200, v230);
													v233 = bsl_r(v200, add_r(v195, splat(1u32 as u32)), v195);
													if v201 {
														v235 = v194.wrapping_add(1u32);
														(v193, v194, v195) = (v200, v235, v233);
														continue 'l31;
													} else {
														v191 = v233;
														break 'b32;
													}
												} else {
													v191 = v195;
													break 'b32;
												}
											} else {
												v191 = v195;
												break 'b32;
											}
										}
									} else {
										v191 = v102;
										break 'b32;
									}
								}
								if v115 {
									v238 = v101.wrapping_add(1u32);
									(v100, v101, v102) = (v114, v238, v191);
									continue 'l12;
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					}
					'b26: {
						v105 = ((-1i64 as i32) as i64);
						v106 = i1dae55981a333c35(cx, fp.wrapping_add(11776), v3, a0, a2, a3, splat64(v105 as u64), splat64(v105 as u64));
						v108 = cgt_r(v106, splat(16u32 as u32));
						v109 = and_r(v3, v108);
						v110 = any(&v109);
						if v110 {
							v243 = add64(a4, cat_w(add_r(a5, splat(1536u32 as u32)), R([vdupq_n_u32(0); 1])));
							sta_u8_o(v243, v109, splat(((255u32 as u8)) as u32));
							(v248, v249) = (v109, v64);
							break 'b26;
						} else {
							(v248, v249) = (v10, splat(v19 as u32));
							break 'b26;
						}
					}
					v250 = bic_r(v3, v248);
					v251 = any(&v250);
					if v251 {
						v255 = add64(a4, cat_w(add_r(a5, splat(1536u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u8_o(v255, v250, and_r(v106, splat(0xff)));
						(v260, v261) = (v250, 0u32);
						'l33: loop {
							'b44: {
								v262 = any(&v260);
								if v262 {
									v267 = clt_r(splat(v261 as u32), v106);
									v268 = and_r(v260, v267);
									v269 = any(&v268);
									if v269 {
										'b50: {
											v273 = if2ad5947ac2cd3cc(cx, fp.wrapping_add(11776), v268, a0, a2, a3, splat64(v105 as u64), splat64(v105 as u64), splat64(((v261 as i64)) as u64));
											v274 = fla((fp as u64).wrapping_add(9728), 4);
											v308 = (fp as u64).wrapping_add(9728);
											{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v268, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v268, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v277 = ceq_r(v273, splat(4294967295u32 as u32));
											v278 = bic_r(v268, v277);
											v279 = any(&v278);
											if v279 {
												v283 = ib4d7c972b7a2274f(cx, fp.wrapping_add(11776), v278, a0, a2, cat_w(v273, R([vdupq_n_u32(0); 1])), v308);
												v284 = bsl_r(v278, v283, splat(254u32 as u32));
												v287 = v284;
												break 'b50;
											} else {
												v287 = splat(254u32 as u32);
												break 'b50;
											}
										}
										v291 = add64(a4, cat_w(add_r(add_r(a5, splat(1544u32 as u32)), splat(v261 as u32)), R([vdupq_n_u32(0); 1])));
										sta_u8(v291, v268, and_r(v287, splat(0xff)));
										v294 = add_r(a5, splat(1560u32 as u32));
										v298 = add64(a4, cat_w(add_r(v294, splat(8u32.wrapping_mul(v261) as u32)), R([vdupq_n_u32(0); 1])));
										v299 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										sta_u64(v298, v268, v299);
										v301 = bic_r(v268, v248);
										v302 = any(&v301);
										if v302 {
											v304 = v261.wrapping_add(1u32);
											(v260, v261) = (v301, v304);
											continue 'l33;
										} else {
											break 'b44;
										}
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							}
							v264 = bsl_r(v250, v64, v249);
							v57 = v264;
							break 'b4;
						}
					} else {
						v57 = v249;
						break 'b4;
					}
				}
			}
		} else {
			v55 = i9f38b85a1279c374(cx, fp.wrapping_add(0), v3, v37, v41, a2, a3, v46, a5);
			v57 = v55;
			break 'b4;
		}
	}
	return v57;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6f311e712be3aad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i443f37268b8b037f(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = if3c3c963410d6e3f(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie75bc31d8a54f2db(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v198: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v205: u32;
	let mut v210: u32;
	let mut v207: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v208: u32;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: R<2>;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(82432);
	i9698089b3dd3cd53(cx, fp.wrapping_add(65536), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v6) & 15] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = iaa5f307f01ec3341(cx, fp.wrapping_add(65536), v6, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = id1ba8af78dbc54b1(cx, fp.wrapping_add(65536), v6, v63);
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
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(85504);
					idd5f9a53fc2fb5f1(cx, fp.wrapping_add(65536), v106, v56, v71, v74, true, v109.wrapping_sub(v110));
					v113 = fla((fp as u64).wrapping_add(19968), 216);
					v114 = (l64(v113)[first(&v106) & 15] as u64);
					core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v117 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v119 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v120 = v71.wrapping_add(4u64);
					v121 = (((v120 as u64)) as *const u32).read_unaligned();
					v122 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v106, v56, v121);
					v123 = (fp as u64).wrapping_add(33792);
					v124 = (fp as u64).wrapping_add(68608);
					ifb4b323b8cd1887a(cx, fp.wrapping_add(65536), v106, v122, v119, v123.wrapping_sub(v124));
					v127 = fla((fp as u64).wrapping_add(33792), 64);
					v128 = (l64(v127)[first(&v106) & 15] as u64);
					core::ptr::copy((v128 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
					v130 = (((v120 as u64)) as *const u32).read_unaligned();
					v131 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v106, v56, v130);
					v133 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v134 = i69bb0c54529c180e(cx, fp.wrapping_add(65536), v106, v56, v133);
					v135 = (fp as u64).wrapping_add(65536);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79360);
					i9ec97d8c33d4f019(cx, fp.wrapping_add(65536), v106, v134, v109, v139, v140.wrapping_sub(v141));
					v144 = fla((fp as u64).wrapping_add(38144), 104);
					v145 = (l64(v144)[first(&v106) & 15] as u64);
					core::ptr::copy((v145 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v148 = (((v135 as u64)) as *const u64).read_unaligned();
					v150 = (((v148.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v152 = clt_r(v97, splat(v150 as u32));
					v153 = and_r(v106, v152);
					v154 = any(&v153);
					if v154 {
						i8ec037fd1358585d(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						i19359163264ad2d2(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v161 = (fp as u64).wrapping_add(44800);
					v162 = (fp as u64).wrapping_add(75264);
					i12a18a083a27f78d(cx, fp.wrapping_add(65536), v106, v109, v161.wrapping_sub(v162));
					v165 = fla((fp as u64).wrapping_add(44800), 20);
					v166 = (l64(v165)[first(&v106) & 15] as u64);
					core::ptr::copy((v166 as u64) as *const u8, (v161 as u64) as *mut u8, 20);
					v168 = (((v161 as u64)) as *const u32).read_unaligned();
					v169 = (fp as u64).wrapping_add(45568);
					i12a18a083a27f78d(cx, fp.wrapping_add(65536), v106, v109, v169.wrapping_sub(v162));
					v172 = fla((fp as u64).wrapping_add(45568), 20);
					v173 = (l64(v172)[first(&v106) & 15] as u64);
					core::ptr::copy((v173 as u64) as *const u8, (v169 as u64) as *mut u8, 20);
					v176 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v177 = v168.wrapping_add(v176);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v179 = (((v135 as u64)) as *const u64).read_unaligned();
					v181 = (((v179.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v184 = clt_r(v97, splat(v177.wrapping_mul(v181) as u32));
					v185 = and_r(v106, v184);
					v186 = any(&v185);
					if v186 {
						v188 = (fp as u64).wrapping_add(46336);
						v189 = (fp as u64).wrapping_add(90624);
						idc1fade38abd1a50(cx, fp.wrapping_add(65536), v185, v109, v131, v188.wrapping_sub(v189));
						v192 = fla((fp as u64).wrapping_add(46336), 288);
						v193 = (l64(v192)[first(&v185) & 15] as u64);
						core::ptr::copy((v193 as u64) as *const u8, (v188 as u64) as *mut u8, 288);
						i30e9277840b0290e(cx, fp.wrapping_add(65536), v185, v131, v140, v188, v97);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v198 = ibd5740c6bc4ee988(cx, fp.wrapping_add(65536), v106, v117);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v200 = (((v135 as u64)) as *const u64).read_unaligned();
					v202 = (((v200.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v205 = v202.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v107 {
						if ((1u32 < v205)) {
							v207 = 1u32;
							'l21: loop {
								v208 = v207.wrapping_mul(2u32);
								if v107 {
									if ((v208 < v205)) {
										v207 = v208;
										continue 'l21;
									} else {
										v210 = v208;
										break 'b20;
									}
								} else {
									v210 = v208;
									break 'b20;
								}
							}
						} else {
							v210 = 1u32;
							break 'b20;
						}
					} else {
						v210 = 1u32;
						break 'b20;
					}
				}
				v213 = clt_r(v97, splat(v198.wrapping_mul(v210) as u32));
				v214 = and_r(v106, v213);
				v215 = any(&v214);
				if v215 {
					v227 = (fp as u64).wrapping_add(55552);
					v228 = (fp as u64).wrapping_add(90624);
					idc1fade38abd1a50(cx, fp.wrapping_add(65536), v214, v109, v131, v227.wrapping_sub(v228));
					v231 = fla((fp as u64).wrapping_add(55552), 288);
					v232 = (l64(v231)[first(&v214) & 15] as u64);
					core::ptr::copy((v232 as u64) as *const u8, (v227 as u64) as *mut u8, 288);
					ied72cc809147eba8(cx, fp.wrapping_add(65536), v214, v109, v131, v227, v97);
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

/// `sk_page_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie762d33eda9264b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<1, 2>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v36 as u64))) as *const u32, v29.0[r], v33.0[r]) }]);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 1]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v36 as u64))) as *const u32, v29.0[r], v33.0[r]) }]);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (add_r(v65, splat(v64 as u32)), v29, v33); for r in 0..1 { scatter_u32((0u64.wrapping_add((v36 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `drop_parts_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie78e0ef6e7313130(cx: Cx) {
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
	i9e717bbdc5b8ef56(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7ac43bac6152dbe(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7b49cce7524bef3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<2>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	'b3: {
		v3 = k;
		v18 = lo::<1, 2>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R([{ let r = 0usize; vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]));
			v60 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 1])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

