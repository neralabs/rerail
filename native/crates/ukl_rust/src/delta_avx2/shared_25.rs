//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_digests_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i681662b9a554dcbd(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u64;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i2a65e354c8445799(cx, fp.wrapping_add(46080), v7);
	v56 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(46080), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(46080), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(27648);
			i4eb7eb87f00c4840(cx, fp.wrapping_add(46080), v7, v53, v67, v70, false);
			v125 = (fp as u64).wrapping_add(65536);
			core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
			core::ptr::copy((v125 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v130 = (fp as u64).wrapping_add(34304);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i66e97e4abdc83e73(cx, fp.wrapping_add(46080), v7, v53, v132);
			v134 = (fp as u64).wrapping_add(36352);
			i2aad52c6f8475174(cx, fp.wrapping_add(46080), v7, v133, v129);
			v136 = (fp as u64).wrapping_add(49152);
			core::ptr::copy((v136 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i66e97e4abdc83e73(cx, fp.wrapping_add(46080), v7, v53, v139);
			v141 = (fp as u64).wrapping_add(38656);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i66e97e4abdc83e73(cx, fp.wrapping_add(46080), v7, v53, v143);
			v145 = (fp as u64).wrapping_add(46080);
			core::ptr::copy((v130 as u64) as *const u8, (v145 as u64) as *mut u8, 64);
			v147 = (((v145 as u64)) as *const u64).read_unaligned();
			v149 = (((v147.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = (fp as u64).wrapping_add(41984);
			i1118af07ee5db4a2(cx, fp.wrapping_add(46080), v7, v144, v122, v149);
			v152 = (fp as u64).wrapping_add(71680);
			core::ptr::copy((v152 as u64) as *const u8, (v141 as u64) as *mut u8, 104);
			i96d8d40701160042(cx, fp.wrapping_add(46080), v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i681b3eca117dc780(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v40: R<1>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v138: R<1>;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: u64;
	let mut v151: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u64;
	let mut v295: u32;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v337: u32;
	let mut v338: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v345: u32;
	let mut v346: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v353: u32;
	let mut v354: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: u32;
	let mut v394: u64;
	let mut v397: u32;
	let mut v398: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v413: u32;
	let mut v414: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v421: u32;
	let mut v422: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v438: u32;
	let mut v443: u64;
	let mut v444: u32;
	let mut v445: u64;
	let mut v448: u32;
	let mut v449: u64;
	let mut v452: u32;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v460: u32;
	let mut v461: u64;
	let mut v464: u32;
	let mut v465: u64;
	let mut v468: u32;
	let mut v469: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v516: u32;
	let mut v517: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v524: u32;
	let mut v525: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v552: u32;
	let mut v553: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v560: u32;
	let mut v561: u64;
	let mut v564: u32;
	let mut v565: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v572: u32;
	let mut v573: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v577: u64;
	let mut v581: u32;
	let mut v586: u64;
	let mut v587: u32;
	let mut v588: u64;
	let mut v591: u32;
	let mut v592: u64;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: u32;
	let mut v620: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: u32;
	let mut v632: u64;
	let mut v635: u32;
	let mut v636: u64;
	let mut v639: u32;
	let mut v640: u64;
	let mut v643: u32;
	let mut v644: u64;
	let mut v647: u32;
	let mut v648: u64;
	let mut v651: u32;
	let mut v652: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v675: u32;
	let mut v676: u64;
	let mut v679: u32;
	let mut v680: u64;
	let mut v683: u32;
	let mut v684: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v691: u32;
	let mut v692: u64;
	let mut v695: u32;
	let mut v696: u64;
	let mut v699: u32;
	let mut v700: u64;
	let mut v703: u32;
	let mut v704: u64;
	let mut v707: u32;
	let mut v708: u64;
	let mut v711: u32;
	let mut v712: u64;
	let mut v715: u32;
	let mut v716: u64;
	let mut v717: u32;
	let mut v718: u64;
	let mut v720: u64;
	let mut v724: u32;
	let mut v729: u64;
	let mut v730: u32;
	let mut v731: u64;
	let mut v734: u32;
	let mut v735: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v860: u32;
	let mut v861: u64;
	let mut v863: u64;
	let mut v867: u32;
	let mut v872: u64;
	let mut v873: u32;
	let mut v874: u64;
	let mut v877: u32;
	let mut v878: u64;
	let mut v881: u32;
	let mut v882: u64;
	let mut v885: u32;
	let mut v886: u64;
	let mut v889: u32;
	let mut v890: u64;
	let mut v893: u32;
	let mut v894: u64;
	let mut v897: u32;
	let mut v898: u64;
	let mut v901: u32;
	let mut v902: u64;
	let mut v905: u32;
	let mut v906: u64;
	let mut v909: u32;
	let mut v910: u64;
	let mut v913: u32;
	let mut v914: u64;
	let mut v917: u32;
	let mut v918: u64;
	let mut v921: u32;
	let mut v922: u64;
	let mut v925: u32;
	let mut v926: u64;
	let mut v929: u32;
	let mut v930: u64;
	let mut v933: u32;
	let mut v934: u64;
	let mut v937: u32;
	let mut v938: u64;
	let mut v941: u32;
	let mut v942: u64;
	let mut v945: u32;
	let mut v946: u64;
	let mut v949: u32;
	let mut v950: u64;
	let mut v953: u32;
	let mut v954: u64;
	let mut v957: u32;
	let mut v958: u64;
	let mut v961: u32;
	let mut v962: u64;
	let mut v965: u32;
	let mut v966: u64;
	let mut v969: u32;
	let mut v970: u64;
	let mut v973: u32;
	let mut v974: u64;
	let mut v977: u32;
	let mut v978: u64;
	let mut v981: u32;
	let mut v982: u64;
	let mut v985: u32;
	let mut v986: u64;
	let mut v989: u32;
	let mut v990: u64;
	let mut v993: u32;
	let mut v994: u64;
	let mut v997: u32;
	let mut v998: u64;
	let mut v1001: u32;
	let mut v1002: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1006: u64;
	let mut v1010: u32;
	let mut v1015: u64;
	let mut v1016: u32;
	let mut v1017: u64;
	let mut v1020: u32;
	let mut v1021: u64;
	let mut v1024: u32;
	let mut v1025: u64;
	let mut v1028: u32;
	let mut v1029: u64;
	let mut v1032: u32;
	let mut v1033: u64;
	let mut v1036: u32;
	let mut v1037: u64;
	let mut v1040: u32;
	let mut v1041: u64;
	let mut v1044: u32;
	let mut v1045: u64;
	let mut v1048: u32;
	let mut v1049: u64;
	let mut v1052: u32;
	let mut v1053: u64;
	let mut v1056: u32;
	let mut v1057: u64;
	let mut v1060: u32;
	let mut v1061: u64;
	let mut v1064: u32;
	let mut v1065: u64;
	let mut v1068: u32;
	let mut v1069: u64;
	let mut v1072: u32;
	let mut v1073: u64;
	let mut v1076: u32;
	let mut v1077: u64;
	let mut v1080: u32;
	let mut v1081: u64;
	let mut v1084: u32;
	let mut v1085: u64;
	let mut v1088: u32;
	let mut v1089: u64;
	let mut v1092: u32;
	let mut v1093: u64;
	let mut v1096: u32;
	let mut v1097: u64;
	let mut v1100: u32;
	let mut v1101: u64;
	let mut v1104: u32;
	let mut v1105: u64;
	let mut v1108: u32;
	let mut v1109: u64;
	let mut v1112: u32;
	let mut v1113: u64;
	let mut v1116: u32;
	let mut v1117: u64;
	let mut v1120: u32;
	let mut v1121: u64;
	let mut v1124: u32;
	let mut v1125: u64;
	let mut v1128: u32;
	let mut v1129: u64;
	let mut v1132: u32;
	let mut v1133: u64;
	let mut v1136: u32;
	let mut v1137: u64;
	let mut v1140: u32;
	let mut v1141: u64;
	let mut v1144: u32;
	let mut v1145: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1149: u64;
	let mut v1153: u32;
	let mut v1158: u64;
	let mut v1159: u32;
	let mut v1160: u64;
	let mut v1163: u32;
	let mut v1164: u64;
	let mut v1167: u32;
	let mut v1168: u64;
	let mut v1171: u32;
	let mut v1172: u64;
	let mut v1175: u32;
	let mut v1176: u64;
	let mut v1179: u32;
	let mut v1180: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1187: u32;
	let mut v1188: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1195: u32;
	let mut v1196: u64;
	let mut v1199: u32;
	let mut v1200: u64;
	let mut v1203: u32;
	let mut v1204: u64;
	let mut v1207: u32;
	let mut v1208: u64;
	let mut v1211: u32;
	let mut v1212: u64;
	let mut v1215: u32;
	let mut v1216: u64;
	let mut v1219: u32;
	let mut v1220: u64;
	let mut v1223: u32;
	let mut v1224: u64;
	let mut v1227: u32;
	let mut v1228: u64;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1235: u32;
	let mut v1236: u64;
	let mut v1239: u32;
	let mut v1240: u64;
	let mut v1243: u32;
	let mut v1244: u64;
	let mut v1247: u32;
	let mut v1248: u64;
	let mut v1251: u32;
	let mut v1252: u64;
	let mut v1255: u32;
	let mut v1256: u64;
	let mut v1259: u32;
	let mut v1260: u64;
	let mut v1263: u32;
	let mut v1264: u64;
	let mut v1267: u32;
	let mut v1268: u64;
	let mut v1271: u32;
	let mut v1272: u64;
	let mut v1275: u32;
	let mut v1276: u64;
	let mut v1279: u32;
	let mut v1280: u64;
	let mut v1283: u32;
	let mut v1284: u64;
	let mut v1287: u32;
	let mut v1288: u64;
	let mut v1289: u32;
	let mut v1290: u64;
	let mut v1292: u64;
	v40 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (fp as u64).wrapping_add(7936);
	v97 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v40);
	v99 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v99 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v103 = (((v97.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v104 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v40, a27);
	if ((v104 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v108 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v40, v104);
			v112 = a1.wrapping_add((((v104.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v115 = a2.wrapping_add(((v104.wrapping_mul(v94) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = a4.wrapping_add(v121);
			v123 = a5.wrapping_add(v121);
			v125 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v126 = (v125 != 0u32);
			if v126 {
				v133 = v126;
				break 'b5;
			} else {
				v130 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v131 = (v130 != 0u32);
				v133 = v131;
				break 'b5;
			}
		}
		if v133 {
			return ;
		} else {
			v138 = add_r(splat(a27.wrapping_sub(v108).wrapping_mul(8u32) as u32), a28);
			v143 = (((v122.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v145 = cge_r(v138, splat(v143 as u32));
			v146 = and_r(v40, v145);
			v147 = bic_r(v40, v146);
			v148 = any(&v147);
			if v148 {
				'b12: {
					v150 = v115.wrapping_add(16u64);
					v151 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v151.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v157 = v112.wrapping_add(16u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v158);
						(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v162 = (((v157 as u64)) as *const u32).read_unaligned();
						v163 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v162);
						(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v166 = (((v157 as u64)) as *const u32).read_unaligned();
						v167 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v166);
						(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v170 = (((v157 as u64)) as *const u32).read_unaligned();
						v171 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v170);
						(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v174 = (((v157 as u64)) as *const u32).read_unaligned();
						v175 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v174);
						(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v178 = (((v157 as u64)) as *const u32).read_unaligned();
						v179 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v178);
						(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v182 = (((v157 as u64)) as *const u32).read_unaligned();
						v183 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v182);
						(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v186 = (((v157 as u64)) as *const u32).read_unaligned();
						v187 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v186);
						(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v190 = (((v157 as u64)) as *const u32).read_unaligned();
						v191 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v190);
						(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v194 = (((v157 as u64)) as *const u32).read_unaligned();
						v195 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v194);
						(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v198 = (((v157 as u64)) as *const u32).read_unaligned();
						v199 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v198);
						(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v202 = (((v157 as u64)) as *const u32).read_unaligned();
						v203 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v202);
						(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v206 = (((v157 as u64)) as *const u32).read_unaligned();
						v207 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v206);
						(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v210 = (((v157 as u64)) as *const u32).read_unaligned();
						v211 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v210);
						(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v214 = (((v157 as u64)) as *const u32).read_unaligned();
						v215 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v214);
						(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v218 = (((v157 as u64)) as *const u32).read_unaligned();
						v219 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v218);
						(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v222 = (((v157 as u64)) as *const u32).read_unaligned();
						v223 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v222);
						(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v226 = (((v157 as u64)) as *const u32).read_unaligned();
						v227 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v226);
						(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v230 = (((v157 as u64)) as *const u32).read_unaligned();
						v231 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v230);
						(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v234 = (((v157 as u64)) as *const u32).read_unaligned();
						v235 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v234);
						(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v238 = (((v157 as u64)) as *const u32).read_unaligned();
						v239 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v238);
						(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v242 = (((v157 as u64)) as *const u32).read_unaligned();
						v243 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v242);
						(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v246 = (((v157 as u64)) as *const u32).read_unaligned();
						v247 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v246);
						(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v250 = (((v157 as u64)) as *const u32).read_unaligned();
						v251 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v250);
						(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v254 = (((v157 as u64)) as *const u32).read_unaligned();
						v255 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v254);
						(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v258 = (((v157 as u64)) as *const u32).read_unaligned();
						v259 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v258);
						(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v262 = (((v157 as u64)) as *const u32).read_unaligned();
						v263 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v262);
						(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v266 = (((v157 as u64)) as *const u32).read_unaligned();
						v267 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v266);
						(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v270 = (((v157 as u64)) as *const u32).read_unaligned();
						v271 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v270);
						(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v274 = (((v157 as u64)) as *const u32).read_unaligned();
						v275 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v274);
						(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v278 = (((v157 as u64)) as *const u32).read_unaligned();
						v279 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v278);
						(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v282 = (((v157 as u64)) as *const u32).read_unaligned();
						v283 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v282);
						(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v286 = (((v157 as u64)) as *const u32).read_unaligned();
						v287 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v286);
						v288 = (((v157 as u64)) as *const u32).read_unaligned();
						v289 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v147, v103, v288);
						v291 = (((v289.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						ib78334173cac7cf7(cx, fp.wrapping_add(20480), v147, v287, v291);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v295 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v295.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v300 = v112.wrapping_add(20u64);
						v301 = (((v300 as u64)) as *const u32).read_unaligned();
						v302 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v301);
						(((v302.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v305 = (((v300 as u64)) as *const u32).read_unaligned();
						v306 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v305);
						(((v306.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v309 = (((v300 as u64)) as *const u32).read_unaligned();
						v310 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v309);
						(((v310.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v313 = (((v300 as u64)) as *const u32).read_unaligned();
						v314 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v313);
						(((v314.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v317 = (((v300 as u64)) as *const u32).read_unaligned();
						v318 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v317);
						(((v318.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v321 = (((v300 as u64)) as *const u32).read_unaligned();
						v322 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v321);
						(((v322.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v325 = (((v300 as u64)) as *const u32).read_unaligned();
						v326 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v325);
						(((v326.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v329 = (((v300 as u64)) as *const u32).read_unaligned();
						v330 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v329);
						(((v330.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v333 = (((v300 as u64)) as *const u32).read_unaligned();
						v334 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v333);
						(((v334.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v337 = (((v300 as u64)) as *const u32).read_unaligned();
						v338 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v337);
						(((v338.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v341 = (((v300 as u64)) as *const u32).read_unaligned();
						v342 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v341);
						(((v342.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v345 = (((v300 as u64)) as *const u32).read_unaligned();
						v346 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v345);
						(((v346.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v349 = (((v300 as u64)) as *const u32).read_unaligned();
						v350 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v349);
						(((v350.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v353 = (((v300 as u64)) as *const u32).read_unaligned();
						v354 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v353);
						(((v354.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v357 = (((v300 as u64)) as *const u32).read_unaligned();
						v358 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v357);
						(((v358.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v361 = (((v300 as u64)) as *const u32).read_unaligned();
						v362 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v361);
						(((v362.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v365 = (((v300 as u64)) as *const u32).read_unaligned();
						v366 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v365);
						(((v366.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v369 = (((v300 as u64)) as *const u32).read_unaligned();
						v370 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v369);
						(((v370.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v373 = (((v300 as u64)) as *const u32).read_unaligned();
						v374 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v373);
						(((v374.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v377 = (((v300 as u64)) as *const u32).read_unaligned();
						v378 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v377);
						(((v378.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v381 = (((v300 as u64)) as *const u32).read_unaligned();
						v382 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v381);
						(((v382.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v385 = (((v300 as u64)) as *const u32).read_unaligned();
						v386 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v385);
						(((v386.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v389 = (((v300 as u64)) as *const u32).read_unaligned();
						v390 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v389);
						(((v390.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v393 = (((v300 as u64)) as *const u32).read_unaligned();
						v394 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v393);
						(((v394.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v397 = (((v300 as u64)) as *const u32).read_unaligned();
						v398 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v397);
						(((v398.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v401 = (((v300 as u64)) as *const u32).read_unaligned();
						v402 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v401);
						(((v402.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v405 = (((v300 as u64)) as *const u32).read_unaligned();
						v406 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v405);
						(((v406.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v409 = (((v300 as u64)) as *const u32).read_unaligned();
						v410 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v409);
						(((v410.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v413 = (((v300 as u64)) as *const u32).read_unaligned();
						v414 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v413);
						(((v414.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v417 = (((v300 as u64)) as *const u32).read_unaligned();
						v418 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v417);
						(((v418.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v421 = (((v300 as u64)) as *const u32).read_unaligned();
						v422 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v421);
						(((v422.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v425 = (((v300 as u64)) as *const u32).read_unaligned();
						v426 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v425);
						(((v426.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v429 = (((v300 as u64)) as *const u32).read_unaligned();
						v430 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v429);
						v431 = (((v300 as u64)) as *const u32).read_unaligned();
						v432 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v147, v103, v431);
						v434 = (((v432.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						ib78334173cac7cf7(cx, fp.wrapping_add(20480), v147, v430, v434);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v438 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v438.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v443 = v112.wrapping_add(24u64);
						v444 = (((v443 as u64)) as *const u32).read_unaligned();
						v445 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v444);
						(((v445.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v448 = (((v443 as u64)) as *const u32).read_unaligned();
						v449 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v448);
						(((v449.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v452 = (((v443 as u64)) as *const u32).read_unaligned();
						v453 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v452);
						(((v453.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v456 = (((v443 as u64)) as *const u32).read_unaligned();
						v457 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v456);
						(((v457.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v460 = (((v443 as u64)) as *const u32).read_unaligned();
						v461 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v460);
						(((v461.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v464 = (((v443 as u64)) as *const u32).read_unaligned();
						v465 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v464);
						(((v465.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v468 = (((v443 as u64)) as *const u32).read_unaligned();
						v469 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v468);
						(((v469.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v472 = (((v443 as u64)) as *const u32).read_unaligned();
						v473 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v472);
						(((v473.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v476 = (((v443 as u64)) as *const u32).read_unaligned();
						v477 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v476);
						(((v477.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v480 = (((v443 as u64)) as *const u32).read_unaligned();
						v481 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v480);
						(((v481.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v484 = (((v443 as u64)) as *const u32).read_unaligned();
						v485 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v484);
						(((v485.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v488 = (((v443 as u64)) as *const u32).read_unaligned();
						v489 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v488);
						(((v489.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v492 = (((v443 as u64)) as *const u32).read_unaligned();
						v493 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v492);
						(((v493.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v496 = (((v443 as u64)) as *const u32).read_unaligned();
						v497 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v496);
						(((v497.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v500 = (((v443 as u64)) as *const u32).read_unaligned();
						v501 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v500);
						(((v501.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v504 = (((v443 as u64)) as *const u32).read_unaligned();
						v505 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v504);
						(((v505.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v508 = (((v443 as u64)) as *const u32).read_unaligned();
						v509 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v508);
						(((v509.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v512 = (((v443 as u64)) as *const u32).read_unaligned();
						v513 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v512);
						(((v513.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v516 = (((v443 as u64)) as *const u32).read_unaligned();
						v517 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v516);
						(((v517.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v520 = (((v443 as u64)) as *const u32).read_unaligned();
						v521 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v520);
						(((v521.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v524 = (((v443 as u64)) as *const u32).read_unaligned();
						v525 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v524);
						(((v525.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v528 = (((v443 as u64)) as *const u32).read_unaligned();
						v529 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v528);
						(((v529.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v532 = (((v443 as u64)) as *const u32).read_unaligned();
						v533 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v532);
						(((v533.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v536 = (((v443 as u64)) as *const u32).read_unaligned();
						v537 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v536);
						(((v537.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v540 = (((v443 as u64)) as *const u32).read_unaligned();
						v541 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v540);
						(((v541.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v544 = (((v443 as u64)) as *const u32).read_unaligned();
						v545 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v544);
						(((v545.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v548 = (((v443 as u64)) as *const u32).read_unaligned();
						v549 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v548);
						(((v549.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v552 = (((v443 as u64)) as *const u32).read_unaligned();
						v553 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v552);
						(((v553.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v556 = (((v443 as u64)) as *const u32).read_unaligned();
						v557 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v556);
						(((v557.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v560 = (((v443 as u64)) as *const u32).read_unaligned();
						v561 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v560);
						(((v561.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v564 = (((v443 as u64)) as *const u32).read_unaligned();
						v565 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v564);
						(((v565.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v568 = (((v443 as u64)) as *const u32).read_unaligned();
						v569 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v568);
						(((v569.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v572 = (((v443 as u64)) as *const u32).read_unaligned();
						v573 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v572);
						v574 = (((v443 as u64)) as *const u32).read_unaligned();
						v575 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v147, v103, v574);
						v577 = (((v575.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						ib78334173cac7cf7(cx, fp.wrapping_add(20480), v147, v573, v577);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v581 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v581.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v586 = v112.wrapping_add(28u64);
						v587 = (((v586 as u64)) as *const u32).read_unaligned();
						v588 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v587);
						(((v588.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v591 = (((v586 as u64)) as *const u32).read_unaligned();
						v592 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v591);
						(((v592.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v595 = (((v586 as u64)) as *const u32).read_unaligned();
						v596 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v595);
						(((v596.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v599 = (((v586 as u64)) as *const u32).read_unaligned();
						v600 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v599);
						(((v600.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v603 = (((v586 as u64)) as *const u32).read_unaligned();
						v604 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v603);
						(((v604.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v607 = (((v586 as u64)) as *const u32).read_unaligned();
						v608 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v607);
						(((v608.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v611 = (((v586 as u64)) as *const u32).read_unaligned();
						v612 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v611);
						(((v612.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v615 = (((v586 as u64)) as *const u32).read_unaligned();
						v616 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v615);
						(((v616.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v619 = (((v586 as u64)) as *const u32).read_unaligned();
						v620 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v619);
						(((v620.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v623 = (((v586 as u64)) as *const u32).read_unaligned();
						v624 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v623);
						(((v624.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v627 = (((v586 as u64)) as *const u32).read_unaligned();
						v628 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v627);
						(((v628.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v631 = (((v586 as u64)) as *const u32).read_unaligned();
						v632 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v631);
						(((v632.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v635 = (((v586 as u64)) as *const u32).read_unaligned();
						v636 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v635);
						(((v636.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v639 = (((v586 as u64)) as *const u32).read_unaligned();
						v640 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v639);
						(((v640.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v643 = (((v586 as u64)) as *const u32).read_unaligned();
						v644 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v643);
						(((v644.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v647 = (((v586 as u64)) as *const u32).read_unaligned();
						v648 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v647);
						(((v648.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v651 = (((v586 as u64)) as *const u32).read_unaligned();
						v652 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v651);
						(((v652.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v655 = (((v586 as u64)) as *const u32).read_unaligned();
						v656 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v655);
						(((v656.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v659 = (((v586 as u64)) as *const u32).read_unaligned();
						v660 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v659);
						(((v660.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v663 = (((v586 as u64)) as *const u32).read_unaligned();
						v664 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v663);
						(((v664.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v667 = (((v586 as u64)) as *const u32).read_unaligned();
						v668 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v667);
						(((v668.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v671 = (((v586 as u64)) as *const u32).read_unaligned();
						v672 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v671);
						(((v672.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v675 = (((v586 as u64)) as *const u32).read_unaligned();
						v676 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v675);
						(((v676.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v679 = (((v586 as u64)) as *const u32).read_unaligned();
						v680 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v679);
						(((v680.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v683 = (((v586 as u64)) as *const u32).read_unaligned();
						v684 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v683);
						(((v684.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v687 = (((v586 as u64)) as *const u32).read_unaligned();
						v688 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v687);
						(((v688.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v691 = (((v586 as u64)) as *const u32).read_unaligned();
						v692 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v691);
						(((v692.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v695 = (((v586 as u64)) as *const u32).read_unaligned();
						v696 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v695);
						(((v696.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v699 = (((v586 as u64)) as *const u32).read_unaligned();
						v700 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v699);
						(((v700.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v703 = (((v586 as u64)) as *const u32).read_unaligned();
						v704 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v703);
						(((v704.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v707 = (((v586 as u64)) as *const u32).read_unaligned();
						v708 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v707);
						(((v708.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v711 = (((v586 as u64)) as *const u32).read_unaligned();
						v712 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v711);
						(((v712.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v715 = (((v586 as u64)) as *const u32).read_unaligned();
						v716 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v715);
						v717 = (((v586 as u64)) as *const u32).read_unaligned();
						v718 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v147, v103, v717);
						v720 = (((v718.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						ib78334173cac7cf7(cx, fp.wrapping_add(20480), v147, v716, v720);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v724 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v724.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v729 = v112.wrapping_add(32u64);
						v730 = (((v729 as u64)) as *const u32).read_unaligned();
						v731 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v730);
						(((v731.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v734 = (((v729 as u64)) as *const u32).read_unaligned();
						v735 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v734);
						(((v735.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v738 = (((v729 as u64)) as *const u32).read_unaligned();
						v739 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v738);
						(((v739.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v742 = (((v729 as u64)) as *const u32).read_unaligned();
						v743 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v742);
						(((v743.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v746 = (((v729 as u64)) as *const u32).read_unaligned();
						v747 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v746);
						(((v747.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v750 = (((v729 as u64)) as *const u32).read_unaligned();
						v751 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v750);
						(((v751.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v754 = (((v729 as u64)) as *const u32).read_unaligned();
						v755 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v754);
						(((v755.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v758 = (((v729 as u64)) as *const u32).read_unaligned();
						v759 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v758);
						(((v759.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v762 = (((v729 as u64)) as *const u32).read_unaligned();
						v763 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v762);
						(((v763.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v766 = (((v729 as u64)) as *const u32).read_unaligned();
						v767 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v766);
						(((v767.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v770 = (((v729 as u64)) as *const u32).read_unaligned();
						v771 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v770);
						(((v771.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v774 = (((v729 as u64)) as *const u32).read_unaligned();
						v775 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v774);
						(((v775.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v778 = (((v729 as u64)) as *const u32).read_unaligned();
						v779 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v778);
						(((v779.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v782 = (((v729 as u64)) as *const u32).read_unaligned();
						v783 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v782);
						(((v783.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v786 = (((v729 as u64)) as *const u32).read_unaligned();
						v787 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v786);
						(((v787.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v790 = (((v729 as u64)) as *const u32).read_unaligned();
						v791 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v790);
						(((v791.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v794 = (((v729 as u64)) as *const u32).read_unaligned();
						v795 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v794);
						(((v795.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v798 = (((v729 as u64)) as *const u32).read_unaligned();
						v799 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v798);
						(((v799.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v802 = (((v729 as u64)) as *const u32).read_unaligned();
						v803 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v802);
						(((v803.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v806 = (((v729 as u64)) as *const u32).read_unaligned();
						v807 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v806);
						(((v807.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v810 = (((v729 as u64)) as *const u32).read_unaligned();
						v811 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v810);
						(((v811.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v814 = (((v729 as u64)) as *const u32).read_unaligned();
						v815 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v814);
						(((v815.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v818 = (((v729 as u64)) as *const u32).read_unaligned();
						v819 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v818);
						(((v819.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v822 = (((v729 as u64)) as *const u32).read_unaligned();
						v823 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v822);
						(((v823.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v826 = (((v729 as u64)) as *const u32).read_unaligned();
						v827 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v826);
						(((v827.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v830 = (((v729 as u64)) as *const u32).read_unaligned();
						v831 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v830);
						(((v831.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v834 = (((v729 as u64)) as *const u32).read_unaligned();
						v835 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v834);
						(((v835.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v838 = (((v729 as u64)) as *const u32).read_unaligned();
						v839 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v838);
						(((v839.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v842 = (((v729 as u64)) as *const u32).read_unaligned();
						v843 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v842);
						(((v843.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v846 = (((v729 as u64)) as *const u32).read_unaligned();
						v847 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v846);
						(((v847.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v850 = (((v729 as u64)) as *const u32).read_unaligned();
						v851 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v850);
						(((v851.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v854 = (((v729 as u64)) as *const u32).read_unaligned();
						v855 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v854);
						(((v855.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v858 = (((v729 as u64)) as *const u32).read_unaligned();
						v859 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v858);
						v860 = (((v729 as u64)) as *const u32).read_unaligned();
						v861 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v147, v103, v860);
						v863 = (((v861.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						ib78334173cac7cf7(cx, fp.wrapping_add(20480), v147, v859, v863);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v867 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v867.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v872 = v112.wrapping_add(36u64);
						v873 = (((v872 as u64)) as *const u32).read_unaligned();
						v874 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v873);
						(((v874.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v877 = (((v872 as u64)) as *const u32).read_unaligned();
						v878 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v877);
						(((v878.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v881 = (((v872 as u64)) as *const u32).read_unaligned();
						v882 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v881);
						(((v882.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v885 = (((v872 as u64)) as *const u32).read_unaligned();
						v886 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v885);
						(((v886.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v889 = (((v872 as u64)) as *const u32).read_unaligned();
						v890 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v889);
						(((v890.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v893 = (((v872 as u64)) as *const u32).read_unaligned();
						v894 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v893);
						(((v894.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v897 = (((v872 as u64)) as *const u32).read_unaligned();
						v898 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v897);
						(((v898.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v901 = (((v872 as u64)) as *const u32).read_unaligned();
						v902 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v901);
						(((v902.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v905 = (((v872 as u64)) as *const u32).read_unaligned();
						v906 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v905);
						(((v906.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v909 = (((v872 as u64)) as *const u32).read_unaligned();
						v910 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v909);
						(((v910.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v913 = (((v872 as u64)) as *const u32).read_unaligned();
						v914 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v913);
						(((v914.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v917 = (((v872 as u64)) as *const u32).read_unaligned();
						v918 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v917);
						(((v918.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v921 = (((v872 as u64)) as *const u32).read_unaligned();
						v922 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v921);
						(((v922.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v925 = (((v872 as u64)) as *const u32).read_unaligned();
						v926 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v925);
						(((v926.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v929 = (((v872 as u64)) as *const u32).read_unaligned();
						v930 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v929);
						(((v930.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v933 = (((v872 as u64)) as *const u32).read_unaligned();
						v934 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v933);
						(((v934.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v937 = (((v872 as u64)) as *const u32).read_unaligned();
						v938 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v937);
						(((v938.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v941 = (((v872 as u64)) as *const u32).read_unaligned();
						v942 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v941);
						(((v942.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v945 = (((v872 as u64)) as *const u32).read_unaligned();
						v946 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v945);
						(((v946.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v949 = (((v872 as u64)) as *const u32).read_unaligned();
						v950 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v949);
						(((v950.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v953 = (((v872 as u64)) as *const u32).read_unaligned();
						v954 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v953);
						(((v954.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v957 = (((v872 as u64)) as *const u32).read_unaligned();
						v958 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v957);
						(((v958.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v961 = (((v872 as u64)) as *const u32).read_unaligned();
						v962 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v961);
						(((v962.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v965 = (((v872 as u64)) as *const u32).read_unaligned();
						v966 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v965);
						(((v966.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v969 = (((v872 as u64)) as *const u32).read_unaligned();
						v970 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v969);
						(((v970.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v973 = (((v872 as u64)) as *const u32).read_unaligned();
						v974 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v973);
						(((v974.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v977 = (((v872 as u64)) as *const u32).read_unaligned();
						v978 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v977);
						(((v978.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v981 = (((v872 as u64)) as *const u32).read_unaligned();
						v982 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v981);
						(((v982.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v985 = (((v872 as u64)) as *const u32).read_unaligned();
						v986 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v985);
						(((v986.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v989 = (((v872 as u64)) as *const u32).read_unaligned();
						v990 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v989);
						(((v990.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v993 = (((v872 as u64)) as *const u32).read_unaligned();
						v994 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v993);
						(((v994.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v997 = (((v872 as u64)) as *const u32).read_unaligned();
						v998 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v997);
						(((v998.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1001 = (((v872 as u64)) as *const u32).read_unaligned();
						v1002 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1001);
						v1003 = (((v872 as u64)) as *const u32).read_unaligned();
						v1004 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v147, v103, v1003);
						v1006 = (((v1004.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						ib78334173cac7cf7(cx, fp.wrapping_add(20480), v147, v1002, v1006);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1010 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v1010.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1015 = v112.wrapping_add(40u64);
						v1016 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1017 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1016);
						(((v1017.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1020 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1021 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1020);
						(((v1021.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1024 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1025 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1024);
						(((v1025.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1028 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1029 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1028);
						(((v1029.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1032 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1033 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1032);
						(((v1033.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1036 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1037 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1036);
						(((v1037.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1040 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1041 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1040);
						(((v1041.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1044 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1045 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1044);
						(((v1045.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1048 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1049 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1048);
						(((v1049.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1052 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1053 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1052);
						(((v1053.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1056 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1057 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1056);
						(((v1057.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1060 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1061 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1060);
						(((v1061.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1064 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1065 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1064);
						(((v1065.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1068 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1069 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1068);
						(((v1069.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1072 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1073 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1072);
						(((v1073.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1076 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1077 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1076);
						(((v1077.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1080 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1081 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1080);
						(((v1081.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1084 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1085 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1084);
						(((v1085.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1088 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1089 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1088);
						(((v1089.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1092 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1093 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1092);
						(((v1093.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1096 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1097 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1096);
						(((v1097.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1100 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1101 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1100);
						(((v1101.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1104 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1105 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1104);
						(((v1105.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1108 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1109 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1108);
						(((v1109.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1112 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1113 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1112);
						(((v1113.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1116 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1117 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1116);
						(((v1117.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1120 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1121 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1120);
						(((v1121.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1124 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1125 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1124);
						(((v1125.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1128 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1129 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1128);
						(((v1129.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1132 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1133 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1132);
						(((v1133.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1136 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1137 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1136);
						(((v1137.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1140 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1141 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1140);
						(((v1141.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1144 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1145 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1144);
						v1146 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1147 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v147, v103, v1146);
						v1149 = (((v1147.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						ib78334173cac7cf7(cx, fp.wrapping_add(20480), v147, v1145, v1149);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v1153 = (((v150 as u64)) as *const u32).read_unaligned();
				if ((((v1153.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1158 = v112.wrapping_add(44u64);
					v1159 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1160 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1159);
					(((v1160.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1163 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1164 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1163);
					(((v1164.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1167 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1168 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1167);
					(((v1168.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1171 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1172 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1171);
					(((v1172.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1175 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1176 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1175);
					(((v1176.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1180 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1179);
					(((v1180.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1184 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1183);
					(((v1184.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1188 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1187);
					(((v1188.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1192 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1191);
					(((v1192.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1196 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1195);
					(((v1196.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1200 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1199);
					(((v1200.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1204 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1203);
					(((v1204.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1208 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1207);
					(((v1208.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1211 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1212 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1211);
					(((v1212.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1216 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1215);
					(((v1216.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1219 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1220 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1219);
					(((v1220.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1223 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1224 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1223);
					(((v1224.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1228 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1227);
					(((v1228.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1232 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1231);
					(((v1232.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1236 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1235);
					(((v1236.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1240 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1239);
					(((v1240.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1244 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1243);
					(((v1244.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1248 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1247);
					(((v1248.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1252 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1251);
					(((v1252.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1256 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1255);
					(((v1256.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1260 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1259);
					(((v1260.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1264 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1263);
					(((v1264.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1268 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1267);
					(((v1268.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1272 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1271);
					(((v1272.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1276 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1275);
					(((v1276.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1280 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1279);
					(((v1280.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1284 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1283);
					(((v1284.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1288 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v147, v96, v1287);
					v1289 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1290 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v147, v103, v1289);
					v1292 = (((v1290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib78334173cac7cf7(cx, fp.wrapping_add(20480), v147, v1288, v1292);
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

/// `kill_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i682e951408f2f512(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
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
	v27 = i591efca1d20751f5(cx, fp.wrapping_add(3584), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6833314629de6671(cx: Cx) {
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
	i19e770f8277f4597(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685f3ab36467059f(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v35: u32;
	let mut v42: bool;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v35 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = id8df326d953993b2(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v73, v74, v75, v76) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v82 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v116 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v57, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v117 = bsl_r(v57, v116, v74);
								v118 = (words1(v117)[first(&v57) & 7] != 0);
								v120 = bsl_r(v57, splat(if ((!v118)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
								(v104, v105) = (v120, v117);
								break 'b18;
							} else {
								(v104, v105) = (splat(if v90 { u32::MAX } else { 0 }), v74);
								break 'b18;
							}
						}
						'b22: {
							v106 = v104;
							v107 = and_r(v57, v106);
							v108 = any(&v107);
							if v108 {
								v125 = v83.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v106);
							if v108 {
								v135 = a2.wrapping_add(((v73.wrapping_mul(v47) as u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v138 = ic557a4edd1777be7(cx, fp.wrapping_add(28672), v107, v136, v135);
								v139 = bsl_r(v107, splat(v138 as u32), v75);
								v140 = v138;
								v141 = bsl_r(v107, splat(v140 as u32), v76);
								(v144, v145) = (v141, v139);
								break 'b25;
							} else {
								(v144, v145) = (v76, v75);
								break 'b25;
							}
						}
						v146 = bsl_r(v131, splat(0u32 as u32), v144);
						v147 = (words1(v146)[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v83, v147);
						if v58 {
							v150 = v73.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									(v73, v74, v75, v76) = (v150, v105, v145, v146);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68c04c0ca9d3d7dc(cx: Cx) {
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
	i8bdbbd7fda6b3336(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i690cd4db84ec9fa0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v18: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(132u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(120u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `enc_cost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i690f108a04510f03(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i692ad083c9952220(cx: Cx) {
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
	i0a4dd4c3a68d6dd2(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i693738afa39a8450(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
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
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14080);
		i4eb7eb87f00c4840(cx, fp.wrapping_add(32256), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(51712);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(22784);
		i2aad52c6f8475174(cx, fp.wrapping_add(32256), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32256);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28416);
		i1118af07ee5db4a2(cx, fp.wrapping_add(32256), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(57856);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = v46.wrapping_mul(v44).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6937c4820979889c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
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
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14080);
		i4eb7eb87f00c4840(cx, fp.wrapping_add(32256), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(51712);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(22784);
		i2aad52c6f8475174(cx, fp.wrapping_add(32256), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32256);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28416);
		i1118af07ee5db4a2(cx, fp.wrapping_add(32256), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(57856);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v46 > 1u32)) {
					v60 = v46;
					break 'b6;
				} else {
					v60 = 1u32;
					break 'b6;
				}
			}
			v61 = v44.wrapping_mul(v60);
			v56 = v61;
			break 'b3;
		}
	}
	return v56;
}

/// `probe_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6973ef1d9ed525fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla((fp as u64).wrapping_add(6400), 352);
	v7 = (fp as u64).wrapping_add(17664);
	ibd47bdc5028925ea(cx, fp.wrapping_add(40448), v0, a0, a1);
	v9 = (fp as u64).wrapping_add(57856);
	cpy(at((fp as u64).wrapping_add(6400), iota(0), 352), [(v9 as u64); 8], &v0, 352);
	v12 = fla((fp as u64).wrapping_add(6700), 352);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(6700)).wrapping_add(j as u64 * 352)) as *mut u8);
	v14 = fla((fp as u64).wrapping_add(6680), 352);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(6680)).wrapping_add(j as u64 * 352)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(6664), 352);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(6664)).wrapping_add(j as u64 * 352)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(29184), 352);
	cpyb((fp as u64).wrapping_add(29184), (fp as u64).wrapping_add(6400), &v0, 352);
	return ;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a06be53b11bd04a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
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
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(a2)[first(&v36) & 7] as u32);
			v38 = i21adad25e68418d7(cx, fp.wrapping_add(3072), v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a55ed9f059009bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = i25373c793e61d841(cx, fp.wrapping_add(3072), v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

