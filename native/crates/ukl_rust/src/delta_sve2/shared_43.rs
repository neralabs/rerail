//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7eb42f0e8f0ae2bb(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v25: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: bool;
	let mut v122: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v127: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v192: R<2>;
	let mut v208: u32;
	let mut v209: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v212: bool;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v231: u64;
	let mut v232: bool;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v224: u32;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: bool;
	let mut v252: u32;
	let mut v253: bool;
	let mut v256: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v268: u32;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v272: u32;
	let mut v274: u32;
	let mut v280: u32;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v296: R<2>;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v329: R<2>;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v778: u32;
	let mut v779: R<4>;
	let mut v781: R<4>;
	let mut v314: u32;
	let mut v316: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v332: bool;
	let mut v785: R<2>;
	let mut v786: u32;
	let mut v787: R<2>;
	let mut v319: u32;
	let mut v340: u32;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v334: R<2>;
	let mut v788: bool;
	let mut v939: R<2>;
	let mut v940: u32;
	let mut v941: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: bool;
	let mut v790: R<2>;
	let mut v942: bool;
	let mut v359: R<2>;
	let mut v362: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v804: u32;
	let mut v805: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v944: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v422: bool;
	let mut v808: u32;
	let mut v815: u32;
	let mut v818: R<2>;
	let mut v821: R<2>;
	let mut v842: u32;
	let mut v843: u64;
	let mut v844: u32;
	let mut v845: u32;
	let mut v849: R<4>;
	let mut v952: u32;
	let mut v953: bool;
	let mut v368: u32;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v853: R<2>;
	let mut v854: u32;
	let mut v855: R<2>;
	let mut v856: R<4>;
	let mut v961: R<2>;
	let mut v957: bool;
	let mut v959: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: u32;
	let mut v432: u32;
	let mut v433: u32;
	let mut v447: R<2>;
	let mut v448: u32;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v826: u32;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v857: bool;
	let mut v929: u32;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: bool;
	let mut v993: u32;
	let mut v994: R<4>;
	let mut v996: R<4>;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v398: R<2>;
	let mut v451: bool;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v969: u32;
	let mut v975: u64;
	let mut v979: R<2>;
	let mut v982: R<2>;
	let mut v1000: R<2>;
	let mut v1001: u32;
	let mut v1002: R<2>;
	let mut v402: u64;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v835: u32;
	let mut v865: u32;
	let mut v866: bool;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v1003: bool;
	let mut v1116: u64;
	let mut v1117: u64;
	let mut v413: R<2>;
	let mut v415: u32;
	let mut v463: u32;
	let mut v465: u32;
	let mut v470: u32;
	let mut v474: u32;
	let mut v477: R<2>;
	let mut v478: u32;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v455: bool;
	let mut v882: R<2>;
	let mut v870: u32;
	let mut v877: u32;
	let mut v880: R<2>;
	let mut v986: u32;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v1005: R<2>;
	let mut v481: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v1019: u32;
	let mut v1020: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v887: u32;
	let mut v889: R<2>;
	let mut v892: R<2>;
	let mut v1023: bool;
	let mut v1025: R<2>;
	let mut v1028: R<2>;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1045: u32;
	let mut v1046: u32;
	let mut v1050: R<4>;
	let mut v494: u32;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: bool;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: bool;
	let mut v1054: R<2>;
	let mut v1055: u32;
	let mut v1056: R<2>;
	let mut v1057: R<4>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v499: bool;
	let mut v555: u32;
	let mut v576: u64;
	let mut v577: bool;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: bool;
	let mut v912: R<2>;
	let mut v913: R<4>;
	let mut v1036: u32;
	let mut v1058: bool;
	let mut v1108: u32;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v581: R<2>;
	let mut v917: u32;
	let mut v919: R<2>;
	let mut v920: u32;
	let mut v923: R<4>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: bool;
	let mut v552: u32;
	let mut v515: u32;
	let mut v516: u64;
	let mut v518: u32;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: R<2>;
	let mut v589: u32;
	let mut v926: u32;
	let mut v1066: u32;
	let mut v1067: bool;
	let mut v523: u32;
	let mut v526: u32;
	let mut v590: bool;
	let mut v1074: R<2>;
	let mut v1071: bool;
	let mut v1072: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: R<2>;
	let mut v1079: bool;
	let mut v530: bool;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v616: R<2>;
	let mut v617: u32;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v1082: u32;
	let mut v1088: u64;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1095: R<2>;
	let mut v1097: R<4>;
	let mut v1100: R<2>;
	let mut v1101: R<4>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v613: u32;
	let mut v620: bool;
	let mut v1102: R<2>;
	let mut v1103: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v538: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: bool;
	let mut v1105: u32;
	let mut v629: u32;
	let mut v631: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v643: R<2>;
	let mut v644: u32;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v660: u32;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v665: bool;
	let mut v769: u32;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v766: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v678: R<2>;
	let mut v683: u32;
	let mut v684: u64;
	let mut v686: u32;
	let mut v691: u32;
	let mut v694: u32;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v705: R<2>;
	let mut v707: R<4>;
	let mut v710: R<2>;
	let mut v714: R<2>;
	let mut v718: R<2>;
	let mut v720: R<4>;
	let mut v737: R<2>;
	let mut v738: u32;
	let mut v739: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v754: u32;
	let mut v755: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v744: R<2>;
	let mut v746: R<2>;
	let mut v763: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(32256), v25);
	v90 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ia215259217eebe44(cx, fp.wrapping_add(32256), v25, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v97 = i6506bd37c82c5674(cx, fp.wrapping_add(32256), v25, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v113 = v112.wrapping_add(360u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = (v114 != 0u32);
			if v115 {
				v122 = v115;
				break 'b5;
			} else {
				v119 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v120 = (v119 != 0u32);
				v122 = v120;
				break 'b5;
			}
		}
		if v122 {
			return ;
		} else {
			v127 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v132 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v134 = cge_r(v127, splat(v132 as u32));
			v135 = and_r(v25, v134);
			v136 = bic_r(v25, v135);
			v137 = any(&v136);
			if v137 {
				v140 = cne_r(v127, splat(0u32 as u32));
				v141 = and_r(v136, v140);
				v142 = orr_r(v135, v141);
				v143 = bic_r(v136, v142);
				v144 = any(&v143);
				if v144 {
					v148 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v149 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v148);
					v151 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v151);
					v154 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v154);
					v157 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v158 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v157);
					v160 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v161 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v160);
					v163 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v164 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v163);
					v165 = (((v104 as u64)) as *const u32).read_unaligned();
					v167 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = (((v161.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = (fp as u64).wrapping_add(22528);
					v171 = v101.wrapping_add(56u64);
					v172 = (((v171 as u64)) as *const u32).read_unaligned();
					v173 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v172);
					v174 = v101.wrapping_add(60u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v175);
					v178 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v179 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v178);
					v180 = (fp as u64).wrapping_add(24320);
					i2eaf1d84988a9335(cx, fp.wrapping_add(32256), v143, v101, v173, v176, 5u32, v167, 2u32, v179);
					v182 = (fp as u64).wrapping_add(35840);
					core::ptr::copy((v182 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
					core::ptr::copy((v180 as u64) as *const u8, (v170 as u64) as *mut u8, 56);
					(v187, v188, v189) = (v143, 0u32, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v190 = any(&v187);
							if v190 {
								v203 = splat(if ((v188 < v169)) { u32::MAX } else { 0 });
								v204 = and_r(v187, v203);
								v205 = any(&v204);
								if v205 {
									'b22: {
										v208 = i11dda04557fe72df(cx, fp.wrapping_add(32256), v204, v149, v158, v161, v188, v165, v167);
										v209 = (v208 != 4294967295u32);
										if v209 {
											v212 = i21b6a0f7ec106ab9(cx, fp.wrapping_add(32256), v204, v149, v158, v161, v188, v165);
											v213 = bsl_r(v204, splat(if v212 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
											v216 = v213;
											break 'b22;
										} else {
											v216 = splat(if v209 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									v217 = v216;
									v218 = and_r(v204, v217);
									v220 = bsl_r(v218, add_r(v189, splat(1u32 as u32)), v189);
									v221 = bic_r(v204, v142);
									v222 = any(&v221);
									if v222 {
										v224 = v188.wrapping_add(1u32);
										(v187, v188, v189) = (v221, v224, v220);
										continue 'l12;
									} else {
										v192 = v220;
										break 'b17;
									}
								} else {
									v192 = v189;
									break 'b17;
								}
							} else {
								v192 = v189;
								break 'b17;
							}
						}
						'b23: {
							v193 = (((v171 as u64)) as *const u32).read_unaligned();
							v194 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v143, v87, v193);
							v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v197 = cgt_r(v192, splat(0u32 as u32));
							v198 = v197;
							v199 = and_r(v143, v198);
							v200 = any(&v199);
							if v200 {
								v231 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v196 as u32), v192))), R([vdupq_n_u32(0); 2])))[first(&v199) & 7] as u64);
								v232 = if537d84ca135c3d2(cx, fp.wrapping_add(32256), v199, v112, 14u32, v231);
								v234 = bsl_r(v199, splat(if ((!v232)) { u32::MAX } else { 0 }), v197);
								v237 = v234;
								break 'b23;
							} else {
								v237 = v197;
								break 'b23;
							}
						}
						v238 = v237;
						v239 = and_r(v143, v238);
						v240 = orr_r(v142, v239);
						v241 = bic_r(v143, v240);
						v242 = any(&v241);
						if v242 {
							'b30: {
								v244 = (((v171 as u64)) as *const u32).read_unaligned();
								v245 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v241, v87, v244);
								v247 = (((v245.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v248 = (v247 != 0u32);
								if v248 {
									v252 = (((v245.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v253 = (v252 == 0u32);
									v256 = v253;
									break 'b30;
								} else {
									v256 = v248;
									break 'b30;
								}
							}
							'b35: {
								v257 = splat(if v256 { u32::MAX } else { 0 });
								v258 = and_r(v241, v257);
								v259 = any(&v258);
								if v259 {
									'b37: {
										if v259 {
											(v267, v268, v269, v270) = (v258, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l36: loop {
												'b48: {
													v272 = v167.wrapping_mul(8u32).wrapping_add(v268);
													v274 = (((base_on(&v267, (v158.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v280 = (((base_on(&v267, (v158.wrapping_add(((v274.wrapping_add(128u32.wrapping_mul(v272)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v283 = splat(if ((!((v280 != 0u32)))) { u32::MAX } else { 0 });
													v284 = and_r(v267, v283);
													v285 = bic_r(v267, v284);
													v286 = bic_r(v285, v240);
													v287 = any(&v286);
													if v287 {
														v296 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v269);
														v301 = (((v101.wrapping_add((((5u32.wrapping_add(v268) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v302 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v286, v87, v301);
														v304 = (((v302.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														if ((v304 == 810440018u32)) {
															v314 = (((v302.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v316 = bsl_r(v286, add_r(v270, splat(v314 as u32)), v270);
															(v308, v309) = (v296, v316);
															break 'b48;
														} else {
															(v308, v309) = (v296, v270);
															break 'b48;
														}
													} else {
														(v308, v309) = (v269, v270);
														break 'b48;
													}
												}
												v310 = bic_r(v267, v240);
												v311 = any(&v310);
												if v311 {
													v319 = v268.wrapping_add(1u32);
													if v311 {
														if ((v319 < 8u32)) {
															(v267, v268, v269, v270) = (v310, v319, v308, v309);
															continue 'l36;
														} else {
															(v289, v290) = (v309, v308);
															break 'b37;
														}
													} else {
														(v289, v290) = (v309, v308);
														break 'b37;
													}
												} else {
													(v289, v290) = (v309, v308);
													break 'b37;
												}
											}
										} else {
											(v289, v290) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b37;
										}
									}
									v291 = bic_r(v258, v240);
									v292 = any(&v291);
									if v292 {
										(v329, v330, v331) = (v291, 0u32, v289);
										'l49: loop {
											'b63: {
												v332 = any(&v329);
												if v332 {
													v340 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v342 = splat(if ((v330 < v340)) { u32::MAX } else { 0 });
													v343 = and_r(v329, v342);
													v344 = any(&v343);
													if v344 {
														'b78: {
															v347 = 8u32.wrapping_mul(v330);
															v353 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v347.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v354 = (v353 != 4294967295u32);
															if v354 {
																v359 = bsl_r(v343, splat(if ((v353.checked_div(8u32).unwrap_or(0) == v167)) { u32::MAX } else { 0 }), splat(if v354 { u32::MAX } else { 0 }));
																v362 = v359;
																break 'b78;
															} else {
																v362 = splat(if v354 { u32::MAX } else { 0 });
																break 'b78;
															}
														}
														'b99: {
															v363 = v362;
															v364 = and_r(v343, v363);
															v365 = any(&v364);
															if v365 {
																v368 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v374 = (((v158.wrapping_add(((v368.wrapping_add(128u32.wrapping_mul(v353)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v376 = bsl_r(v364, splat(if ((v374 != 0u32)) { u32::MAX } else { 0 }), v362);
																v379 = v376;
																break 'b99;
															} else {
																v379 = v362;
																break 'b99;
															}
														}
														'b125: {
															v380 = v379;
															v381 = and_r(v343, v380);
															v382 = any(&v381);
															if v382 {
																'b138: {
																	v389 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v347.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v390 = (fp as u64).wrapping_add(32256);
																	core::ptr::copy((v87 as u64) as *const u8, (v390 as u64) as *mut u8, 176);
																	v393 = splat(if ((v389 == 4294967295u32)) { u32::MAX } else { 0 });
																	v394 = bic_r(v381, v393);
																	v395 = any(&v394);
																	if v395 {
																		v402 = (fp as u64).wrapping_add(38144);
																		i841100fc9a10d192(cx, fp.wrapping_add(41472), v394, v390, v389);
																		v404 = (fp as u64).wrapping_add(50176);
																		core::ptr::copy((v404 as u64) as *const u8, (v402 as u64) as *mut u8, 80);
																		v407 = (((v402.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v408 = bsl_r(v394, splat(v407 as u32), splat(0u32 as u32));
																		v411 = v408;
																		break 'b138;
																	} else {
																		v411 = splat(0u32 as u32);
																		break 'b138;
																	}
																}
																v413 = bsl_r(v381, add_r(v331, v411), v331);
																v398 = v413;
																break 'b125;
															} else {
																v398 = v331;
																break 'b125;
															}
														}
														v399 = bic_r(v343, v240);
														v400 = any(&v399);
														if v400 {
															v415 = v330.wrapping_add(1u32);
															(v329, v330, v331) = (v399, v415, v398);
															continue 'l49;
														} else {
															v334 = v398;
															break 'b63;
														}
													} else {
														v334 = v331;
														break 'b63;
													}
												} else {
													v334 = v331;
													break 'b63;
												}
											}
											v335 = v290;
											v336 = and_r(v291, v335);
											v337 = any(&v336);
											if v337 {
												(v420, v421) = (v336, splat(16u32 as u32));
												'l79: loop {
													'b102: {
														v422 = any(&v420);
														if v422 {
															v437 = clt_r(v421, mul_r(splat(2u32 as u32), v334));
															v438 = and_r(v420, v437);
															v439 = any(&v438);
															if v439 {
																v443 = bsl_r(v438, mul_r(v421, splat(2u32 as u32)), v421);
																v444 = bic_r(v438, v240);
																(v420, v421) = (v444, v443);
																continue 'l79;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v424 = bic_r(v336, v240);
													v426 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v421));
													v427 = add_r(v426, splat(4u32 as u32));
													v428 = add_r(v427, splat(160u32 as u32));
													v430 = (((base_on(&v424, (v149.wrapping_add(552u64) as u64)) as u64)) as *const u32).read_unaligned();
													v432 = (((base_on(&v424, (v149.wrapping_add(560u64) as u64)) as u64)) as *const u32).read_unaligned();
													v433 = v430.wrapping_add(v432);
													(v447, v448, v449, v450) = (v424, 0u32, splat(0u32 as u32), v428);
													'l113: loop {
														'b143: {
															v451 = any(&v447);
															if v451 {
																v458 = splat(if ((v448 < v433)) { u32::MAX } else { 0 });
																v459 = and_r(v447, v458);
																v460 = any(&v459);
																if v460 {
																	v463 = i8efb0b4f2d88b751(cx, fp.wrapping_add(32256), v459, v149, v448);
																	v465 = (((v149.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
																	v470 = (((v149.wrapping_add(((v465.wrapping_add(4u32.wrapping_mul(v463)) as u64))) as u64)) as *const u32).read_unaligned();
																	v474 = (((v149.wrapping_add(((v470.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v477, v478, v479, v480) = (v459, 1u32, v449, v450);
																	'l150: loop {
																		'b169: {
																			v481 = any(&v477);
																			if v481 {
																				v489 = splat(if ((v478 < v474)) { u32::MAX } else { 0 });
																				v490 = and_r(v477, v489);
																				v491 = any(&v490);
																				if v491 {
																					'b189: {
																						v494 = i29308f94e0a7e36a(cx, fp.wrapping_add(32256), v490, v149, v158, v167, v448, v478);
																						if ((v494 == 0u32)) {
																							(v504, v505) = (v479, v480);
																							break 'b189;
																						} else {
																							v499 = i5efd3b596af25aa3(cx, fp.wrapping_add(32256), v490, v149, v158, v167, v448, v478, v494);
																							if ((!v499)) {
																								(v504, v505) = (v479, v480);
																								break 'b189;
																							} else {
																								if v491 {
																									'b218: {
																										v515 = (((v101.wrapping_add((((5u32.wrapping_add(((v494.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v516 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v490, v87, v515);
																										v518 = (((v516.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v518 == 810440018u32)) {
																											v523 = (((v516.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v526 = v523;
																											break 'b218;
																										} else {
																											v526 = 0u32;
																											break 'b218;
																										}
																									}
																									(v528, v529) = (v490, splat(16u32 as u32));
																									'l222: loop {
																										'b236: {
																											v530 = any(&v528);
																											if v530 {
																												v542 = clt_r(v529, splat(2u32.wrapping_mul(v526) as u32));
																												v543 = and_r(v528, v542);
																												v544 = any(&v543);
																												if v544 {
																													v548 = bsl_r(v543, mul_r(v529, splat(2u32 as u32)), v529);
																													v549 = bic_r(v543, v240);
																													(v528, v529) = (v549, v548);
																													continue 'l222;
																												} else {
																													break 'b236;
																												}
																											} else {
																												break 'b236;
																											}
																										}
																										v532 = bic_r(v490, v240);
																										v534 = bsl_r(v532, add_r(v479, splat(1u32 as u32)), v479);
																										v538 = bsl_r(v532, add_r(v480, mul_r(splat(4u32 as u32), add_r(v529, splat(v526 as u32)))), v480);
																										(v504, v505) = (v534, v538);
																										break 'b189;
																									}
																								} else {
																									(v504, v505) = (v479, v480);
																									break 'b189;
																								}
																							}
																						}
																					}
																					v506 = bic_r(v490, v240);
																					v507 = any(&v506);
																					if v507 {
																						v552 = v478.wrapping_add(1u32);
																						(v477, v478, v479, v480) = (v506, v552, v504, v505);
																						continue 'l150;
																					} else {
																						(v483, v484) = (v504, v505);
																						break 'b169;
																					}
																				} else {
																					(v483, v484) = (v479, v480);
																					break 'b169;
																				}
																			} else {
																				(v483, v484) = (v479, v480);
																				break 'b169;
																			}
																		}
																		v485 = bic_r(v459, v240);
																		v486 = any(&v485);
																		if v486 {
																			v555 = v448.wrapping_add(1u32);
																			(v447, v448, v449, v450) = (v485, v555, v483, v484);
																			continue 'l113;
																		} else {
																			(v453, v454) = (v483, v484);
																			break 'b143;
																		}
																	}
																} else {
																	(v453, v454) = (v449, v450);
																	break 'b143;
																}
															} else {
																(v453, v454) = (v449, v450);
																break 'b143;
															}
														}
														v455 = any(&v424);
														if v455 {
															'b170: {
																v559 = cgt_r(v453, splat(8u32 as u32));
																v560 = and_r(v424, v559);
																v561 = any(&v560);
																if v561 {
																	{ let a = [(v245.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v560); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	(((v113 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v568 = orr_r(v240, v560);
																	v571 = v568;
																	break 'b170;
																} else {
																	v571 = v240;
																	break 'b170;
																}
															}
															v572 = bic_r(v424, v571);
															v573 = any(&v572);
															if v573 {
																v576 = (l64(cat_w(v454, R([vdupq_n_u32(0); 2])))[first(&v572) & 7] as u64);
																v577 = if537d84ca135c3d2(cx, fp.wrapping_add(32256), v572, v112, 15u32, v576);
																if ((!v577)) {
																	v581 = orr_r(v571, v572);
																	v263 = v581;
																	break 'b35;
																} else {
																	if v573 {
																		v584 = (((v174 as u64)) as *const u32).read_unaligned();
																		v585 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v572, v87, v584);
																		(v588, v589) = (v572, 0u32);
																		'l215: loop {
																			'b225: {
																				v590 = any(&v588);
																				if v590 {
																					v599 = clt_r(splat(v589 as u32), v421);
																					v600 = and_r(v588, v599);
																					v601 = any(&v600);
																					if v601 {
																						(((v585.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v589)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v609 = bic_r(v600, v571);
																						v610 = any(&v609);
																						if v610 {
																							v613 = v589.wrapping_add(1u32);
																							(v588, v589) = (v609, v613);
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
																			(((v585.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v572)] as u32));
																			stg_u32_o((0u64.wrapping_add((v585 as u64))) as *mut u8, v426, 1, v572, v453);
																			(v616, v617, v618, v619) = (v572, 0u32, splat(0u32 as u32), v428);
																			'l232: loop {
																				'b243: {
																					v620 = any(&v616);
																					if v620 {
																						v624 = splat(if ((v617 < v433)) { u32::MAX } else { 0 });
																						v625 = and_r(v616, v624);
																						v626 = any(&v625);
																						if v626 {
																							v629 = i8efb0b4f2d88b751(cx, fp.wrapping_add(32256), v625, v149, v617);
																							v631 = (((v149.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
																							v636 = (((v149.wrapping_add(((v631.wrapping_add(4u32.wrapping_mul(v629)) as u64))) as u64)) as *const u32).read_unaligned();
																							v640 = (((v149.wrapping_add(((v636.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v643, v644, v645, v646) = (v625, 1u32, v618, v619);
																							'l244: loop {
																								'b251: {
																									v647 = any(&v643);
																									if v647 {
																										v655 = splat(if ((v644 < v640)) { u32::MAX } else { 0 });
																										v656 = and_r(v643, v655);
																										v657 = any(&v656);
																										if v657 {
																											'b256: {
																												v660 = i29308f94e0a7e36a(cx, fp.wrapping_add(32256), v656, v149, v158, v167, v617, v644);
																												if ((v660 == 0u32)) {
																													(v670, v671) = (v645, v646);
																													break 'b256;
																												} else {
																													v665 = i5efd3b596af25aa3(cx, fp.wrapping_add(32256), v656, v149, v158, v167, v617, v644, v660);
																													if ((!v665)) {
																														(v670, v671) = (v645, v646);
																														break 'b256;
																													} else {
																														if v657 {
																															'b265: {
																																v675 = v660.wrapping_sub(1u32);
																																v676 = (v675 & 255u32);
																																v678 = add_r(v427, mul_r(splat(20u32 as u32), v645));
																																v683 = (((v101.wrapping_add((((5u32.wrapping_add(v676) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v684 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v656, v87, v683);
																																v686 = (((v684.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v686 == 810440018u32)) {
																																	v691 = (((v684.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v694 = v691;
																																	break 'b265;
																																} else {
																																	v694 = 0u32;
																																	break 'b265;
																																}
																															}
																															(v696, v697) = (v656, splat(16u32 as u32));
																															'l266: loop {
																																'b271: {
																																	v698 = any(&v696);
																																	if v698 {
																																		v727 = clt_r(v697, splat(2u32.wrapping_mul(v694) as u32));
																																		v728 = and_r(v696, v727);
																																		v729 = any(&v728);
																																		if v729 {
																																			v733 = bsl_r(v728, mul_r(v697, splat(2u32 as u32)), v697);
																																			v734 = bic_r(v728, v571);
																																			(v696, v697) = (v734, v733);
																																			continue 'l266;
																																		} else {
																																			break 'b271;
																																		}
																																	} else {
																																		break 'b271;
																																	}
																																}
																																v700 = bic_r(v656, v571);
																																v701 = add_r(v678, splat(0u32 as u32));
																																{ let i = words2(v701); stj_u32(v700, splat(v676 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v705 = add_r(v678, splat(4u32 as u32));
																																v707 = add64(splat64(v585 as u64), cat_w(v705, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v705); stj_u32(v700, splat(v675.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v710 = add_r(v678, splat(8u32 as u32));
																																{ let i = words2(v710); stj_u32(v700, v697, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v678, splat(12u32 as u32));
																																{ let i = words2(v714); stj_u32(v700, v646, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v678, splat(16u32 as u32));
																																v720 = add64(splat64(v585 as u64), cat_w(v718, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v718); stj_u32(v700, add_r(v646, mul_r(splat(4u32 as u32), v697)), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v737, v738) = (v700, 0u32);
																																'l272: loop {
																																	'b277: {
																																		v739 = any(&v737);
																																		if v739 {
																																			v749 = clt_r(splat(v738 as u32), v697);
																																			v750 = and_r(v737, v749);
																																			v751 = any(&v750);
																																			if v751 {
																																				v754 = 4u32.wrapping_mul(v738);
																																				v755 = add_r(v646, splat(v754 as u32));
																																				{ let i = words2(v755); stj_u32(v750, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v759 = bic_r(v750, v571);
																																				v760 = any(&v759);
																																				if v760 {
																																					v763 = v738.wrapping_add(1u32);
																																					(v737, v738) = (v759, v763);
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
																																	v744 = bsl_r(v700, add_r(v646, mul_r(splat(4u32 as u32), add_r(v697, splat(v694 as u32)))), v646);
																																	v746 = bsl_r(v700, add_r(v645, splat(1u32 as u32)), v645);
																																	(v670, v671) = (v746, v744);
																																	break 'b256;
																																}
																															}
																														} else {
																															(v670, v671) = (v645, v646);
																															break 'b256;
																														}
																													}
																												}
																											}
																											v672 = bic_r(v656, v571);
																											v673 = any(&v672);
																											if v673 {
																												v766 = v644.wrapping_add(1u32);
																												(v643, v644, v645, v646) = (v672, v766, v670, v671);
																												continue 'l244;
																											} else {
																												(v649, v650) = (v670, v671);
																												break 'b251;
																											}
																										} else {
																											(v649, v650) = (v645, v646);
																											break 'b251;
																										}
																									} else {
																										(v649, v650) = (v645, v646);
																										break 'b251;
																									}
																								}
																								v651 = bic_r(v625, v571);
																								v652 = any(&v651);
																								if v652 {
																									v769 = v617.wrapping_add(1u32);
																									(v616, v617, v618, v619) = (v651, v769, v649, v650);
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
																				if v573 {
																					(((v245.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v572)] as u32));
																					v263 = v571;
																					break 'b35;
																				} else {
																					v263 = v571;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v263 = v571;
																		break 'b35;
																	}
																}
															} else {
																v263 = v571;
																break 'b35;
															}
														} else {
															v263 = v240;
															break 'b35;
														}
													}
												}
											} else {
												v263 = v240;
												break 'b35;
											}
										}
									} else {
										v263 = v240;
										break 'b35;
									}
								} else {
									v263 = v240;
									break 'b35;
								}
							}
							v264 = bic_r(v241, v263);
							v265 = any(&v264);
							if v265 {
								'b51: {
									if v265 {
										(v778, v779) = (0u32, splat64(0u64 as u64));
										'l50: loop {
											(v785, v786, v787) = (v264, 0u32, splat(0u32 as u32));
											'l56: loop {
												'b75: {
													v788 = any(&v785);
													if v788 {
														v799 = splat(if ((v786 < v169)) { u32::MAX } else { 0 });
														v800 = and_r(v785, v799);
														v801 = any(&v800);
														if v801 {
															'b91: {
																v804 = idd44f8b53e8fc31b(cx, fp.wrapping_add(32256), v800, v87, v149, v152, v155, v158, v170, v161, v164, v786, v165, v167);
																v805 = (v804 != 4294967295u32);
																if v805 {
																	v808 = ie806e3d409b4df5a(cx, fp.wrapping_add(34304), v800, v149, v158, v161, v786, v165);
																	v815 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v808).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v818 = bsl_r(v800, splat(if ((v815.checked_rem(8u32).unwrap_or(0) == v778)) { u32::MAX } else { 0 }), splat(if v805 { u32::MAX } else { 0 }));
																	v821 = v818;
																	break 'b91;
																} else {
																	v821 = splat(if v805 { u32::MAX } else { 0 });
																	break 'b91;
																}
															}
															'b114: {
																v822 = v821;
																v823 = and_r(v800, v822);
																v824 = any(&v823);
																if v824 {
																	v826 = i8268bd0dc05c3dbe(cx, fp.wrapping_add(32256), v823, v164, v804);
																	v828 = bsl_r(v823, add_r(v787, splat(v826 as u32)), v787);
																	v831 = v828;
																	break 'b114;
																} else {
																	v831 = v787;
																	break 'b114;
																}
															}
															v832 = bic_r(v800, v263);
															v833 = any(&v832);
															if v833 {
																v835 = v786.wrapping_add(1u32);
																(v785, v786, v787) = (v832, v835, v831);
																continue 'l56;
															} else {
																v790 = v831;
																break 'b75;
															}
														} else {
															v790 = v787;
															break 'b75;
														}
													} else {
														v790 = v787;
														break 'b75;
													}
												}
												'b94: {
													v792 = ceq_r(v790, splat(0u32 as u32));
													v793 = and_r(v264, v792);
													v794 = bic_r(v264, v793);
													v795 = bic_r(v794, v263);
													v796 = any(&v795);
													if v796 {
														'b105: {
															v842 = (((v101.wrapping_add((((5u32.wrapping_add(v778) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v843 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v795, v87, v842);
															v844 = (words2(v790)[first(&v795) & 7] as u32);
															v845 = i74eaa523b97487ec(cx, fp.wrapping_add(32256), v795, v843, v844);
															if ((v845 == 4294967295u32)) {
																(v853, v854, v855, v856) = (v795, 0u32, splat(268435455u32 as u32), v779);
																break 'b105;
															} else {
																(v853, v854, v855, v856) = (v795, 0u32, splat(v845 as u32), v779);
																break 'b105;
															}
														}
														'l105: loop {
															v857 = any(&v853);
															if v857 {
																v860 = splat(if ((v854 < v169)) { u32::MAX } else { 0 });
																v861 = and_r(v853, v860);
																v862 = any(&v861);
																if v862 {
																	'b153: {
																		v865 = idd44f8b53e8fc31b(cx, fp.wrapping_add(32256), v861, v87, v149, v152, v155, v158, v170, v161, v164, v854, v165, v167);
																		v866 = (v865 == 4294967295u32);
																		if v866 {
																			v882 = splat(if v866 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v870 = ie806e3d409b4df5a(cx, fp.wrapping_add(34304), v861, v149, v158, v161, v854, v165);
																			v877 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v870).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v880 = bsl_r(v861, splat(if ((v877.checked_rem(8u32).unwrap_or(0) != v778)) { u32::MAX } else { 0 }), splat(if v866 { u32::MAX } else { 0 }));
																			v882 = v880;
																			break 'b153;
																		}
																	}
																	'b171: {
																		v883 = v882;
																		v884 = bic_r(v861, v883);
																		v885 = any(&v884);
																		if v885 {
																			v887 = i8268bd0dc05c3dbe(cx, fp.wrapping_add(32256), v884, v164, v865);
																			v889 = bsl_r(v884, splat(if ((v887 == 0u32)) { u32::MAX } else { 0 }), v882);
																			v892 = v889;
																			break 'b171;
																		} else {
																			v892 = v882;
																			break 'b171;
																		}
																	}
																	'b196: {
																		v893 = v892;
																		v894 = and_r(v861, v893);
																		v895 = bic_r(v861, v894);
																		v896 = bic_r(v895, v263);
																		v897 = any(&v896);
																		if v897 {
																			(((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v865).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v855)[last(&v896)] as u32));
																			v907 = cne_r(v855, splat(268435455u32 as u32));
																			v908 = and_r(v896, v907);
																			v909 = any(&v908);
																			if v909 {
																				v917 = i8268bd0dc05c3dbe(cx, fp.wrapping_add(32256), v908, v164, v865);
																				v919 = bsl_r(v908, add_r(v855, splat(v917 as u32)), v855);
																				v920 = i8268bd0dc05c3dbe(cx, fp.wrapping_add(32256), v908, v164, v865);
																				v923 = bsl_w(v908, add64(v856, splat64(((v920 as u64)) as u64)), v856);
																				(v912, v913) = (v919, v923);
																				break 'b196;
																			} else {
																				(v912, v913) = (v855, v856);
																				break 'b196;
																			}
																		} else {
																			(v912, v913) = (v855, v856);
																			break 'b196;
																		}
																	}
																	v914 = bic_r(v861, v263);
																	v915 = any(&v914);
																	if v915 {
																		v926 = v854.wrapping_add(1u32);
																		(v853, v854, v855, v856) = (v914, v926, v912, v913);
																		continue 'l105;
																	} else {
																		v849 = v913;
																		break 'b94;
																	}
																} else {
																	v849 = v856;
																	break 'b94;
																}
															} else {
																v849 = v856;
																break 'b94;
															}
														}
													} else {
														v849 = v779;
														break 'b94;
													}
												}
												if v265 {
													v929 = v778.wrapping_add(1u32);
													if v265 {
														if ((v929 < 8u32)) {
															(v778, v779) = (v929, v849);
															continue 'l50;
														} else {
															v781 = v849;
															break 'b51;
														}
													} else {
														v781 = v849;
														break 'b51;
													}
												} else {
													v781 = v849;
													break 'b51;
												}
											}
										}
									} else {
										v781 = splat64(0u64 as u64);
										break 'b51;
									}
								}
								if v265 {
									(v939, v940, v941) = (v264, 0u32, splat(v196 as u32));
									'l66: loop {
										'b86: {
											v942 = any(&v939);
											if v942 {
												v947 = splat(if ((v940 < v169)) { u32::MAX } else { 0 });
												v948 = and_r(v939, v947);
												v949 = any(&v948);
												if v949 {
													'b108: {
														v952 = i11dda04557fe72df(cx, fp.wrapping_add(32256), v948, v149, v158, v161, v940, v165, v167);
														v953 = (v952 == 4294967295u32);
														if v953 {
															v961 = splat(if v953 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v957 = i21b6a0f7ec106ab9(cx, fp.wrapping_add(32256), v948, v149, v158, v161, v940, v165);
															v959 = bsl_r(v948, splat(if ((!v957)) { u32::MAX } else { 0 }), splat(if v953 { u32::MAX } else { 0 }));
															v961 = v959;
															break 'b108;
														}
													}
													'b134: {
														v962 = v961;
														v963 = and_r(v948, v962);
														v964 = bic_r(v948, v963);
														v965 = bic_r(v964, v263);
														v966 = any(&v965);
														if v966 {
															v969 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v975 = v161.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v969.wrapping_mul(v940).wrapping_add(3u32))) as u64)));
															(((v975 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v941))[last(&v965)] as u32));
															v979 = bsl_r(v965, add_r(v941, splat(1u32 as u32)), v941);
															v982 = v979;
															break 'b134;
														} else {
															v982 = v941;
															break 'b134;
														}
													}
													v983 = bic_r(v948, v263);
													v984 = any(&v983);
													if v984 {
														v986 = v940.wrapping_add(1u32);
														(v939, v940, v941) = (v983, v986, v982);
														continue 'l66;
													} else {
														v944 = v982;
														break 'b86;
													}
												} else {
													v944 = v941;
													break 'b86;
												}
											} else {
												v944 = v941;
												break 'b86;
											}
										}
										if v265 {
											'b122: {
												(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v944)[last(&v264)] as u32));
												if v265 {
													(v993, v994) = (0u32, v781);
													'l121: loop {
														(v1000, v1001, v1002) = (v264, 0u32, splat(0u32 as u32));
														'l135: loop {
															'b156: {
																v1003 = any(&v1000);
																if v1003 {
																	v1014 = splat(if ((v1001 < v169)) { u32::MAX } else { 0 });
																	v1015 = and_r(v1000, v1014);
																	v1016 = any(&v1015);
																	if v1016 {
																		'b172: {
																			v1019 = i11dda04557fe72df(cx, fp.wrapping_add(32256), v1015, v149, v158, v161, v1001, v165, v167);
																			v1020 = (v1019 == v993);
																			if v1020 {
																				v1023 = i21b6a0f7ec106ab9(cx, fp.wrapping_add(32256), v1015, v149, v158, v161, v1001, v165);
																				v1025 = bsl_r(v1015, splat(if ((!v1023)) { u32::MAX } else { 0 }), splat(if v1020 { u32::MAX } else { 0 }));
																				v1028 = v1025;
																				break 'b172;
																			} else {
																				v1028 = splat(if v1020 { u32::MAX } else { 0 });
																				break 'b172;
																			}
																		}
																		v1029 = v1028;
																		v1030 = and_r(v1015, v1029);
																		v1032 = bsl_r(v1030, add_r(v1002, splat(1u32 as u32)), v1002);
																		v1033 = bic_r(v1015, v263);
																		v1034 = any(&v1033);
																		if v1034 {
																			v1036 = v1001.wrapping_add(1u32);
																			(v1000, v1001, v1002) = (v1033, v1036, v1032);
																			continue 'l135;
																		} else {
																			v1005 = v1032;
																			break 'b156;
																		}
																	} else {
																		v1005 = v1002;
																		break 'b156;
																	}
																} else {
																	v1005 = v1002;
																	break 'b156;
																}
															}
															'b175: {
																v1007 = ceq_r(v1005, splat(0u32 as u32));
																v1008 = and_r(v264, v1007);
																v1009 = bic_r(v264, v1008);
																v1010 = bic_r(v1009, v263);
																v1011 = any(&v1010);
																if v1011 {
																	'b186: {
																		v1043 = (((v101.wrapping_add((((5u32.wrapping_add(v993) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v1044 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v1010, v87, v1043);
																		v1045 = (words2(v1005)[first(&v1010) & 7] as u32);
																		v1046 = i74eaa523b97487ec(cx, fp.wrapping_add(32256), v1010, v1044, v1045);
																		if ((v1046 == 4294967295u32)) {
																			(v1054, v1055, v1056, v1057) = (v1010, 0u32, splat(268435455u32 as u32), v994);
																			break 'b186;
																		} else {
																			(v1054, v1055, v1056, v1057) = (v1010, 0u32, splat(v1046 as u32), v994);
																			break 'b186;
																		}
																	}
																	'l186: loop {
																		v1058 = any(&v1054);
																		if v1058 {
																			v1061 = splat(if ((v1055 < v169)) { u32::MAX } else { 0 });
																			v1062 = and_r(v1054, v1061);
																			v1063 = any(&v1062);
																			if v1063 {
																				'b221: {
																					v1066 = i11dda04557fe72df(cx, fp.wrapping_add(32256), v1062, v149, v158, v161, v1055, v165, v167);
																					v1067 = (v1066 != v993);
																					if v1067 {
																						v1074 = splat(if v1067 { u32::MAX } else { 0 });
																						break 'b221;
																					} else {
																						v1071 = i21b6a0f7ec106ab9(cx, fp.wrapping_add(32256), v1062, v149, v158, v161, v1055, v165);
																						v1072 = bsl_r(v1062, splat(if v1071 { u32::MAX } else { 0 }), splat(if v1067 { u32::MAX } else { 0 }));
																						v1074 = v1072;
																						break 'b221;
																					}
																				}
																				'b233: {
																					v1075 = v1074;
																					v1076 = and_r(v1062, v1075);
																					v1077 = bic_r(v1062, v1076);
																					v1078 = bic_r(v1077, v263);
																					v1079 = any(&v1078);
																					if v1079 {
																						v1082 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1088 = v161.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1082.wrapping_mul(v1055).wrapping_add(3u32))) as u64)));
																						(((v1088 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1056))[last(&v1078)] as u32));
																						v1092 = cne_r(v1056, splat(268435455u32 as u32));
																						v1093 = and_r(v1078, v1092);
																						v1095 = bsl_r(v1093, add_r(v1056, splat(1u32 as u32)), v1056);
																						v1097 = bsl_w(v1093, add64(v1057, splat64(1u64 as u64)), v1057);
																						(v1100, v1101) = (v1095, v1097);
																						break 'b233;
																					} else {
																						(v1100, v1101) = (v1056, v1057);
																						break 'b233;
																					}
																				}
																				v1102 = bic_r(v1062, v263);
																				v1103 = any(&v1102);
																				if v1103 {
																					v1105 = v1055.wrapping_add(1u32);
																					(v1054, v1055, v1056, v1057) = (v1102, v1105, v1100, v1101);
																					continue 'l186;
																				} else {
																					v1050 = v1101;
																					break 'b175;
																				}
																			} else {
																				v1050 = v1057;
																				break 'b175;
																			}
																		} else {
																			v1050 = v1057;
																			break 'b175;
																		}
																	}
																} else {
																	v1050 = v994;
																	break 'b175;
																}
															}
															if v265 {
																v1108 = v993.wrapping_add(1u32);
																if v265 {
																	if ((v1108 < 8u32)) {
																		(v993, v994) = (v1108, v1050);
																		continue 'l121;
																	} else {
																		v996 = v1050;
																		break 'b122;
																	}
																} else {
																	v996 = v1050;
																	break 'b122;
																}
															} else {
																v996 = v1050;
																break 'b122;
															}
														}
													}
												} else {
													v996 = v781;
													break 'b122;
												}
											}
											if v265 {
												v1116 = v245.wrapping_add(344u64);
												v1117 = (((v1116 as u64)) as *const u64).read_unaligned();
												(((v1116 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1117 as u64), v996))[last(&v264)] as u64));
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

/// `text_ascii`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7ecb5cf5fc1872bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v46: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7effba9ace8a84b9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i027c0fe64d458d59(cx, fp.wrapping_add(3072), v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7f330379017412f1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = i8b32cd4b38e651f4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7f34b085092a714a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v31: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v52: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32_o(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i935fb2fa552c6225(cx, fp.wrapping_add(10240), v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 2]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = i31d2b2a006f56894(cx, fp.wrapping_add(10240), v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7f54b8a690bea2e3(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: u32;
	let mut v178: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84, v85) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v146 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v146 as u64) as *mut u8, 176);
								v148 = (fp as u64).wrapping_add(34816);
								ie53d3025947d15ff(cx, fp.wrapping_add(46592), v115, v146, v142, v145, true);
								v150 = (fp as u64).wrapping_add(66560);
								core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
								v153 = (((v148.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v154 = bsl_r(v115, splat(v153 as u32), v84);
								v155 = v142.wrapping_add(4u64);
								v156 = (((v155 as u64)) as *const u32).read_unaligned();
								v157 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v115, v146, v156);
								v158 = v153;
								v159 = (fp as u64).wrapping_add(43776);
								ieb18acef1b9e67bd(cx, fp.wrapping_add(46592), v115, v157, v158);
								v161 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 64);
								v164 = (((v159.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v165 = bsl_r(v115, splat(v164 as u32), v85);
								v166 = (((v155 as u64)) as *const u32).read_unaligned();
								v167 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v115, v146, v166);
								v168 = v164;
								(v171, v172, v173) = (v168, v154, v165);
								break 'b25;
							} else {
								(v171, v172, v173) = (v45, v84, v85);
								break 'b25;
							}
						}
						v175 = (words2(bsl_r(v137, splat(0u32 as u32), splat(v171 as u32)))[first(&v62) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v62, v92, v175);
						if v63 {
							v178 = v83.wrapping_add(1u32);
							if v63 {
								if ((v178 < v48)) {
									(v83, v84, v85) = (v178, v172, v173);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7f5b0151a4a13089(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: R<2>, a4: u32, a5: u64) {
	let mut v7: R<2>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: u32;
	let mut v62: i64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v77: u64;
	let mut v78: i64;
	let mut v79: R<4>;
	let mut v80: i64;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v75: R<2>;
	let mut v105: u32;
	let mut v95: R<2>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v117: R<4>;
	let mut v120: u32;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v167: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v182: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v175: R<4>;
	let mut v179: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = ic6d553f23443df54(cx, fp.wrapping_add(12800), v7, a1);
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = i773cc761e5a0cbbf(cx, fp.wrapping_add(12800), v42, a1, v36, splat(a2 as u32));
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b20: {
									v68 = cge_r(v36, v24);
									v69 = v68;
									v70 = bic_r(v32, v69);
									v71 = any(&v70);
									if v71 {
										v77 = a0.wrapping_add(24u64);
										v78 = (((v77 as u64)) as *const i64).read_unaligned();
										v79 = sub64(v51, splat64(v78 as u64));
										v80 = (((v77 as u64)) as *const i64).read_unaligned();
										v81 = ge64s(v51, splat64(v80 as u64));
										v83 = and_r(v81, ge64s(v79, splat64((0i64 as i64) as u64)));
										v86 = and_r(v83, lt64s(v79, splat64((4096i64 as i64) as u64)));
										v87 = bic_r(v70, v86);
										v91 = bsl_r(v70, cne_r(bsl_r(v87, splat(4294967295u32 as u32), (lo::<2, 4>(v79))), splat(4294967295u32 as u32)), v68);
										v94 = v91;
										break 'b20;
									} else {
										v94 = v68;
										break 'b20;
									}
								}
								v95 = bsl_r(v32, v94, splat(if v55 { u32::MAX } else { 0 }));
								v74 = v95;
								break 'b18;
							} else {
								v74 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v75 = bsl_r(v32, v74, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v75;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = ide1fcc83f1618589(cx, fp.wrapping_add(12800), v32, bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					v62 = (a5 as i64);
					v64 = ceq_r(a3, splat(0u32 as u32));
					v65 = and_r(v32, v64);
					v66 = any(&v65);
					if v66 {
						((((((v62 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b29: {
					v105 = ((((((v62 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
					if ((v105 != 0u32)) {
						'b27: {
							if v44 {
								v113 = ifc1e0cf3ad3f3d5f(cx, fp.wrapping_add(12800), v42, a0, v51);
								v116 = v113;
								break 'b27;
							} else {
								v116 = splat64(v21 as u64);
								break 'b27;
							}
						}
						v117 = bsl_w(v43, splat64(0u64 as u64), v116);
						v120 = iff7f0a316d72f3c0(cx, fp.wrapping_add(12800), v32, (lo::<2, 4>(and_r(v117, splat64(65535u64 as u64)))), a3, a4, a5);
						v123 = iff7f0a316d72f3c0(cx, fp.wrapping_add(12800), v32, (lo::<2, 4>(shr64(v117, (16u64 as u32) % 64))), a3, a4, a5);
						v125 = eq64(v117, splat64(1u64 as u64));
						v126 = bic_r(v32, v125);
						v128 = iff7f0a316d72f3c0(cx, fp.wrapping_add(12800), v32, bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						if v66 {
							v130 = sub_r(v24, splat(v27 as u32));
							v132 = clt_r(v130, splat(a4 as u32));
							v133 = bic_r(v65, v132);
							v135 = cat_w(bsl_r(v133, splat(a4 as u32), v130), R([vdupq_n_u32(0); 2]));
							v136 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v136 as u64), v135))[last(&v65)] as u64));
							if ((v39 == 1u32)) {
								v142 = a0.wrapping_add(40u64);
								v143 = (v120 as u64);
								v146 = v143.wrapping_add((((v123 as u64)).wrapping_shl(16u64 as u32)));
								v147 = (((v142 as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v147.wrapping_add(v146));
								v150 = a0.wrapping_add(32u64);
								v151 = (v128 as u64);
								v152 = (((v150 as u64)) as *const u64).read_unaligned();
								(((v150 as u64)) as *mut u64).write_unaligned(v152.wrapping_add(v151));
								break 'b29;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					} else {
						if v66 {
							v159 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v160 = bic_r(v65, v159);
							v162 = bsl_r(v160, splat(v27.wrapping_add(a4) as u32), v24);
							(v165, v166) = (v65, v27);
							'l28: loop {
								v167 = any(&v165);
								if v167 {
									v170 = clt_r(splat(v166 as u32), v162);
									v171 = and_r(v165, v170);
									v172 = any(&v171);
									if v172 {
										v175 = i773cc761e5a0cbbf(cx, fp.wrapping_add(22528), v171, a1, splat(v166 as u32), splat(a2 as u32));
										ia94ba1522bc76b43(cx, fp.wrapping_add(22528), v171, a0, v175, 1u64);
										if v172 {
											v179 = v166.wrapping_add(1u32);
											(v165, v166) = (v171, v179);
											continue 'l28;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					}
				}
				if v33 {
					v182 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v182);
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

/// `ch_pv_head_agg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7f66545f4d89a086(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v11 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
		v13 = ceq_r(v11, splat(2u32 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v16 = any(&v14);
		if v16 {
			v19 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v14);
			v24 = R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32)))));
			v27 = v24;
			break 'b3;
		} else {
			v27 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v15, splat(0u32 as u32), v27);
}

/// `wave_map_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7f82e5b0c56662bc(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7f9d60602c6ac53a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v6: R<2>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ia215259217eebe44(cx, fp.wrapping_add(20480), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(4u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v118 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					ib780295b9106046b(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v102, v121, v125);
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

/// `ch_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7fa764f0e8e83539(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v22: R<2>;
	let mut v43: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `wv_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7fd1a43c3bf0ac0a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i7d7671cb2d138a36(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = ia062b758fe28e671(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7fdc5f17fbc8f9f1(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v160: u32;
	let mut v164: R<2>;
	let mut v166: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(25088), v11);
	v61 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ia215259217eebe44(cx, fp.wrapping_add(25088), v11, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v11, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v11, v105);
			v107 = bic_r(v11, v106);
			v108 = any(&v107);
			if v108 {
				v111 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v112 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v107, v58, v111);
				v114 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v115 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v107, v58, v114);
				v116 = v72.wrapping_add(20u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v107, v58, v117);
				v119 = (((v75 as u64)) as *const u32).read_unaligned();
				v120 = iad6a26d7a4eaa9ef(cx, fp.wrapping_add(25088), v107, v112, v118, v115, v98, v119, 5u32);
				v122 = ceq_r(v120, splat(4294967295u32 as u32));
				v123 = and_r(v107, v122);
				v124 = orr_r(v106, v123);
				v125 = bic_r(v107, v124);
				v126 = any(&v125);
				if v126 {
					v129 = (fp as u64).wrapping_add(20736);
					v130 = v72.wrapping_add(24u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v125, v58, v131);
					v134 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v135 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v125, v58, v134);
					v137 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v139 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
					v142 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v125, v58, v141);
					v143 = (fp as u64).wrapping_add(22528);
					i2eaf1d84988a9335(cx, fp.wrapping_add(25088), v125, v72, v132, v135, 8u32, v137, v139, v142);
					v145 = (fp as u64).wrapping_add(28672);
					core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 56);
					core::ptr::copy((v143 as u64) as *const u8, (v129 as u64) as *mut u8, 56);
					v149 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v150 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v125, v58, v149);
					v152 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v153 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v125, v58, v152);
					v154 = (((v116 as u64)) as *const u32).read_unaligned();
					v155 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v125, v58, v154);
					v156 = (((v130 as u64)) as *const u32).read_unaligned();
					v157 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v125, v58, v156);
					v158 = ic0f9dca07860844a(cx, fp.wrapping_add(25088), v125, v58, v112, v150, v153, v155, v157, v129, v115, v98, v120, 5u32);
					v160 = (((v115.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v164 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v160 as u32), v98), splat(3u32 as u32))));
					v166 = add64(splat64(v115 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v115 as u64))) as *mut u8, v164, 1, v125, orr_r(splat(1342177280u32 as u32), v158));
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

/// `wv_xown`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8025718156f9f24e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v12 = add64(a0, splat64(184u64 as u64));
		v13 = lda_u64(v12, v0);
		v14 = add64(a0, splat64(176u64 as u64));
		v15 = lda_u64(v14, v0);
		v19 = lda_u32_o(add64(v15, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v20 = i7baeab61bf5819cd(cx, fp.wrapping_add(10240), v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = lda_u64(v14, v23);
			v30 = lda_u32_o(add64(v26, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
			v34 = bsl_r(v23, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v21;
			break 'b3;
		}
	}
	'b6: {
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = lda_u64(v12, v39);
			v44 = ibee7ab0da3a1ba7b(cx, fp.wrapping_add(10240), v39, v42, add64(a0, splat64(208u64 as u64)), v20);
			v46 = bsl_r(v39, cne_r(v44, splat(4294967295u32 as u32)), v37);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v37;
			break 'b6;
		}
	}
	return v49;
}

