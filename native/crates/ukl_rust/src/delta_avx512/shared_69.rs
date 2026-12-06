//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf1ced652fe46c1e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v127: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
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
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v192: R<1>;
	let mut v208: u32;
	let mut v209: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v212: bool;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v231: u64;
	let mut v232: bool;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v224: u32;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: bool;
	let mut v252: u32;
	let mut v253: bool;
	let mut v256: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v272: u32;
	let mut v274: u32;
	let mut v280: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v296: R<1>;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v331: R<1>;
	let mut v778: u32;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v314: u32;
	let mut v316: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v332: bool;
	let mut v785: R<1>;
	let mut v786: u32;
	let mut v787: R<1>;
	let mut v319: u32;
	let mut v340: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v334: R<1>;
	let mut v788: bool;
	let mut v939: R<1>;
	let mut v940: u32;
	let mut v941: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v790: R<1>;
	let mut v942: bool;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v804: u32;
	let mut v805: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v944: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v422: bool;
	let mut v808: u32;
	let mut v815: u32;
	let mut v818: R<1>;
	let mut v821: R<1>;
	let mut v842: u32;
	let mut v843: u64;
	let mut v844: u32;
	let mut v845: u32;
	let mut v849: R<2>;
	let mut v952: u32;
	let mut v953: bool;
	let mut v368: u32;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v853: R<1>;
	let mut v854: u32;
	let mut v855: R<1>;
	let mut v856: R<2>;
	let mut v961: R<1>;
	let mut v957: bool;
	let mut v959: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: u32;
	let mut v432: u32;
	let mut v433: u32;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v826: u32;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v857: bool;
	let mut v929: u32;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v993: u32;
	let mut v994: R<2>;
	let mut v996: R<2>;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v398: R<1>;
	let mut v451: bool;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v969: u32;
	let mut v975: u64;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v1000: R<1>;
	let mut v1001: u32;
	let mut v1002: R<1>;
	let mut v402: u64;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v835: u32;
	let mut v865: u32;
	let mut v866: bool;
	let mut v983: R<1>;
	let mut v984: bool;
	let mut v1003: bool;
	let mut v1116: u64;
	let mut v1117: u64;
	let mut v413: R<1>;
	let mut v415: u32;
	let mut v463: u32;
	let mut v465: u32;
	let mut v470: u32;
	let mut v474: u32;
	let mut v477: R<1>;
	let mut v478: u32;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v455: bool;
	let mut v882: R<1>;
	let mut v870: u32;
	let mut v877: u32;
	let mut v880: R<1>;
	let mut v986: u32;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v1005: R<1>;
	let mut v481: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v1019: u32;
	let mut v1020: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v887: u32;
	let mut v889: R<1>;
	let mut v892: R<1>;
	let mut v1023: bool;
	let mut v1025: R<1>;
	let mut v1028: R<1>;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1045: u32;
	let mut v1046: u32;
	let mut v1050: R<2>;
	let mut v494: u32;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1054: R<1>;
	let mut v1055: u32;
	let mut v1056: R<1>;
	let mut v1057: R<2>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v499: bool;
	let mut v555: u32;
	let mut v576: u64;
	let mut v577: bool;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v912: R<1>;
	let mut v913: R<2>;
	let mut v1036: u32;
	let mut v1058: bool;
	let mut v1108: u32;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v581: R<1>;
	let mut v917: u32;
	let mut v919: R<1>;
	let mut v920: u32;
	let mut v923: R<2>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: bool;
	let mut v552: u32;
	let mut v515: u32;
	let mut v516: u64;
	let mut v518: u32;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: R<1>;
	let mut v589: u32;
	let mut v926: u32;
	let mut v1066: u32;
	let mut v1067: bool;
	let mut v523: u32;
	let mut v526: u32;
	let mut v590: bool;
	let mut v1074: R<1>;
	let mut v1071: bool;
	let mut v1072: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: bool;
	let mut v530: bool;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v616: R<1>;
	let mut v617: u32;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v1082: u32;
	let mut v1088: u64;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1095: R<1>;
	let mut v1097: R<2>;
	let mut v1100: R<1>;
	let mut v1101: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v613: u32;
	let mut v620: bool;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v538: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v1105: u32;
	let mut v629: u32;
	let mut v631: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v643: R<1>;
	let mut v644: u32;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v660: u32;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v665: bool;
	let mut v769: u32;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v766: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v678: R<1>;
	let mut v683: u32;
	let mut v684: u64;
	let mut v686: u32;
	let mut v691: u32;
	let mut v694: u32;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v705: R<1>;
	let mut v707: R<2>;
	let mut v710: R<1>;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v720: R<2>;
	let mut v737: R<1>;
	let mut v738: u32;
	let mut v739: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v754: u32;
	let mut v755: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v763: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(32256), v25);
	v90 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = if762121b01fc084b(cx, fp.wrapping_add(32256), v25, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v97 = id2ad57e00e046617(cx, fp.wrapping_add(32256), v25, v93);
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
			v127 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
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
					v149 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v148);
					v151 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v151);
					v154 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v154);
					v157 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v158 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v157);
					v160 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v161 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v160);
					v163 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v164 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v163);
					v165 = (((v104 as u64)) as *const u32).read_unaligned();
					v167 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = (((v161.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = (fp as u64).wrapping_add(22528);
					v171 = v101.wrapping_add(56u64);
					v172 = (((v171 as u64)) as *const u32).read_unaligned();
					v173 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v172);
					v174 = v101.wrapping_add(60u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v175);
					v178 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v179 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v178);
					v180 = (fp as u64).wrapping_add(24320);
					i22c34b18c1947f56(cx, fp.wrapping_add(32256), v143, v101, v173, v176, 5u32, v167, 2u32, v179);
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
										v208 = ie8186f6faf19723a(cx, fp.wrapping_add(32256), v204, v149, v158, v161, v188, v165, v167);
										v209 = (v208 != 4294967295u32);
										if v209 {
											v212 = i4dc3437494cd704b(cx, fp.wrapping_add(32256), v204, v149, v158, v161, v188, v165);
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
							v194 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v193);
							v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v197 = cgt_r(v192, splat(0u32 as u32));
							v198 = v197;
							v199 = and_r(v143, v198);
							v200 = any(&v199);
							if v200 {
								v231 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v196 as u32), v192))), R([vdupq_n_u32(0); 1])))[first(&v199) & 15] as u64);
								v232 = i26bf367cc1e72c2e(cx, fp.wrapping_add(32256), v199, v112, 14u32, v231);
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
								v245 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v241, v87, v244);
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
														v302 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v286, v87, v301);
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
																		iee9670ae01b24017(cx, fp.wrapping_add(41472), v394, v390, v389);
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
																	v463 = icaf1854713839ea6(cx, fp.wrapping_add(32256), v459, v149, v448);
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
																						v494 = ia192399f24d52c5a(cx, fp.wrapping_add(32256), v490, v149, v158, v167, v448, v478);
																						if ((v494 == 0u32)) {
																							(v504, v505) = (v479, v480);
																							break 'b189;
																						} else {
																							v499 = i0c1a4ca2f1d46a4d(cx, fp.wrapping_add(32256), v490, v149, v158, v167, v448, v478, v494);
																							if ((!v499)) {
																								(v504, v505) = (v479, v480);
																								break 'b189;
																							} else {
																								if v491 {
																									'b218: {
																										v515 = (((v101.wrapping_add((((5u32.wrapping_add(((v494.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v516 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v490, v87, v515);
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
																	{ let a = [(v245.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v560); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
																v576 = (l64(cat_w(v454, R([vdupq_n_u32(0); 1])))[first(&v572) & 15] as u64);
																v577 = i26bf367cc1e72c2e(cx, fp.wrapping_add(32256), v572, v112, 15u32, v576);
																if ((!v577)) {
																	v581 = orr_r(v571, v572);
																	v263 = v581;
																	break 'b35;
																} else {
																	if v573 {
																		v584 = (((v174 as u64)) as *const u32).read_unaligned();
																		v585 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v572, v87, v584);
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
																			(((v585.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v572)] as u32));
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
																							v629 = icaf1854713839ea6(cx, fp.wrapping_add(32256), v625, v149, v617);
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
																												v660 = ia192399f24d52c5a(cx, fp.wrapping_add(32256), v656, v149, v158, v167, v617, v644);
																												if ((v660 == 0u32)) {
																													(v670, v671) = (v645, v646);
																													break 'b256;
																												} else {
																													v665 = i0c1a4ca2f1d46a4d(cx, fp.wrapping_add(32256), v656, v149, v158, v167, v617, v644, v660);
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
																																v684 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v656, v87, v683);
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
																																{ let i = words1(v701); stj_u32(v700, splat(v676 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v705 = add_r(v678, splat(4u32 as u32));
																																v707 = add64(splat64(v585 as u64), cat_w(v705, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v705); stj_u32(v700, splat(v675.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v710 = add_r(v678, splat(8u32 as u32));
																																{ let i = words1(v710); stj_u32(v700, v697, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v678, splat(12u32 as u32));
																																{ let i = words1(v714); stj_u32(v700, v646, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v678, splat(16u32 as u32));
																																v720 = add64(splat64(v585 as u64), cat_w(v718, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v718); stj_u32(v700, add_r(v646, mul_r(splat(4u32 as u32), v697)), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																																				{ let i = words1(v755); stj_u32(v750, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																					(((v245.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v572)] as u32));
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
																v804 = i28e5811c4c3d2583(cx, fp.wrapping_add(32256), v800, v87, v149, v152, v155, v158, v170, v161, v164, v786, v165, v167);
																v805 = (v804 != 4294967295u32);
																if v805 {
																	v808 = i5c6de5ab27931bf4(cx, fp.wrapping_add(34304), v800, v149, v158, v161, v786, v165);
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
																	v826 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v823, v164, v804);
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
															v843 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v795, v87, v842);
															v844 = (words1(v790)[first(&v795) & 15] as u32);
															v845 = ib575f023f39a1ef9(cx, fp.wrapping_add(32256), v795, v843, v844);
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
																		v865 = i28e5811c4c3d2583(cx, fp.wrapping_add(32256), v861, v87, v149, v152, v155, v158, v170, v161, v164, v854, v165, v167);
																		v866 = (v865 == 4294967295u32);
																		if v866 {
																			v882 = splat(if v866 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v870 = i5c6de5ab27931bf4(cx, fp.wrapping_add(34304), v861, v149, v158, v161, v854, v165);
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
																			v887 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v884, v164, v865);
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
																			(((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v865).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v855)[last(&v896)] as u32));
																			v907 = cne_r(v855, splat(268435455u32 as u32));
																			v908 = and_r(v896, v907);
																			v909 = any(&v908);
																			if v909 {
																				v917 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v908, v164, v865);
																				v919 = bsl_r(v908, add_r(v855, splat(v917 as u32)), v855);
																				v920 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v908, v164, v865);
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
														v952 = ie8186f6faf19723a(cx, fp.wrapping_add(32256), v948, v149, v158, v161, v940, v165, v167);
														v953 = (v952 == 4294967295u32);
														if v953 {
															v961 = splat(if v953 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v957 = i4dc3437494cd704b(cx, fp.wrapping_add(32256), v948, v149, v158, v161, v940, v165);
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
															(((v975 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v941))[last(&v965)] as u32));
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
												(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v944)[last(&v264)] as u32));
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
																			v1019 = ie8186f6faf19723a(cx, fp.wrapping_add(32256), v1015, v149, v158, v161, v1001, v165, v167);
																			v1020 = (v1019 == v993);
																			if v1020 {
																				v1023 = i4dc3437494cd704b(cx, fp.wrapping_add(32256), v1015, v149, v158, v161, v1001, v165);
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
																		v1044 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v1010, v87, v1043);
																		v1045 = (words1(v1005)[first(&v1010) & 15] as u32);
																		v1046 = ib575f023f39a1ef9(cx, fp.wrapping_add(32256), v1010, v1044, v1045);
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
																					v1066 = ie8186f6faf19723a(cx, fp.wrapping_add(32256), v1062, v149, v158, v161, v1055, v165, v167);
																					v1067 = (v1066 != v993);
																					if v1067 {
																						v1074 = splat(if v1067 { u32::MAX } else { 0 });
																						break 'b221;
																					} else {
																						v1071 = i4dc3437494cd704b(cx, fp.wrapping_add(32256), v1062, v149, v158, v161, v1055, v165);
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
																						(((v1088 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1056))[last(&v1078)] as u32));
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

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf29f97455f3e893(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v21: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		if ((a3 == 0u32)) {
			v14 = (4294967295u32 as u64);
			v21 = v14;
			break 'b3;
		} else {
			v16 = a3.wrapping_sub(1u32);
			v17 = i09c0f56508818f53(cx, fp.wrapping_add(4096), v4, a0, a1, a2, 0u32, v16);
			if ((((v17 & 1u64)) == 0u64)) {
				v23 = (v16 as u64);
				v21 = v23;
				break 'b3;
			} else {
				v26 = (v17.wrapping_shr(2u64 as u32) as u32);
				if ((v26.wrapping_sub(1u32) >= a3)) {
					v30 = (4294967295u32 as u64);
					v21 = v30;
					break 'b3;
				} else {
					v32 = a3.wrapping_sub(v26);
					if ((((v17 & 2u64)) != 0u64)) {
						v36 = (v32 as u64);
						v21 = v36;
						break 'b3;
					} else {
						if ((v32 == 0u32)) {
							v40 = (4294967295u32 as u64);
							v21 = v40;
							break 'b3;
						} else {
							v42 = 1u64.wrapping_shl(32u64 as u32);
							v44 = (v42 | ((v32 as u64)));
							v21 = v44;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v21;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf2dd06e85d67562(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v50: R<1>;
	let mut v55: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 15] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, 0u32);
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(splat(v34 as u32), v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, splat64((((v34 as u64)).wrapping_mul(4u64)) as u64));
						v50 = lda_u8(add64(a0, splat64(((v23.wrapping_add(8u32).wrapping_add(v34) as u64)) as u64)), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v55 = v34.wrapping_add(1u32);
							(v33, v34) = (v39, v55);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = i99becdc0c03eee39(cx, fp.wrapping_add(0), v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `rg_read`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf33a96f74d55d38(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	'b3: {
		v3 = k;
		v21 = add_r(a1, splat(24u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v21), 1);
		v25 = ceq_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v30 = ldg_u32_o(base_on(&v27, 0u64.wrapping_add((a0 as u64))), ix_on(v27, a2), 1);
		v32 = orr_r(v25, cne_r(v30, splat(5u32 as u32)));
		v33 = v32;
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(a2, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v34, v37), 1);
			v41 = and_r(v40, splat(255u32 as u32));
			v42 = cge_r(v41, splat(2u32 as u32));
			v46 = bsl_r(v34, ceq_r(and_r(v42, cle_r(v41, splat(5u32 as u32))), R([vdupq_n_u32(0); 1])), v32);
			v49 = v46;
			break 'b3;
		} else {
			v49 = v32;
			break 'b3;
		}
	}
	'b8: {
		v50 = v49;
		v51 = and_r(v3, v50);
		v52 = bic_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = add_r(a2, splat(32u32 as u32));
			v56 = add_r(v55, splat(16u32 as u32));
			v59 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v55), 1);
			v60 = ceq_r(v59, splat(2u32 as u32));
			v61 = v60;
			v62 = and_r(v52, v61);
			v63 = add_r(v55, splat(4u32 as u32));
			v66 = ldg_u32_o(base_on(&v62, 0u64.wrapping_add((a0 as u64))), ix_on(v62, v63), 1);
			v69 = and_r(v60, ceq_r(and_r(v66, splat(255u32 as u32)), v24));
			v70 = and_r(v69, splat(1));
			v73 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v56), 1);
			v74 = ceq_r(v73, splat(2u32 as u32));
			v75 = v74;
			v76 = and_r(v52, v75);
			v77 = add_r(v56, splat(4u32 as u32));
			v80 = ldg_u32_o(base_on(&v76, 0u64.wrapping_add((a0 as u64))), ix_on(v76, v77), 1);
			v86 = ceq_r(v70, and_r(and_r(v74, ceq_r(and_r(v80, splat(255u32 as u32)), v24)), splat(1)));
			v87 = and_r(v52, v86);
			v88 = orr_r(v51, v87);
			v89 = bic_r(v52, v88);
			v90 = any(&v89);
			if v90 {
				v95 = v69;
				v96 = bic_r(v89, v95);
				v97 = bsl_r(v96, v56, v55);
				v98 = bsl_r(v96, v55, v56);
				v101 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v98), 1);
				v102 = ceq_r(v101, splat(4u32 as u32));
				v104 = orr_r(v102, ceq_r(v101, splat(5u32 as u32)));
				v105 = v104;
				v106 = bic_r(v89, v105);
				v107 = ceq_r(v101, splat(2u32 as u32));
				v108 = v107;
				v109 = and_r(v106, v108);
				v110 = add_r(v98, splat(4u32 as u32));
				v113 = ldg_u32_o(base_on(&v109, 0u64.wrapping_add((a0 as u64))), ix_on(v109, v110), 1);
				v117 = orr_r(v104, and_r(v107, cne_r(and_r(v113, splat(255u32 as u32)), v24)));
				v118 = add_r(v97, splat(4u32 as u32));
				v121 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v118), 1);
				v123 = and_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v124 = ceq_r(v117, R([vdupq_n_u32(0); 1]));
				v125 = v124;
				v126 = bic_r(v89, v125);
				v127 = add_r(a1, splat(8u32 as u32));
				v130 = ldg_u32_o(base_on(&v126, 0u64.wrapping_add((a0 as u64))), ix_on(v126, v127), 1);
				v133 = orr_r(v124, cge_r(v123, v130));
				v134 = and_r(v89, v133);
				v135 = orr_r(v88, v134);
				v136 = bic_r(v89, v135);
				v137 = any(&v136);
				if v137 {
					v143 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v123))));
					v146 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v136, v143), 1);
					v147 = cne_r(v146, splat(1u32 as u32));
					v148 = v147;
					v149 = bic_r(v136, v148);
					v150 = add_r(a1, splat(28u32 as u32));
					v153 = ldg_u32_o(base_on(&v149, 0u64.wrapping_add((a0 as u64))), ix_on(v149, v150), 1);
					v158 = orr_r(v147, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v153.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v123.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)));
					v159 = and_r(v136, v158);
					v160 = orr_r(v135, v159);
					v161 = bic_r(v136, v160);
					v162 = any(&v161);
					if v162 {
						v165 = bic_r(v161, v95);
						(((a3 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v165, splat(1u32 as u32), splat(0u32 as u32)))[last(&v161)] as u32));
						(((a4 as u64)) as *mut u32).write_unaligned((words1(v123)[last(&v161)] as u32));
						v169 = bsl_r(v161, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v93 = v169;
						break 'b8;
					} else {
						v93 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v93 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			} else {
				v93 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v93 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v93;
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf4fd457544c9d21(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u64;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v176: u32;
	let mut v184: u32;
	let mut v197: R<1>;
	let mut v229: u32;
	let mut v193: u64;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v230: u64;
	let mut v231: u64;
	let mut v232: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u64;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v244: u32;
	let mut v246: u64;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v208: u32;
	let mut v212: u32;
	let mut v210: u32;
	let mut v221: u32;
	let mut v293: u32;
	let mut v213: u64;
	let mut v215: u64;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v294: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v301: u32;
	let mut v303: u32;
	let mut v305: u32;
	let mut v311: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v322: u32;
	let mut v327: u32;
	let mut v335: u32;
	v28 = k;
	v75 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (fp as u64).wrapping_add(7936);
	v78 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(24576), v28);
	v80 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = if762121b01fc084b(cx, fp.wrapping_add(24576), v28, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v87 = id2ad57e00e046617(cx, fp.wrapping_add(24576), v28, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v97 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v101 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v102 = (v101 != 0u32);
			if v102 {
				v109 = v102;
				break 'b5;
			} else {
				v106 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v107 = (v106 != 0u32);
				v109 = v107;
				break 'b5;
			}
		}
		if v109 {
			return ;
		} else {
			v114 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(16u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v28, v121);
			v123 = bic_r(v28, v122);
			v124 = any(&v123);
			if v124 {
				'b13: {
					v127 = (((v91.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v128 = icf4e1a1928d3c175(cx, fp.wrapping_add(24576), v123, v77, v127);
					v130 = (((v91.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v131 = icf4e1a1928d3c175(cx, fp.wrapping_add(24576), v123, v77, v130);
					v132 = (fp as u64).wrapping_add(20480);
					v134 = (((v91.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v135 = icf4e1a1928d3c175(cx, fp.wrapping_add(24576), v123, v77, v134);
					v136 = (fp as u64).wrapping_add(24832);
					core::ptr::write_bytes((v136 as u64) as *mut u8, 0, 16);
					(((v136 as u64)) as *mut u64).write_unaligned(v135);
					v139 = (fp as u64).wrapping_add(24840);
					v141 = (((v135.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v139 as u64)) as *mut u32).write_unaligned(v141);
					v143 = (fp as u64).wrapping_add(25600);
					core::ptr::copy((v136 as u64) as *const u8, (v143 as u64) as *mut u8, 16);
					v145 = (fp as u64).wrapping_add(20992);
					core::ptr::copy((v143 as u64) as *const u8, (v145 as u64) as *mut u8, 16);
					core::ptr::copy((v145 as u64) as *const u8, (v132 as u64) as *mut u8, 16);
					if v124 {
						v150 = 0u32;
						'l12: loop {
							v151 = (fp as u64).wrapping_add(21760);
							v153 = (((v131.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							v155 = v153.wrapping_sub(33u32).wrapping_add(v150);
							v156 = (fp as u64).wrapping_add(22528);
							i9224481ae554addf(cx, fp.wrapping_add(24576), v123, v131, v155);
							v158 = (fp as u64).wrapping_add(27136);
							core::ptr::copy((v158 as u64) as *const u8, (v156 as u64) as *mut u8, 24);
							core::ptr::copy((v156 as u64) as *const u8, (v151 as u64) as *mut u8, 24);
							v161 = i1e0bedc78813c78d(cx, fp.wrapping_add(24576), v123, v151);
							v162 = i132f08a6e4e03930(cx, fp.wrapping_add(24576), v123, v132, v151, v161);
							v166 = v128.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v150)) as u64)));
							v168 = ceq_r(v162, splat(4294967295u32 as u32));
							v169 = bic_r(v123, v168);
							(((v166 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v169, v162, splat(0u32 as u32)))[last(&v123)] as u32));
							if v124 {
								v176 = v150.wrapping_add(1u32);
								if v124 {
									if ((v176 < 33u32)) {
										v150 = v176;
										continue 'l12;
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
				}
				'b21: {
					if v124 {
						v184 = 0u32;
						'l20: loop {
							'b30: {
								if ((v184 != 0u32)) {
									if ((v184 != 111u32)) {
										'b39: {
											v193 = (fp as u64).wrapping_add(22016);
											if ((v184 < 111u32)) {
												v208 = v184.wrapping_sub(1u32);
												v212 = v208;
												break 'b39;
											} else {
												v210 = v184.wrapping_sub(2u32);
												v212 = v210;
												break 'b39;
											}
										}
										v213 = (fp as u64).wrapping_add(22784);
										i9224481ae554addf(cx, fp.wrapping_add(24576), v123, v131, v212);
										v215 = (fp as u64).wrapping_add(27136);
										core::ptr::copy((v215 as u64) as *const u8, (v213 as u64) as *mut u8, 24);
										core::ptr::copy((v213 as u64) as *const u8, (v193 as u64) as *mut u8, 24);
										v218 = i1e0bedc78813c78d(cx, fp.wrapping_add(24576), v123, v193);
										v219 = i132f08a6e4e03930(cx, fp.wrapping_add(24576), v123, v132, v193, v218);
										v197 = v219;
										break 'b30;
									} else {
										v197 = splat(4294967295u32 as u32);
										break 'b30;
									}
								} else {
									v197 = splat(4294967295u32 as u32);
									break 'b30;
								}
							}
							v201 = v128.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(v184)) as u64)));
							v203 = ceq_r(v197, splat(4294967295u32 as u32));
							v204 = bic_r(v123, v203);
							(((v201 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v204, v197, splat(0u32 as u32)))[last(&v123)] as u32));
							if v124 {
								v221 = v184.wrapping_add(1u32);
								if v124 {
									if ((v221 < 156u32)) {
										v184 = v221;
										continue 'l20;
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						}
					} else {
						break 'b21;
					}
				}
				'b32: {
					if v124 {
						v229 = 0u32;
						'l31: loop {
							'b43: {
								v230 = (fp as u64).wrapping_add(21760);
								v231 = v131.wrapping_add(332u64);
								v232 = (((v231 as u64)) as *const u32).read_unaligned();
								v235 = v232.wrapping_sub(33u32).wrapping_sub(83u32).wrapping_add(v229);
								v236 = (fp as u64).wrapping_add(22528);
								i9224481ae554addf(cx, fp.wrapping_add(24576), v123, v131, v235);
								v238 = (fp as u64).wrapping_add(27136);
								core::ptr::copy((v238 as u64) as *const u8, (v236 as u64) as *mut u8, 24);
								core::ptr::copy((v236 as u64) as *const u8, (v230 as u64) as *mut u8, 24);
								v241 = i1e0bedc78813c78d(cx, fp.wrapping_add(24576), v123, v230);
								v242 = i132f08a6e4e03930(cx, fp.wrapping_add(24576), v123, v132, v230, v241);
								v244 = 1232u32.wrapping_add(16u32.wrapping_mul(v229));
								v246 = v128.wrapping_add(((v244 as u64)));
								v248 = ceq_r(v242, splat(4294967295u32 as u32));
								v249 = bic_r(v123, v248);
								(((v246 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v249, v242, splat(0u32 as u32)))[last(&v123)] as u32));
								if v124 {
									v293 = 0u32;
									'l42: loop {
										v294 = v244.wrapping_add(4u32);
										v298 = v128.wrapping_add(((v294.wrapping_add(4u32.wrapping_mul(v293)) as u64)));
										v300 = (((v131.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v301 = (((v231 as u64)) as *const u32).read_unaligned();
										v303 = 336u32.wrapping_add(4u32.wrapping_mul(v300));
										v305 = v303.wrapping_add(4u32.wrapping_mul(v301));
										v311 = (((v131.wrapping_add(((v303.wrapping_add(4u32.wrapping_mul(v301.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v313 = v305.wrapping_add(v311).wrapping_add(3u32);
										v315 = (v313 & ((!3u32)));
										v322 = (((v131.wrapping_add(((v315.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v229).wrapping_add(v293))) as u64))) as u64)) as *const u32).read_unaligned();
										(((v298 as u64)) as *mut u32).write_unaligned(v322);
										if v124 {
											v327 = v293.wrapping_add(1u32);
											if v124 {
												if ((v327 < 3u32)) {
													v293 = v327;
													continue 'l42;
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								} else {
									break 'b43;
								}
							}
							if v124 {
								v335 = v229.wrapping_add(1u32);
								if v124 {
									if ((v335 < 83u32)) {
										v229 = v335;
										continue 'l31;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
					} else {
						break 'b32;
					}
				}
				(((v128.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(576u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v128.wrapping_add(588u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `scan_marked`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf997edfd2e319fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfa918bd8b88263f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = icf4e1a1928d3c175(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `own_alive`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idff00bf89aa13c1e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v21: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v21 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = sub_r(a1, splat(v10 as u32));
			v16 = i5a356d9d718bd6ab(cx, fp.wrapping_add(3584), v1, v11, v15);
			v17 = v16;
			v18 = and_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				v23 = icbf4c0f5f199c79a(cx, fp.wrapping_add(3584), v18, v11, v15);
				v25 = bsl_r(v18, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v23.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v16);
				v21 = v25;
				break 'b3;
			} else {
				v21 = v16;
				break 'b3;
			}
		}
	}
	return v21;
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie027b01b62e41b06(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v272: R<2>;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: R<2>;
	let mut v35: R<2>;
	let mut v36: i64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: R<2>;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v279: u64;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v280: u64;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v133: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v179: R<2>;
	let mut v183: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v186: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	v4 = k;
	v272 = fla((fp as u64).wrapping_add(0), 4);
	v273 = (fp as u64).wrapping_add(0);
	v274 = a1.wrapping_sub(v273);
	v275 = add64(v272, splat64(v274 as u64));
	v35 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v4);
	v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	v37 = fla((fp as u64).wrapping_add(13056), 88);
	v38 = add64(v37, splat64(40u64 as u64));
	v39 = (!0u64);
	v40 = (fp as u64).wrapping_add(22016);
	v41 = v40.wrapping_add(0u64);
	(((v41 as u64)) as *mut u64).write_unaligned(v39);
	v43 = v40.wrapping_add(8u64);
	(((v43 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v45 = (fp as u64).wrapping_add(15872);
	core::ptr::copy((v40 as u64) as *const u8, (v45 as u64) as *mut u8, 16);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v45 as u64); 16], &v4, 16);
	v48 = add64(v37, splat64(56u64 as u64));
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	(((v43 as u64)) as *mut i64).write_unaligned(v36);
	v51 = (fp as u64).wrapping_add(16384);
	core::ptr::copy((v40 as u64) as *const u8, (v51 as u64) as *mut u8, 16);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v51 as u64); 16], &v4, 16);
	v54 = add64(v275, splat64(640u64 as u64));
	v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
	(v57, v58, v59, v60, v61, v62, v63, v64) = (v4, 0u32, splat64(0u64 as u64), splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v36 as u64), splat64(v36 as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v65 = any(&v57);
			if v65 {
				v79 = v58.wrapping_mul(128u32);
				v80 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
				v82 = clt_r(splat(v79 as u32), v80);
				v83 = and_r(v57, v82);
				v84 = any(&v83);
				if v84 {
					v88 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(16 * r))));
					v90 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(16 * r))));
					v92 = add_r(v88, mul_r(splat(v58 as u32), v90));
					v93 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
					v94 = sub_r(v93, splat(v79 as u32));
					v96 = clt_r(splat(128u32 as u32), v94);
					v97 = bic_r(v83, v96);
					v98 = bsl_r(v97, v94, splat(128u32 as u32));
					v101 = lda_u64(add64(v35, cat_w(v92, R([vdupq_n_u32(0); 1]))), v83);
					v105 = lda_u64(add64(v35, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					v106 = fla((fp as u64).wrapping_add(18432), 4);
					v279 = (fp as u64).wrapping_add(18432);
					v110 = lda_u64(add64(v35, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					{ let v: R<2> = v110; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v83, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v83, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v112 = fla((fp as u64).wrapping_add(18688), 4);
					v116 = lda_u64(add64(v35, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					{ let v: R<2> = v116; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v83, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v83, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v118 = fla((fp as u64).wrapping_add(18944), 4);
					v280 = (fp as u64).wrapping_add(18944);
					v122 = lda_u64(add64(v35, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					{ let v: R<2> = v122; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v83, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v83, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v124 = fla((fp as u64).wrapping_add(19200), 4);
					v128 = lda_u64(add64(v35, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					{ let v: R<2> = v128; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v83, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v83, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v133 = lda_u32(add64(v35, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					sta_u64(add64(v35, cat_w(add_r(v92, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v83, v59);
					sta_u32(add64(v35, cat_w(add_r(v92, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v83, v60);
					v143 = lt64s(v101, v61);
					v144 = bic_r(v83, v143);
					v146 = bsl_w(v83, bsl_w(v144, v61, v101), v61);
					v148 = lt64s(v62, v105);
					v149 = bic_r(v83, v148);
					v151 = bsl_w(v83, bsl_w(v149, v62, v105), v62);
					v153 = lt64s(v63, v101);
					v154 = bic_r(v83, v153);
					v156 = bsl_w(v83, bsl_w(v154, v63, v101), v63);
					v157 = fla((fp as u64).wrapping_add(19712), 16);
					i3af76263a9372fd1(cx, fp.wrapping_add(21504), v83, v38, v279);
					v159 = fla((fp as u64).wrapping_add(23040), 16);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(23040), &v83, 16);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((fp as u64).wrapping_add(19712), iota(0), 16), &v83, 16);
					v162 = fla((fp as u64).wrapping_add(20224), 16);
					ifc3af48a783fa38b(cx, fp.wrapping_add(21504), v83, v48, v280);
					cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(23040), &v83, 16);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((fp as u64).wrapping_add(20224), iota(0), 16), &v83, 16);
					v168 = bsl_r(v83, add_r(v60, and_r(v133, splat(65535u32 as u32))), v60);
					v169 = cat_w(v98, R([vdupq_n_u32(0); 1]));
					v170 = v105;
					v172 = sub64(v170, v101);
					v173 = { let w0 = l64(v172); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v179 = bsl_w(v83, add64(v59, mul64(v169, cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v173))), R([vdupq_n_u32(0); 1])))), v59);
					v183 = bsl_r(v83, orr_r(v64, cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v64);
					if v84 {
						v186 = v58.wrapping_add(1u32);
						(v57, v58, v59, v60, v61, v62, v63, v64) = (v83, v186, v179, v168, v146, v151, v156, v183);
						continue 'l1;
					} else {
						(v67, v68, v69, v70, v71, v72) = (v146, v151, v179, v168, v156, v183);
						break 'b6;
					}
				} else {
					(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
					break 'b6;
				}
			} else {
				(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
				break 'b6;
			}
		}
		'b11: {
			v73 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
			v75 = ceq_r(v73, splat(0u32 as u32));
			v76 = bic_r(v4, v75);
			v77 = any(&v76);
			if v77 {
				v189 = i4dac367be1100a71(cx, fp.wrapping_add(21504), v76, a0, a1, splat(0u32 as u32));
				v190 = bsl_w(v76, v189, splat64((0i64 as i64) as u64));
				v193 = v190;
				break 'b11;
			} else {
				v193 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			v194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
			v196 = ceq_r(v194, splat(0u32 as u32));
			v197 = bic_r(v4, v196);
			v198 = any(&v197);
			if v198 {
				v200 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
				v202 = i4dac367be1100a71(cx, fp.wrapping_add(21504), v197, a0, a1, sub_r(v200, splat(1u32 as u32)));
				v203 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
				v204 = id93dd2edec1c2a32(cx, fp.wrapping_add(21504), v197, v193, v202, v203);
				v205 = bsl_w(v197, v204, splat64((0i64 as i64) as u64));
				v208 = v205;
				break 'b14;
			} else {
				v208 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64_o(add64(v35, cat_w(a2, R([vdupq_n_u32(0); 1]))), v4, v67);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v68);
		v218 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
		v219 = fla((fp as u64).wrapping_add(13096), 88);
		v220 = ld_u64(((fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64_o(v218, v4, v220);
		v224 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
		v225 = fla((fp as u64).wrapping_add(13104), 88);
		v226 = ld_u64(((fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64_o(v224, v4, v226);
		v230 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
		v231 = fla((fp as u64).wrapping_add(13112), 88);
		v232 = ld_u64(((fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64_o(v230, v4, v232);
		v236 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
		v237 = fla((fp as u64).wrapping_add(13120), 88);
		v238 = ld_u64(((fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64_o(v236, v4, v238);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v69);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v70);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v55);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v71);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v193);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v208);
		v266 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
		v267 = v72;
		v268 = bic_r(v4, v267);
		sta_u32_o(v266, v4, bsl_r(v268, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `phase_gone`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0407dbeb46b475e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	'b3: {
		v2 = k;
		v16 = lda_u64(a1, v2);
		v17 = lda_u64(a1, v2);
		v19 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v21 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v23 = lda_u32_o(add64(v17, splat64(28u64 as u64)), v2);
		v25 = cne_r(v23, splat(0u32 as u32));
		v26 = bic_r(v2, v25);
		v27 = bsl_r(v26, v19, v21);
		v32 = lda_u32_o(add64(v16, cat_w(add_r(v27, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v32);
		v40 = lda_u32_o(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 1]))), v2);
		v41 = fla((fp as u64).wrapping_add(10496), 4);
		v42 = (l64(a1)[first(&v2) & 15] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			ia6ca81a30f921ddd(cx, fp.wrapping_add(12288), v2, a1, v40);
			v49 = fla((fp as u64).wrapping_add(15360), 4);
			cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		} else {
			ib4ebe1e5e8977e0f(cx, fp.wrapping_add(12288), v2, v42, v40);
			v53 = fla((fp as u64).wrapping_add(15360), 4);
			cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		}
	}
	v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r))));
	v59 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(16 * r))));
	v61 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r))));
	v62 = sub_r(a3, v57);
	v64 = cge_r(v62, v59);
	v65 = and_r(v2, v64);
	v66 = bic_r(v2, v65);
	v67 = any(&v66);
	if v67 {
		v69 = add64(a2, splat64(352u64 as u64));
		v70 = lda_u64(v69, v66);
		v71 = lo::<1, 2>(v70);
		v72 = add_r(v61, v62);
		v73 = ib8a6db4a1a9c5125(cx, fp.wrapping_add(12288), v66, a0, a1, v57);
		v74 = add_r(v71, splat(40u32 as u32));
		v76 = i2d39143cbd07eaf5(cx, fp.wrapping_add(14336), v66, a2, v74, v72, 0u32, v73);
		v77 = lda_u64(v69, v66);
		v78 = lo::<1, 2>(v77);
		v79 = lda_u64(a1, v66);
		v81 = lda_u32(add64(a1, splat64(44u64 as u64)), v66);
		v85 = lda_u32_o(add64(v79, cat_w(add_r(v81, v36), R([vdupq_n_u32(0); 1]))), v66);
		v86 = add_r(v78, splat(40u32 as u32));
		v88 = i2d39143cbd07eaf5(cx, fp.wrapping_add(14336), v66, a2, v86, v72, 1u32, cat_w(v85, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie050417742eee10c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v25);
	v27 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v27, 1, v0, splat(a3 as u32));
	return ;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie09ae8f586bff54b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v26: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v27: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v9 = (v8 == 4294967295u32);
		if v9 {
			v13 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b8: {
				if v9 {
					v26 = 0u32;
					break 'b8;
				} else {
					v19 = (fp as u64).wrapping_add(13568);
					iee9670ae01b24017(cx, fp.wrapping_add(16896), v0, a0, v8);
					v21 = (fp as u64).wrapping_add(25600);
					core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
					v24 = (((v19.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v26 = v24;
					break 'b8;
				}
			}
			v27 = cge_r(a1, splat(v26 as u32));
			v13 = v27;
			break 'b3;
		}
	}
	'b9: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v29 = i238d812b1e9234c0(cx, fp.wrapping_add(7680), v15, a0, v8, a1);
			v31 = bsl_r(v15, ceq_r(v29, R([vdupq_n_u32(0); 1])), v13);
			v34 = v31;
			break 'b9;
		} else {
			v34 = v13;
			break 'b9;
		}
	}
	v35 = v34;
	v36 = and_r(v0, v35);
	v37 = bic_r(v0, v36);
	return bsl_r(v37, a1, splat(4294967295u32 as u32));
}

