//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iae1bed701bdb6c99(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v25: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<4>;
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
	let mut v128: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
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
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v191: R<2>;
	let mut v207: u32;
	let mut v208: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v211: bool;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v223: u32;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: bool;
	let mut v251: u32;
	let mut v252: bool;
	let mut v255: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: u32;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v271: u32;
	let mut v273: u32;
	let mut v279: u32;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v295: R<2>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v303: u32;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v328: R<2>;
	let mut v329: u32;
	let mut v330: R<2>;
	let mut v777: u32;
	let mut v778: R<4>;
	let mut v780: R<4>;
	let mut v313: u32;
	let mut v315: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v331: bool;
	let mut v784: R<2>;
	let mut v785: u32;
	let mut v786: R<2>;
	let mut v318: u32;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v333: R<2>;
	let mut v787: bool;
	let mut v938: R<2>;
	let mut v939: u32;
	let mut v940: R<2>;
	let mut v346: u32;
	let mut v352: u32;
	let mut v353: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v789: R<2>;
	let mut v941: bool;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v803: u32;
	let mut v804: bool;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: bool;
	let mut v943: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v421: bool;
	let mut v807: u32;
	let mut v814: u32;
	let mut v817: R<2>;
	let mut v820: R<2>;
	let mut v841: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v844: u32;
	let mut v848: R<4>;
	let mut v951: u32;
	let mut v952: bool;
	let mut v367: u32;
	let mut v373: u32;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v852: R<2>;
	let mut v853: u32;
	let mut v854: R<2>;
	let mut v855: R<4>;
	let mut v960: R<2>;
	let mut v956: bool;
	let mut v958: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: u32;
	let mut v431: u32;
	let mut v432: u32;
	let mut v446: R<2>;
	let mut v447: u32;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v825: u32;
	let mut v827: R<2>;
	let mut v830: R<2>;
	let mut v856: bool;
	let mut v928: u32;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v992: u32;
	let mut v993: R<4>;
	let mut v995: R<4>;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v397: R<2>;
	let mut v450: bool;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v968: u32;
	let mut v974: u64;
	let mut v978: R<2>;
	let mut v981: R<2>;
	let mut v999: R<2>;
	let mut v1000: u32;
	let mut v1001: R<2>;
	let mut v401: u64;
	let mut v402: u64;
	let mut v406: u32;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v834: u32;
	let mut v864: u32;
	let mut v865: bool;
	let mut v982: R<2>;
	let mut v983: bool;
	let mut v1002: bool;
	let mut v1115: u64;
	let mut v1116: u64;
	let mut v412: R<2>;
	let mut v414: u32;
	let mut v462: u32;
	let mut v464: u32;
	let mut v469: u32;
	let mut v473: u32;
	let mut v476: R<2>;
	let mut v477: u32;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v454: bool;
	let mut v881: R<2>;
	let mut v869: u32;
	let mut v876: u32;
	let mut v879: R<2>;
	let mut v985: u32;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1004: R<2>;
	let mut v480: bool;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v1018: u32;
	let mut v1019: bool;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v564: R<2>;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v886: u32;
	let mut v888: R<2>;
	let mut v891: R<2>;
	let mut v1022: bool;
	let mut v1024: R<2>;
	let mut v1027: R<2>;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1044: u32;
	let mut v1045: u32;
	let mut v1049: R<4>;
	let mut v493: u32;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v1053: R<2>;
	let mut v1054: u32;
	let mut v1055: R<2>;
	let mut v1056: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v498: bool;
	let mut v554: u32;
	let mut v575: u64;
	let mut v576: bool;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v911: R<2>;
	let mut v912: R<4>;
	let mut v1035: u32;
	let mut v1057: bool;
	let mut v1107: u32;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v580: R<2>;
	let mut v916: u32;
	let mut v918: R<2>;
	let mut v919: u32;
	let mut v922: R<4>;
	let mut v913: R<2>;
	let mut v914: bool;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: bool;
	let mut v551: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v517: u32;
	let mut v583: u32;
	let mut v584: u64;
	let mut v587: R<2>;
	let mut v588: u32;
	let mut v925: u32;
	let mut v1065: u32;
	let mut v1066: bool;
	let mut v522: u32;
	let mut v525: u32;
	let mut v589: bool;
	let mut v1073: R<2>;
	let mut v1070: bool;
	let mut v1071: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: bool;
	let mut v529: bool;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v615: R<2>;
	let mut v616: u32;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v1081: u32;
	let mut v1087: u64;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1094: R<2>;
	let mut v1096: R<4>;
	let mut v1099: R<2>;
	let mut v1100: R<4>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v612: u32;
	let mut v619: bool;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v537: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v1104: u32;
	let mut v628: u32;
	let mut v630: u32;
	let mut v635: u32;
	let mut v639: u32;
	let mut v642: R<2>;
	let mut v643: u32;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v659: u32;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v664: bool;
	let mut v768: u32;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v765: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v677: R<2>;
	let mut v682: u32;
	let mut v683: u64;
	let mut v685: u32;
	let mut v690: u32;
	let mut v693: u32;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v704: R<2>;
	let mut v706: R<4>;
	let mut v709: R<2>;
	let mut v713: R<2>;
	let mut v717: R<2>;
	let mut v719: R<4>;
	let mut v736: R<2>;
	let mut v737: u32;
	let mut v738: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v753: u32;
	let mut v754: R<2>;
	let mut v758: R<2>;
	let mut v759: bool;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v762: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(49152);
	ifda0216f638d56dc(cx, fp.wrapping_add(32256), v25, v87.wrapping_sub(v88));
	v91 = fla((fp as u64).wrapping_add(7936), 176);
	v92 = (l64(v91)[first(&v25) & 7] as u64);
	core::ptr::copy((v92 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = ic2c17aa8155b9af3(cx, fp.wrapping_add(32256), v25, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = ib9bd12cf59c960a7(cx, fp.wrapping_add(32256), v25, v94);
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
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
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
					v150 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v149);
					v152 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v152);
					v155 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v155);
					v158 = (((v102.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v159 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v158);
					v161 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v162 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v161);
					v164 = (((v102.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v165 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v164);
					v166 = (((v105 as u64)) as *const u32).read_unaligned();
					v168 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = v102.wrapping_add(56u64);
					v172 = (((v171 as u64)) as *const u32).read_unaligned();
					v173 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v172);
					v174 = v102.wrapping_add(60u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v175);
					v178 = (((v102.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v179 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v178);
					v180 = (fp as u64).wrapping_add(22528);
					v181 = (fp as u64).wrapping_add(35840);
					ide45e8533183d9fb(cx, fp.wrapping_add(32256), v144, v102, v173, v176, 5u32, v168, 2u32, v179, v180.wrapping_sub(v181));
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
										v207 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v203, v150, v159, v162, v187, v166, v168);
										v208 = (v207 != 4294967295u32);
										if v208 {
											v211 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v203, v150, v159, v162, v187, v166);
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
							v193 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v192);
							v195 = (((v193.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v196 = cgt_r(v191, splat(0u32 as u32));
							v197 = v196;
							v198 = and_r(v144, v197);
							v199 = any(&v198);
							if v199 {
								v230 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v195 as u32), v191))), R([vdupq_n_u32(0); 2])))[first(&v198) & 7] as u64);
								v231 = ide5e70a0c2d208a8(cx, fp.wrapping_add(32256), v198, v113, 14u32, v230);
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
								v244 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v240, v87, v243);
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
														v301 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v285, v87, v300);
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
																		ie8321b0922d21666(cx, fp.wrapping_add(41472), v393, v389, v388, v401.wrapping_sub(v402));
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
																	v462 = ibc459ec72006b28a(cx, fp.wrapping_add(32256), v458, v150, v447);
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
																						v493 = i24ba5c77d6424ea6(cx, fp.wrapping_add(32256), v489, v150, v159, v168, v447, v477);
																						if ((v493 == 0u32)) {
																							(v503, v504) = (v478, v479);
																							break 'b189;
																						} else {
																							v498 = i8fe09affda309c4b(cx, fp.wrapping_add(32256), v489, v150, v159, v168, v447, v477, v493);
																							if ((!v498)) {
																								(v503, v504) = (v478, v479);
																								break 'b189;
																							} else {
																								if v490 {
																									'b218: {
																										v514 = (((v102.wrapping_add((((5u32.wrapping_add(((v493.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v515 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v489, v87, v514);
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
																	{ let mut b = bits(&v559); if b != 0 { let a = [(v244.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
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
																v575 = (l64(cat_w(v453, R([vdupq_n_u32(0); 2])))[first(&v571) & 7] as u64);
																v576 = ide5e70a0c2d208a8(cx, fp.wrapping_add(32256), v571, v113, 15u32, v575);
																if ((!v576)) {
																	v580 = orr_r(v570, v571);
																	v262 = v580;
																	break 'b35;
																} else {
																	if v572 {
																		v583 = (((v174 as u64)) as *const u32).read_unaligned();
																		v584 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v571, v87, v583);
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
																			(((v584.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v571)] as u32));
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
																							v628 = ibc459ec72006b28a(cx, fp.wrapping_add(32256), v624, v150, v616);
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
																												v659 = i24ba5c77d6424ea6(cx, fp.wrapping_add(32256), v655, v150, v159, v168, v616, v643);
																												if ((v659 == 0u32)) {
																													(v669, v670) = (v644, v645);
																													break 'b256;
																												} else {
																													v664 = i8fe09affda309c4b(cx, fp.wrapping_add(32256), v655, v150, v159, v168, v616, v643, v659);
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
																																v683 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v655, v87, v682);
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
																																{ let i = words2(v700); stj_u32(v699, splat(v675 as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v704 = add_r(v677, splat(4u32 as u32));
																																v706 = add64(splat64(v584 as u64), cat_w(v704, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v704); stj_u32(v699, splat(v674.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v709 = add_r(v677, splat(8u32 as u32));
																																{ let i = words2(v709); stj_u32(v699, v696, |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v713 = add_r(v677, splat(12u32 as u32));
																																{ let i = words2(v713); stj_u32(v699, v645, |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v717 = add_r(v677, splat(16u32 as u32));
																																v719 = add64(splat64(v584 as u64), cat_w(v717, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v717); stj_u32(v699, add_r(v645, mul_r(splat(4u32 as u32), v696)), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																																				{ let i = words2(v754); stj_u32(v749, splat(0u32 as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																					(((v244.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v571)] as u32));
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
																v803 = i73acdf59b18cdf43(cx, fp.wrapping_add(32256), v799, v87, v150, v153, v156, v159, v180, v162, v165, v785, v166, v168);
																v804 = (v803 != 4294967295u32);
																if v804 {
																	v807 = i4baba3bf9fe63f83(cx, fp.wrapping_add(34304), v799, v150, v159, v162, v785, v166);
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
																	v825 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v822, v165, v803);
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
															v842 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v794, v87, v841);
															v843 = (words2(v789)[first(&v794) & 7] as u32);
															v844 = i2e1f70c4a9369532(cx, fp.wrapping_add(32256), v794, v842, v843);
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
																		v864 = i73acdf59b18cdf43(cx, fp.wrapping_add(32256), v860, v87, v150, v153, v156, v159, v180, v162, v165, v853, v166, v168);
																		v865 = (v864 == 4294967295u32);
																		if v865 {
																			v881 = splat(if v865 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v869 = i4baba3bf9fe63f83(cx, fp.wrapping_add(34304), v860, v150, v159, v162, v853, v166);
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
																			v886 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v883, v165, v864);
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
																			(((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v864).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v854)[last(&v895)] as u32));
																			v906 = cne_r(v854, splat(268435455u32 as u32));
																			v907 = and_r(v895, v906);
																			v908 = any(&v907);
																			if v908 {
																				v916 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v907, v165, v864);
																				v918 = bsl_r(v907, add_r(v854, splat(v916 as u32)), v854);
																				v919 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v907, v165, v864);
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
														v951 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v947, v150, v159, v162, v939, v166, v168);
														v952 = (v951 == 4294967295u32);
														if v952 {
															v960 = splat(if v952 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v956 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v947, v150, v159, v162, v939, v166);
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
															(((v974 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v940))[last(&v964)] as u32));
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
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v943)[last(&v263)] as u32));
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
																			v1018 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v1014, v150, v159, v162, v1000, v166, v168);
																			v1019 = (v1018 == v992);
																			if v1019 {
																				v1022 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v1014, v150, v159, v162, v1000, v166);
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
																		v1043 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v1009, v87, v1042);
																		v1044 = (words2(v1004)[first(&v1009) & 7] as u32);
																		v1045 = i2e1f70c4a9369532(cx, fp.wrapping_add(32256), v1009, v1043, v1044);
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
																					v1065 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v1061, v150, v159, v162, v1054, v166, v168);
																					v1066 = (v1065 != v992);
																					if v1066 {
																						v1073 = splat(if v1066 { u32::MAX } else { 0 });
																						break 'b221;
																					} else {
																						v1070 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v1061, v150, v159, v162, v1054, v166);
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
																						(((v1087 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1055))[last(&v1077)] as u32));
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

/// `packed_perm`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iae2311b8dbec5526(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iae5209cdf4b927cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iaefdede4072b1581(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v12: R<2>;
	let mut v41: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v147: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v179: R<4>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v279: R<2>;
	let mut v280: u32;
	let mut v281: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<4>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v282: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v288: bool;
	let mut v284: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v301: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v536: bool;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v319: R<4>;
	let mut v323: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v334: R<4>;
	let mut v335: u64;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v342: u64;
	let mut v343: u64;
	let mut v347: u64;
	let mut v348: u64;
	let mut v369: R<4>;
	let mut v371: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v385: R<2>;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v381: R<2>;
	let mut v353: R<4>;
	let mut v355: R<4>;
	let mut v357: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v388: bool;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v520: u32;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v420: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: u32;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v428: R<2>;
	let mut v445: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v452: R<4>;
	let mut v454: u64;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v464: u32;
	let mut v469: R<2>;
	let mut v475: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v480: R<2>;
	let mut v481: u32;
	let mut v482: R<4>;
	let mut v517: u32;
	let mut v483: bool;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v485: R<4>;
	let mut v506: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v486: R<4>;
	let mut v493: R<2>;
	let mut v497: R<2>;
	let mut v514: u32;
	'b3: {
		v12 = k;
		v41 = 0u64;
		v52 = fla((fp as u64).wrapping_add(512), 80);
		v53 = (l64(a0)[first(&v12) & 7] as u64);
		v55 = eq64(a0, splat64(v53 as u64));
		v56 = bic_r(v12, v55);
		v57 = any(&v56);
		if v57 {
			v59 = (fp as u64).wrapping_add(512);
			v60 = (fp as u64).wrapping_add(17920);
			ifc1d43d8dda39799(cx, fp.wrapping_add(9216), v12, a0, a1, v59.wrapping_sub(v60));
			break 'b3;
		} else {
			v64 = (fp as u64).wrapping_add(512);
			v65 = (fp as u64).wrapping_add(17920);
			ic4e8e1a5f2f5117e(cx, fp.wrapping_add(9216), v12, v53, a1, v64.wrapping_sub(v65));
			break 'b3;
		}
	}
	v70 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v72 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v74 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v76 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v78 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v80 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v82 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v84 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v86 = cne_r(ld_u8(((fp as u64).wrapping_add(512).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
	sta_u32(add64(a0, splat64(312u64 as u64)), v12, a1);
	sta_u32(add64(a0, splat64(316u64 as u64)), v12, v82);
	v93 = add64(a0, splat64(328u64 as u64));
	sta_u32(v93, v12, v78);
	v95 = add64(a0, splat64(332u64 as u64));
	sta_u32(v95, v12, v80);
	v97 = add64(a0, splat64(320u64 as u64));
	sta_u32(v97, v12, splat(2u32 as u32));
	v99 = ceq_r(v80, v78);
	v100 = v99;
	v101 = bic_r(v12, v100);
	v102 = add64(a0, splat64(304u64 as u64));
	v103 = lda_u32(v102, v101);
	v104 = ceq_r(v103, splat(0u32 as u32));
	v105 = v104;
	v106 = and_r(v101, v105);
	v108 = lda_u32(add64(a0, splat64(352u64 as u64)), v106);
	v112 = orr_r(v99, and_r(v104, ceq_r(v108, splat(4294967295u32 as u32))));
	v113 = and_r(v12, v112);
	v114 = bic_r(v12, v113);
	v115 = any(&v114);
	if v115 {
		'b10: {
			v117 = v86;
			v118 = and_r(v114, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(v102, v118);
				v124 = ceq_r(v122, splat(0u32 as u32));
				v125 = and_r(v118, v124);
				v126 = orr_r(v113, v125);
				v127 = bic_r(v118, v126);
				v128 = any(&v127);
				if v128 {
					'b15: {
						v135 = add64(a0, splat64(280u64 as u64));
						v136 = lda_u64(v135, v127);
						v141 = clt_r(and_r((lo::<2, 4>(shr64(v136, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v142 = and_r(v127, v141);
						v143 = bic_r(v127, v141);
						v144 = any(&v142);
						if v144 {
							v147 = lda_u64(v135, v142);
							v155 = lda_u64_o(add64(v70, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v142);
							v158 = v155;
							break 'b15;
						} else {
							v158 = splat64(v41 as u64);
							break 'b15;
						}
					}
					v159 = bsl_w(v143, splat64(0u64 as u64), v158);
					v161 = eq64(v159, splat64(0u64 as u64));
					v162 = and_r(v127, v161);
					v163 = orr_r(v126, v162);
					v164 = bic_r(v127, v163);
					v165 = any(&v164);
					if v165 {
						v168 = lda_u32_o(add64(v70, splat64(632u64 as u64)), v164);
						sta_u32(v97, v164, splat(3u32 as u32));
						v170 = add64(a0, splat64(344u64 as u64));
						sta_u64(v170, v164, mul64(shr64(add64(add64(v159, mul64(splat64(4u64 as u64), add64(cat_w(v168, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v179 = ie8f48420da6e021b(cx, fp.wrapping_add(9216), v164, a0, 0u32);
						v190 = lda_u32_o(add64(v70, add64(v159, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v179, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v168)), R([vdupq_n_u32(0); 2])))), v164);
						sta_u32(v93, v164, v190);
						sta_u32(v95, v164, splat(0u32 as u32));
						v193 = orr_r(v163, v164);
						v131 = v193;
						break 'b10;
					} else {
						v131 = v163;
						break 'b10;
					}
				} else {
					v131 = v126;
					break 'b10;
				}
			} else {
				v131 = v113;
				break 'b10;
			}
		}
		v132 = bic_r(v114, v131);
		v133 = any(&v132);
		if v133 {
			'b20: {
				v196 = lda_u32(v102, v132);
				v197 = cne_r(v196, splat(0u32 as u32));
				v198 = v197;
				v199 = and_r(v132, v198);
				v200 = any(&v199);
				if v200 {
					v203 = i32dacdd164abb740(cx, fp.wrapping_add(9216), v199, a0, a1);
					v205 = bsl_r(v199, ceq_r(v203, R([vdupq_n_u32(0); 2])), v197);
					v208 = v205;
					break 'b20;
				} else {
					v208 = v197;
					break 'b20;
				}
			}
			'b23: {
				v209 = v208;
				v210 = and_r(v132, v209);
				v211 = any(&v210);
				if v211 {
					v213 = lda_u32(v93, v210);
					sta_u32(v95, v210, v213);
					v215 = orr_r(v131, v210);
					v218 = v215;
					break 'b23;
				} else {
					v218 = v131;
					break 'b23;
				}
			}
			v219 = bic_r(v132, v218);
			v220 = any(&v219);
			if v220 {
				v222 = i23a5c47219ec30a4(cx, fp.wrapping_add(9216), v219, a0, v52);
				v223 = v222;
				v224 = and_r(v219, v223);
				v225 = orr_r(v218, v224);
				v226 = bic_r(v219, v225);
				v227 = any(&v226);
				if v227 {
					v230 = lda_u32(v102, v226);
					v232 = ceq_r(v230, splat(0u32 as u32));
					v233 = and_r(v226, v232);
					v234 = orr_r(v225, v233);
					v235 = bic_r(v226, v234);
					v236 = any(&v235);
					if v236 {
						(v241, v242) = (v235, splat(0u32 as u32));
						'l30: loop {
							'b35: {
								v243 = any(&v241);
								if v243 {
									'b36: {
										v245 = lda_u32(v102, v241);
										v246 = clt_r(v242, v245);
										v248 = and_r(v246, clt_r(v242, v84));
										v249 = v248;
										v250 = and_r(v241, v249);
										v251 = any(&v250);
										if v251 {
											v256 = lda_u8(add64(v72, cat_w(v242, R([vdupq_n_u32(0); 2]))), v250);
											v257 = v256;
											v259 = lda_u64(add64(a0, splat64(280u64 as u64)), v250);
											v266 = bsl_r(v250, ceq_r(v257, and_r((lo::<2, 4>(shrv64(v259, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v242), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v248);
											v269 = v266;
											break 'b36;
										} else {
											v269 = v248;
											break 'b36;
										}
									}
									v270 = v269;
									v271 = and_r(v241, v270);
									v272 = any(&v271);
									if v272 {
										v275 = bsl_r(v271, add_r(v242, splat(1u32 as u32)), v242);
										v276 = bic_r(v271, v234);
										(v241, v242) = (v276, v275);
										continue 'l30;
									} else {
										(v279, v280, v281) = (v235, 0u32, v234);
										break 'b35;
									}
								} else {
									(v279, v280, v281) = (v235, 0u32, v234);
									break 'b35;
								}
							}
							'l35: loop {
								'b43: {
									v282 = any(&v279);
									if v282 {
										'b44: {
											v288 = (v280 < 2u32);
											if v288 {
												v291 = lda_u32(v102, v279);
												v293 = bsl_r(v279, clt_r(v242, v291), splat(if v288 { u32::MAX } else { 0 }));
												v296 = v293;
												break 'b44;
											} else {
												v296 = splat(if v288 { u32::MAX } else { 0 });
												break 'b44;
											}
										}
										v297 = v296;
										v298 = and_r(v279, v297);
										v299 = any(&v298);
										if v299 {
											'b54: {
												v301 = (v280 == 1u32);
												if v301 {
													v304 = lda_u32(v102, v298);
													v306 = bsl_r(v298, ceq_r(v304, splat(1u32 as u32)), splat(if v301 { u32::MAX } else { 0 }));
													v309 = v306;
													break 'b54;
												} else {
													v309 = splat(if v301 { u32::MAX } else { 0 });
													break 'b54;
												}
											}
											'b64: {
												v311 = and_r(v309, ne64(v74, splat64(0u64 as u64)));
												v314 = and_r(v311, cne_r(v76, splat(2u32 as u32)));
												v315 = and_r(v298, v314);
												v316 = any(&v315);
												if v316 {
													v319 = lda_u64(add64(a0, splat64(280u64 as u64)), v315);
													v323 = i9d4f360786739392(cx, fp.wrapping_add(9216), v315, v74, and_r((lo::<2, 4>(shr64(v319, (0u64 as u32) % 64))), splat(15u32 as u32)));
													v325 = ne64(v323, splat64(0u64 as u64));
													v326 = and_r(v315, v325);
													v327 = any(&v326);
													if v327 {
														'b69: {
															v334 = ie8f48420da6e021b(cx, fp.wrapping_add(9216), v326, a0, 0u32);
															v335 = (l64(v323)[first(&v326) & 7] as u64);
															v337 = eq64(v323, splat64(v335 as u64));
															v338 = bic_r(v326, v337);
															v339 = any(&v338);
															if v339 {
																v342 = (fp as u64).wrapping_add(6400);
																v343 = (fp as u64).wrapping_add(10752);
																i1a7dfad2576fe502(cx, fp.wrapping_add(9216), v326, v323, v334, v342.wrapping_sub(v343));
																break 'b69;
															} else {
																v347 = (fp as u64).wrapping_add(6400);
																v348 = (fp as u64).wrapping_add(10752);
																i82f4adc00b831eb2(cx, fp.wrapping_add(9216), v326, v335, v334, v347.wrapping_sub(v348));
																break 'b69;
															}
														}
														sta_u32(v97, v326, splat(5u32 as u32));
														v353 = add64(a0, splat64(340u64 as u64));
														v355 = add64(v323, splat64(136u64 as u64));
														v357 = sub64(v355, v74);
														sta_u32(v353, v326, (lo::<2, 4>(({ let w0 = l64(v357); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))));
														v361 = fla((fp as u64).wrapping_add(6400), 8);
														v362 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
														sta_u32(v93, v326, v362);
														v364 = fla((fp as u64).wrapping_add(6404), 8);
														v365 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
														sta_u32(v95, v326, v365);
														v367 = orr_r(v281, v326);
														v330 = v367;
														break 'b64;
													} else {
														v330 = v281;
														break 'b64;
													}
												} else {
													v330 = v281;
													break 'b64;
												}
											}
											'b71: {
												v331 = bic_r(v298, v330);
												v332 = any(&v331);
												if v332 {
													v369 = fla((fp as u64).wrapping_add(9216), 80);
													cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v331, 80);
													v371 = fla((fp as u64).wrapping_add(9280), 80);
													v372 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v373 = v372;
													v374 = bic_r(v331, v373);
													v375 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v377 = lda_u32(add64(v375, splat64(36u64 as u64)), v374);
													v378 = bsl_r(v374, v377, splat(0u32 as u32));
													(v385, v386, v387) = (v331, 0u32, v330);
													'l70: loop {
														v388 = any(&v385);
														if v388 {
															v391 = clt_r(splat(v386 as u32), v378);
															v392 = and_r(v385, v391);
															v393 = any(&v392);
															if v393 {
																'b80: {
																	v396 = ib737ef52a56dbd2f(cx, fp.wrapping_add(9216), v392, v52, v386);
																	v398 = lda_u32(add64(v396, splat64(0u64 as u64)), v392);
																	v400 = lda_u32(add64(v396, splat64(4u64 as u64)), v392);
																	v401 = (v280 == 0u32);
																	if v401 {
																		v404 = ceq_r(v400, splat(2u32 as u32));
																		v405 = v404;
																		v406 = and_r(v392, v405);
																		v407 = lda_u32(v102, v406);
																		v410 = and_r(and_r(v404, cge_r(v398, v407)), splat(1));
																		v420 = v410;
																		break 'b80;
																	} else {
																		v412 = ceq_r(v400, splat(0u32 as u32));
																		v413 = v412;
																		v414 = and_r(v392, v413);
																		v415 = lda_u32(v102, v414);
																		v418 = and_r(and_r(v412, ceq_r(v398, v415)), splat(1));
																		v420 = v418;
																		break 'b80;
																	}
																}
																v421 = cne_r(v420, R([vdupq_n_u32(0); 2]));
																(v423, v424, v425) = (v392, 0u32, v421);
																'l81: loop {
																	'b86: {
																		v426 = any(&v423);
																		if v426 {
																			v437 = lda_u32(v102, v423);
																			v440 = and_r(clt_r(splat(v424 as u32), v437), v425);
																			v441 = and_r(v423, v440);
																			v442 = any(&v441);
																			if v442 {
																				v445 = add64(v396, splat64(8u64 as u64));
																				v449 = lda_u16(add64(v445, splat64(((2u32.wrapping_mul(v424) as u64)) as u64)), v441);
																				v450 = v449;
																				v452 = lda_u64(add64(a0, splat64(280u64 as u64)), v441);
																				v454 = (4u32.wrapping_mul(v424) as u64);
																				v459 = bsl_r(v441, ceq_r(v450, and_r((lo::<2, 4>(shr64(v452, (v454 as u32) % 64))), splat(15u32 as u32))), v425);
																				v460 = bic_r(v441, v387);
																				v461 = any(&v460);
																				if v461 {
																					v464 = v424.wrapping_add(1u32);
																					(v423, v424, v425) = (v460, v464, v459);
																					continue 'l81;
																				} else {
																					v428 = v459;
																					break 'b86;
																				}
																			} else {
																				v428 = v425;
																				break 'b86;
																			}
																		} else {
																			v428 = v425;
																			break 'b86;
																		}
																	}
																	'b93: {
																		v429 = bic_r(v392, v387);
																		v431 = ceq_r(v428, R([vdupq_n_u32(0); 2]));
																		v432 = and_r(v429, v431);
																		v433 = bic_r(v429, v432);
																		v434 = bic_r(v433, v387);
																		v435 = any(&v434);
																		if v435 {
																			if v401 {
																				sta_u32(v97, v434, splat(4u32 as u32));
																				i003186cce639c9f8(cx, fp.wrapping_add(9216), v434, a0, v396);
																				v475 = orr_r(v387, v434);
																				v469 = v475;
																				break 'b93;
																			} else {
																				if v435 {
																					(v480, v481, v482) = (v434, 0u32, splat64(2611923443488327891u64 as u64));
																					'l98: loop {
																						'b103: {
																							v483 = any(&v480);
																							if v483 {
																								v499 = lda_u32(v102, v480);
																								v501 = clt_r(splat(v481 as u32), v499);
																								v502 = and_r(v480, v501);
																								v503 = any(&v502);
																								if v503 {
																									v506 = ie8f48420da6e021b(cx, fp.wrapping_add(9216), v502, a0, v481);
																									v508 = i72aa3ab776aae9a9(cx, fp.wrapping_add(9216), v502, v70, 0u32, v482, v506);
																									v509 = bsl_w(v502, v508, v482);
																									v510 = bic_r(v502, v387);
																									v511 = any(&v510);
																									if v511 {
																										v514 = v481.wrapping_add(1u32);
																										(v480, v481, v482) = (v510, v514, v509);
																										continue 'l98;
																									} else {
																										v485 = v509;
																										break 'b103;
																									}
																								} else {
																									v485 = v482;
																									break 'b103;
																								}
																							} else {
																								v485 = v482;
																								break 'b103;
																							}
																						}
																						v486 = iddf22e2f1a6a545b(cx, fp.wrapping_add(9216), v434, v70, 0u32, v386, v485);
																						sta_u32(v97, v434, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v434, splat(v386 as u32));
																						sta_u32(v93, v434, (lo::<2, 4>(shr64(v486, (32u64 as u32) % 64))));
																						v493 = lda_u32(v93, v434);
																						sta_u32(v95, v434, add_r(v493, (lo::<2, 4>(v486))));
																						v497 = orr_r(v387, v434);
																						v469 = v497;
																						break 'b93;
																					}
																				} else {
																					v469 = v387;
																					break 'b93;
																				}
																			}
																		} else {
																			v469 = v387;
																			break 'b93;
																		}
																	}
																	v470 = bic_r(v392, v469);
																	v471 = any(&v470);
																	if v471 {
																		v517 = v386.wrapping_add(1u32);
																		(v385, v386, v387) = (v470, v517, v469);
																		continue 'l70;
																	} else {
																		v381 = v469;
																		break 'b71;
																	}
																}
															} else {
																v381 = v387;
																break 'b71;
															}
														} else {
															v381 = v387;
															break 'b71;
														}
													}
												} else {
													v381 = v330;
													break 'b71;
												}
											}
											v382 = bic_r(v298, v381);
											v383 = any(&v382);
											if v383 {
												v520 = v280.wrapping_add(1u32);
												(v279, v280, v281) = (v382, v520, v381);
												continue 'l35;
											} else {
												v284 = v381;
												break 'b43;
											}
										} else {
											v284 = v281;
											break 'b43;
										}
									} else {
										v284 = v281;
										break 'b43;
									}
								}
								v285 = bic_r(v235, v284);
								v286 = any(&v285);
								if v286 {
									v524 = ceq_r(v242, splat(0u32 as u32));
									v525 = and_r(v285, v524);
									v526 = orr_r(v284, v525);
									v527 = bic_r(v285, v526);
									v528 = any(&v527);
									if v528 {
										(v533, v534, v535) = (v527, v78, v80);
										'l53: loop {
											'b61: {
												v536 = any(&v533);
												if v536 {
													v544 = clt_r(v534, v535);
													v545 = and_r(v533, v544);
													v546 = any(&v545);
													if v546 {
														v550 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v534, v535).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
														v551 = i099f947399f4afad(cx, fp.wrapping_add(9216), v545, a0, v52, v550, v242);
														v553 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v551.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
														v554 = and_r(v545, v553);
														v555 = bic_r(v545, v553);
														v557 = bsl_r(v554, add_r(v550, splat(1u32 as u32)), v534);
														v558 = bsl_r(v555, v550, v535);
														v559 = bic_r(v545, v526);
														(v533, v534, v535) = (v559, v557, v558);
														continue 'l53;
													} else {
														break 'b61;
													}
												} else {
													break 'b61;
												}
											}
											sta_u32(v97, v527, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v527, v242);
											sta_u32(v93, v527, v534);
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
					} else {
						return ;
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
	} else {
		return ;
	}
}

/// `square_map_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iaf397c46d3486564(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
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
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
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
			if v59 {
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
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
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
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v144 = (v143 as u32);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v149);
						if v59 {
							v152 = v79.wrapping_add(1u32);
							if v59 {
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

