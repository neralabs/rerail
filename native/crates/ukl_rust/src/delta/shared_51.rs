//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_filter_count_inner`, called.
pub(super) unsafe fn iaa28a5661e6e4bdd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v167: R<2>;
	let mut v169: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = if66e40041b6a9ec0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 5u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
				v148 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 48);
				core::ptr::copy((v146 as u64) as *const u8, (v135 as u64) as *mut u8, 48);
				v152 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v152);
				v155 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v155);
				v157 = (((v122 as u64)) as *const u32).read_unaligned();
				v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v157);
				v159 = (((v136 as u64)) as *const u32).read_unaligned();
				v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v159);
				v161 = i4487d61982dcc91c(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v118, v153, v156, v158, v160, v135, v121, v85, v126, 5u32);
				v163 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v85), splat(3u32 as u32))));
				v169 = add64(splat64(v121 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v167); stj_u32(v131, orr_r(splat(1342177280u32 as u32), v161), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `intern_scan_inner`, called.
pub(super) unsafe fn iabb89dab33b3d29c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v13: R<2>;
	let mut v57: u32;
	let mut v63: u64;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v126: R<2>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v139: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u64;
	let mut v162: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v232: u64;
	let mut v236: u64;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v140: R<2>;
	let mut v242: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<4>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v270: R<4>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v281: R<4>;
	let mut v707: u64;
	let mut v708: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<4>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v338: R<2>;
	let mut v355: R<2>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v463: bool;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v431: R<2>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v391: R<2>;
	let mut v465: R<4>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v481: R<4>;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v492: R<2>;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v477: R<2>;
	let mut v530: bool;
	let mut v516: R<2>;
	let mut v518: u32;
	let mut v519: R<4>;
	let mut v521: u32;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v600: R<4>;
	let mut v601: R<4>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v532: R<2>;
	let mut v641: u32;
	let mut v642: u32;
	let mut v643: u32;
	let mut v644: u32;
	let mut v645: R<2>;
	let mut v646: u32;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v533: u64;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v544: R<2>;
	let mut v545: R<4>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v560: R<4>;
	let mut v561: R<2>;
	let mut v566: u64;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v617: bool;
	let mut v661: R<4>;
	let mut v663: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: bool;
	let mut v672: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: bool;
	let mut v675: R<4>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v691: R<2>;
	let mut v625: u64;
	let mut v627: R<2>;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v695: R<2>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v703: R<4>;
	let mut v704: R<2>;
	let mut v638: R<2>;
	v13 = k;
	v57 = 0u32;
	v63 = 0u64;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(8704);
	v75 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a5, a3, a29);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = a29.wrapping_sub(v84);
			v102 = ceq_r(a30, splat(0u32 as u32));
			v103 = and_r(v13, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v106 = a27.wrapping_add(0u64);
					v111 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v112 = (v100 >= v111);
					if v112 {
						v126 = splat(if v112 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v123 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v124 = (v123 != 0u32);
							if v124 {
								v139 = splat(if v124 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v135 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v137 = bsl_r(v103, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
								v139 = v137;
								break 'b13;
							}
						}
						v140 = bsl_r(v103, v139, splat(if v112 { u32::MAX } else { 0 }));
						v126 = v140;
						break 'b8;
					}
				}
				v127 = v126;
				v128 = bic_r(v103, v127);
				v130 = (words2(bsl_r(v128, splat(0u32 as u32), splat(1u32 as u32)))[first(&v103) & 7] as u32);
				(((v106 as u64)) as *mut u32).write_unaligned(v130);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v118 = (v117 != 0u32);
		if v118 {
			return ;
		} else {
			v143 = fla((cx.fp as u64).wrapping_add(20992), 168);
			v144 = fla((cx.fp as u64).wrapping_add(26368), 168);
			id121c7d663726e3b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v88, v91);
			v146 = fla((cx.fp as u64).wrapping_add(58880), 168);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(58880), &v13, 168);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26368), &v13, 168);
			v149 = (cx.fp as u64).wrapping_add(31744);
			v151 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v151);
			v153 = (cx.fp as u64).wrapping_add(46336);
			core::ptr::write_bytes((v153 as u64) as *mut u8, 0, 16);
			(((v153 as u64)) as *mut u64).write_unaligned(v152);
			v156 = (cx.fp as u64).wrapping_add(46344);
			v158 = (((v152.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v156 as u64)) as *mut u32).write_unaligned(v158);
			v160 = (cx.fp as u64).wrapping_add(47104);
			core::ptr::copy((v153 as u64) as *const u8, (v160 as u64) as *mut u8, 16);
			v162 = (cx.fp as u64).wrapping_add(32256);
			core::ptr::copy((v160 as u64) as *const u8, (v162 as u64) as *mut u8, 16);
			core::ptr::copy((v162 as u64) as *const u8, (v149 as u64) as *mut u8, 16);
			v166 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v166);
			v169 = (((v88.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v169);
			v171 = fla((cx.fp as u64).wrapping_add(21016), 168);
			v172 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v174 = lda_u32(add64(v172, splat64(332u64 as u64)), v13);
			v177 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v178 = fla((cx.fp as u64).wrapping_add(33792), 24);
			v179 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v180 = sub_r(v174, splat(1u32 as u32));
			v181 = fla((cx.fp as u64).wrapping_add(34560), 24);
			v182 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 168)) as *const u64).read_unaligned();
			i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v182, v180);
			v184 = fla((cx.fp as u64).wrapping_add(48640), 24);
			cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(48640), &v13, 24);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(34560), &v13, 24);
			v187 = i683517c7bdd782f8(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v178);
			v188 = ib2c71dee7c3249ca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, splat64(v149 as u64), v178, v187);
			v190 = ceq_r(v188, splat(4294967295u32 as u32));
			v191 = bic_r(v13, v190);
			v192 = bsl_r(v191, splat(0u32 as u32), v174);
			v193 = add_r(v192, splat(2u32 as u32));
			v195 = add_r(v193, mul_r(splat(2u32 as u32), v177));
			v196 = fla((cx.fp as u64).wrapping_add(46080), 16);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v198 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v199 = fla((cx.fp as u64).wrapping_add(46088), 16);
			v200 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v204 = lda_u32(add64(v198, cat_w(add_r(v200, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v206 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v207 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v211 = lda_u32(add64(v206, cat_w(add_r(v207, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v213 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v214 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v218 = lda_u32(add64(v213, cat_w(add_r(v214, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v220 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v221 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v225 = lda_u32(add64(v220, cat_w(add_r(v221, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			v228 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v225, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v232 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v236 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v238, v239, v240, v241) = (v13, splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32));
			'l14: loop {
				'b19: {
					v242 = any(&v238);
					if v242 {
						v246 = clt_r(v239, v195);
						v247 = and_r(v238, v246);
						v248 = any(&v247);
						if v248 {
							'b24: {
								v251 = (words2(v239)[first(&v247) & 7] as u32);
								v252 = idc0eb0e0984b47b9(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, v143, v167, v192, v195, v251, v236, a30, a31, a27);
								v255 = bsl_r(v247, splat(((v252.wrapping_shr(32u64 as u32) as u32)) as u32), v239);
								v258 = clt_r(a30, splat(((v252 as u32)) as u32));
								v259 = and_r(v247, v258);
								v260 = bic_r(v247, v258);
								v262 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v264 = ld_u32(base_on(&v259, 0u64.wrapping_add((v236 as u64))), ix_on(v259, a30), 4);
								v265 = bsl_r(v260, splat(4294967295u32 as u32), v264);
								v266 = fla((cx.fp as u64).wrapping_add(38168), 32);
								{ let i = words2(iota(0)); stj_u8(v247, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38168)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v268 = fla((cx.fp as u64).wrapping_add(38169), 32);
								{ let i = words2(iota(0)); stj_u8(v247, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38169)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v270 = fla((cx.fp as u64).wrapping_add(38172), 32);
								{ let i = words2(iota(0)); stj_u32(v247, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38172)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v273 = cne_r(v265, splat(4294967295u32 as u32));
								v274 = and_r(v247, v273);
								v275 = any(&v274);
								if v275 {
									v278 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v279 = fla((cx.fp as u64).wrapping_add(39168), 32);
									i47c8e1f1f3f8ea44(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v274, v143, v167, v170, v192, v265);
									v281 = fla((cx.fp as u64).wrapping_add(53760), 32);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(53760), &v274, 32);
									cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(39168), &v274, 32);
									break 'b24;
								} else {
									break 'b24;
								}
							}
							'b27: {
								v286 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
								v287 = v286;
								v288 = and_r(v247, v287);
								v289 = bic_r(v247, v287);
								v290 = any(&v288);
								if v290 {
									v292 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v293 = i683517c7bdd782f8(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v288, v292);
									v296 = v293;
									break 'b27;
								} else {
									v296 = splat64(v63 as u64);
									break 'b27;
								}
							}
							'b30: {
								v297 = bsl_w(v289, splat64(0u64 as u64), v296);
								v298 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
								v299 = v298;
								v300 = and_r(v247, v299);
								v301 = bic_r(v247, v299);
								v302 = any(&v300);
								if v302 {
									v304 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v305 = ib2c71dee7c3249ca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v300, splat64(v149 as u64), v304, v297);
									v308 = v305;
									break 'b30;
								} else {
									v308 = splat(v57 as u32);
									break 'b30;
								}
							}
							v309 = bsl_r(v301, splat(4294967295u32 as u32), v308);
							v310 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
							v311 = v310;
							v312 = and_r(v247, v311);
							v313 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38169)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
							v314 = and_r(v310, v313);
							v315 = ceq_r(v309, splat(4294967295u32 as u32));
							v316 = and_r(v314, v315);
							v317 = mul_r(splat(2u32 as u32), a30);
							v320 = add64(splat64(a28 as u64), mul64(cat_w(v317, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v321 = v316;
							v322 = bic_r(v247, v321);
							{ let i = words2(v317); stj_u32(v247, bsl_r(v322, splat(4294967295u32 as u32), v265), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v325 = add_r(v317, splat(1u32 as u32));
							v328 = add64(splat64(a28 as u64), mul64(cat_w(v325, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v329 = lo::<2, 4>(v297);
							{ let i = words2(v325); stj_u32(v247, v329, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v333, v334, v335) = (v247, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v336 = any(&v333);
									if v336 {
										v347 = and_r(v316, clt_r(v334, a30));
										v350 = and_r(v347, ceq_r(v335, splat(4294967295u32 as u32)));
										v351 = and_r(v333, v350);
										v352 = any(&v351);
										if v352 {
											'b41: {
												v355 = mul_r(splat(2u32 as u32), v334);
												v358 = add64(splat64(a28 as u64), mul64(cat_w(v355, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v359 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v351, v355), 4);
												v360 = cne_r(v359, splat(4294967295u32 as u32));
												v361 = v360;
												v362 = and_r(v351, v361);
												v363 = add_r(v355, splat(1u32 as u32));
												v367 = ld_u32(base_on(&v362, 0u64.wrapping_add((a28 as u64))), ix_on(v362, v363), 4);
												v369 = and_r(v360, ceq_r(v367, v329));
												v370 = v369;
												v371 = and_r(v351, v370);
												v372 = any(&v371);
												if v372 {
													v375 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v371, v355), 4);
													v376 = fla((cx.fp as u64).wrapping_add(41472), 32);
													i47c8e1f1f3f8ea44(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v371, v143, v167, v170, v192, v375);
													v378 = fla((cx.fp as u64).wrapping_add(53760), 32);
													cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(53760), &v371, 32);
													v380 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v381 = i79be139b35c50279(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v371, v376, v380);
													v382 = bsl_r(v371, v381, v369);
													v385 = v382;
													break 'b41;
												} else {
													v385 = v369;
													break 'b41;
												}
											}
											v386 = v385;
											v387 = and_r(v351, v386);
											v388 = bsl_r(v387, v334, v335);
											if v352 {
												v391 = bsl_r(v351, add_r(v334, splat(1u32 as u32)), v334);
												(v333, v334, v335) = (v351, v391, v388);
												continue 'l31;
											} else {
												v338 = v388;
												break 'b36;
											}
										} else {
											v338 = v335;
											break 'b36;
										}
									} else {
										v338 = v335;
										break 'b36;
									}
								}
								'b43: {
									v340 = and_r(v316, ceq_r(v338, splat(4294967295u32 as u32)));
									v341 = v340;
									v342 = and_r(v247, v341);
									v343 = bic_r(v247, v341);
									v344 = any(&v342);
									if v344 {
										v394 = fla((cx.fp as u64).wrapping_add(38144), 32);
										v395 = fla((cx.fp as u64).wrapping_add(46080), 24);
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 24), at((cx.fp as u64).wrapping_add(38144), iota(0), 32), &v342, 24);
										v397 = fla((cx.fp as u64).wrapping_add(46848), 4);
										v398 = fla((cx.fp as u64).wrapping_add(46088), 24);
										v399 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 24);
										{ let i = words2(iota(0)); stj_u32(v342, v399, |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v460, v461, v462) = (v342, v240, splat(0u32 as u32));
										'l42: loop {
											v463 = any(&v460);
											if v463 {
												v465 = fla((cx.fp as u64).wrapping_add(47104), 4);
												v466 = i6279d3753be2278b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v460, v395, v397, v465);
												v467 = bsl_r(v460, v466, v461);
												v468 = cne_r(v466, splat(0u32 as u32));
												v471 = and_r(v468, cne_r(v467, splat(4294967295u32 as u32)));
												v472 = and_r(v460, v471);
												v473 = any(&v472);
												if v473 {
													v477 = bsl_r(v472, add_r(v462, v467), v462);
													(v460, v461, v462) = (v472, v467, v477);
													continue 'l42;
												} else {
													(v403, v404) = (v462, v467);
													break 'b43;
												}
											} else {
												(v403, v404) = (v462, v461);
												break 'b43;
											}
										}
									} else {
										(v403, v404) = (splat(v57 as u32), v240);
										break 'b43;
									}
								}
								'b53: {
									v405 = bsl_r(v343, splat(0u32 as u32), v403);
									v406 = fla((cx.fp as u64).wrapping_add(41728), 8);
									v407 = bsl_r(v343, splat(0u32 as u32), splat(1u32 as u32));
									v408 = fla((cx.fp as u64).wrapping_add(41984), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, v407, a30, a31, a27);
									v410 = fla((cx.fp as u64).wrapping_add(49152), 8);
									cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(49152), &v247, 8);
									cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(41984), &v247, 8);
									v413 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v414 = fla((cx.fp as u64).wrapping_add(42496), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, v405, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49152), &v247, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v247, 8);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v247, 16);
									v419 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v420 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v424 = lda_u32(add64(v419, cat_w(add_r(v420, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v247);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v247, 16);
									v426 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v427 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v431 = lda_u32(add64(v426, cat_w(add_r(v427, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v247);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v247, 16);
									v433 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v434 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v438 = lda_u32(add64(v433, cat_w(add_r(v434, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v247);
									v439 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v442 = and_r(v340, clt_r(add_r(v424, v439), v211));
									v443 = v442;
									v444 = and_r(v247, v443);
									v445 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v449 = and_r(v442, cle_r(add_r(add_r(v431, v445), v405), v218));
									v450 = v449;
									v451 = and_r(v247, v450);
									v452 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v456 = and_r(v449, clt_r(add_r(v438, v452), v228));
									v457 = and_r(v247, v456);
									v458 = any(&v457);
									if v458 {
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v457, 16);
										v481 = fla((cx.fp as u64).wrapping_add(46848), 4);
										{ let i = words2(iota(0)); stj_u32(v457, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v483 = fla((cx.fp as u64).wrapping_add(47104), 4);
										v484 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
										{ let i = words2(iota(0)); stj_u32(v457, add_r(v484, splat(88u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v487 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
										v488 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
										v492 = and_r(v487, mvn_r(sub_r(v488, splat(1u32 as u32))));
										v493 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
										v494 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
										v497 = lda_u32(add64(v493, cat_w(v494, R([vdupq_n_u32(0); 2]))), v457);
										v498 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
										v503 = add_r(add_r(v492, mul_r(v497, v498)), v431);
										v504 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
										v505 = add_r(v503, v504);
										v506 = fla((cx.fp as u64).wrapping_add(44288), 4);
										v507 = fla((cx.fp as u64).wrapping_add(38152), 32);
										v508 = ld_u32(((cx.fp as u64).wrapping_add(38152)) as *const u8, iota(0), 32);
										{ let i = words2(iota(0)); stj_u32(v457, v508, |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v527, v528, v529) = (v457, v241, v505);
										'l52: loop {
											'b60: {
												v530 = any(&v527);
												if v530 {
													v600 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v601 = fla((cx.fp as u64).wrapping_add(44544), 4);
													v602 = i6279d3753be2278b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v527, v600, v506, v601);
													v603 = bsl_r(v527, v602, v528);
													v604 = cne_r(v602, splat(0u32 as u32));
													v607 = and_r(v604, cne_r(v603, splat(4294967295u32 as u32)));
													v608 = and_r(v527, v607);
													v609 = any(&v608);
													if v609 {
														(v614, v615, v616) = (v608, splat(0u32 as u32), v529);
														'l62: loop {
															v617 = any(&v614);
															if v617 {
																v620 = clt_r(v615, v603);
																v621 = and_r(v614, v620);
																v622 = any(&v621);
																if v622 {
																	v625 = (((v149 as u64)) as *const u64).read_unaligned();
																	v627 = bsl_r(v621, add_r(v616, splat(1u32 as u32)), v616);
																	v629 = add64(splat64(v625 as u64), cat_w(v616, R([vdupq_n_u32(0); 2])));
																	v630 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
																	{ let i = words2(v616); stj_u8(v621, and_r(R(core::array::from_fn(|r| vshlq_u32(v630.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v615).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v625 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v622 {
																		v638 = bsl_r(v621, add_r(v615, splat(1u32 as u32)), v615);
																		(v614, v615, v616) = (v621, v638, v627);
																		continue 'l62;
																	} else {
																		(v527, v528, v529) = (v608, v603, v627);
																		continue 'l52;
																	}
																} else {
																	(v527, v528, v529) = (v608, v603, v616);
																	continue 'l52;
																}
															} else {
																(v527, v528, v529) = (v608, v603, v616);
																continue 'l52;
															}
														}
													} else {
														v532 = v603;
														break 'b60;
													}
												} else {
													v532 = v528;
													break 'b60;
												}
											}
											v533 = (((v149 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v457, 16);
											{ let i = words2(iota(0)); stj_u32(v457, splat(8u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v536 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u32(v457, add_r(v536, splat(64u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v539 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v540 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v544 = and_r(v539, mvn_r(sub_r(v540, splat(1u32 as u32))));
											v545 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v546 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v549 = lda_u32(add64(v545, cat_w(v546, R([vdupq_n_u32(0); 2]))), v457);
											v550 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v554 = add_r(v544, mul_r(v549, v550));
											v555 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v558 = add_r(v554, mul_r(splat(8u32 as u32), add_r(v424, v555)));
											v560 = add64(splat64(v533 as u64), cat_w(v558, R([vdupq_n_u32(0); 2])));
											v561 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											{ let i = words2(v558); stj_u64(v457, cat_w(add_r(add_r(v431, v561), v405), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v533 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v566 = (((v149 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v457, 16);
											{ let i = words2(iota(0)); stj_u32(v457, splat(8u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v569 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u32(v457, add_r(v569, splat(72u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v572 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v573 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v577 = and_r(v572, mvn_r(sub_r(v573, splat(1u32 as u32))));
											v578 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v579 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v582 = lda_u32(add64(v578, cat_w(v579, R([vdupq_n_u32(0); 2]))), v457);
											v583 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v587 = add_r(v577, mul_r(v582, v583));
											v588 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v591 = add_r(v587, mul_r(splat(8u32 as u32), add_r(v424, v588)));
											{ let i = words2(v591); stj_u64(v457, v297, |j| ((0u64.wrapping_add((v566 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v595 = add_r(v204, v424);
											v596 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v598 = bsl_r(v457, add_r(v595, v596), splat(4294967295u32 as u32));
											(v512, v513) = (v598, v532);
											break 'b53;
										}
									} else {
										(v512, v513) = (splat(4294967295u32 as u32), v241);
										break 'b53;
									}
								}
								'b61: {
									{ let i = words2(a30); stj_u32(v247, v512, |j| ((0u64.wrapping_add((v232 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v516 = bic_r(v247, v456);
									v518 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, bsl_r(v516, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v519 = fla((cx.fp as u64).wrapping_add(44288), 4);
									v521 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, bsl_r(v516, splat(0u32 as u32), v405), a30, a31, a27);
									{ let i = words2(iota(0)); stj_u32(v247, splat(v521 as u32), |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v524 = and_r(v247, v102);
									v525 = any(&v524);
									if v525 {
										v641 = (words2(v204)[first(&v524) & 7] as u32);
										v642 = (words2(v424)[first(&v524) & 7] as u32);
										v643 = (words2(v438)[first(&v524) & 7] as u32);
										v644 = (words2(v431)[first(&v524) & 7] as u32);
										v645 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44288)) as *const u32).add(4 * r))));
										v646 = (((cx.fp as u64).wrapping_add(44288).wrapping_add(first(&v524) as u64 * 4)) as *const u32).read_unaligned();
										i2cf10de048dd8b84(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v524, v149, v641, v642, v518, v643, v644, v646);
										break 'b61;
									} else {
										break 'b61;
									}
								}
								'b69: {
									v651 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v652 = v651;
									v653 = and_r(v247, v652);
									v654 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 32);
									v657 = and_r(v651, cne_r(v654, splat(4294967295u32 as u32)));
									v658 = and_r(v247, v657);
									v659 = any(&v658);
									if v659 {
										'b72: {
											v661 = fla((cx.fp as u64).wrapping_add(44544), 4);
											{ let i = words2(iota(0)); stj_u32(v658, v309, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v663 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38169)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
											v666 = and_r(ceq_r(v663, R([vdupq_n_u32(0); 2])), v315);
											v667 = and_r(v658, v666);
											v668 = bic_r(v658, v666);
											v669 = any(&v667);
											if v669 {
												v675 = fla((cx.fp as u64).wrapping_add(38144), 32);
												v676 = ib2c71dee7c3249ca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v667, splat64(v149 as u64), v675, v297);
												v677 = cne_r(v676, splat(4294967295u32 as u32));
												v678 = v677;
												v679 = and_r(v667, v678);
												v680 = add_r(v204, v424);
												v681 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
												v685 = and_r(v677, clt_r(v676, add_r(v680, v681)));
												v686 = bic_r(v667, v685);
												{ let i = words2(iota(0)); stj_u32(v667, bsl_r(v686, splat(0u32 as u32), v676), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v691 = v676;
												break 'b72;
											} else {
												v691 = v513;
												break 'b72;
											}
										}
										v692 = and_r(v668, v341);
										v693 = bic_r(v668, v341);
										{ let i = words2(iota(0)); stj_u32(v692, v512, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v695 = and_r(v693, v321);
										v699 = ld_u32(base_on(&v695, 0u64.wrapping_add((v232 as u64))), ix_on(v695, v338), 4);
										{ let i = words2(iota(0)); stj_u32(v695, v699, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v701 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 32);
										v703 = add64(splat64(v167 as u64), cat_w(v701, R([vdupq_n_u32(0); 2])));
										v704 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
										{ let i = words2(v701); stj_u32(v658, v704, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v672 = v691;
										break 'b69;
									} else {
										v672 = v513;
										break 'b69;
									}
								}
								(v238, v239, v240, v241) = (v247, v255, v404, v672);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v104 {
					v707 = v99.wrapping_add(380u64);
					v708 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v103) as u64 * 168)) as *const u32).read_unaligned();
					(((v707 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v708)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `enc_dict_limit`, called.
pub(super) unsafe fn iabd8c604bbff4745(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v47: bool;
	let mut v44: bool;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v65: u32;
	let mut v60: u64;
	let mut v72: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							v47 = any(&v4);
							if v47 {
								'b21: {
									v51 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
									v53 = v51.checked_div(((v15 as u64))).unwrap_or(0);
									v54 = 1u64.wrapping_shl(v29 as u32);
									if ((v54 < v53)) {
										v60 = v54;
										break 'b21;
									} else {
										v60 = v53;
										break 'b21;
									}
								}
								if ((v60 > v27)) {
									v43 = v60;
									break 'b12;
								} else {
									v43 = v27;
									break 'b12;
								}
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v65 = v26.wrapping_add(1u32);
						if v44 {
							'b26: {
								if v22 {
									v72 = v15;
									break 'b26;
								} else {
									v72 = 32u32;
									break 'b26;
								}
							}
							if ((v65 < v72)) {
								(v26, v27) = (v65, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `wave_seed_open`'s chunk of every lane.
pub(super) unsafe fn iac208c440d19830d(cx: Cx) {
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
	i092cf323c8b26b7a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `xt_full`, called.
pub(super) unsafe fn iac36123bd07d7de5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: R<2>, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9728), 280);
	cpy(at((cx.fp as u64).wrapping_add(9728), iota(0), 280), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(9904), 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(9904)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(9912), 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(9920), 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(9920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(9928), 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a4 as u32), |j| (((cx.fp as u64).wrapping_add(9928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9728).wrapping_add(208u64), iota(0), 280), [(a5 as u64); 8], &v0, 48);
	v26 = fla((cx.fp as u64).wrapping_add(9984), 280);
	{ let i = words2(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(9988), 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a7 as u32), |j| (((cx.fp as u64).wrapping_add(9988)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(9992), 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a8 as u32), |j| (((cx.fp as u64).wrapping_add(9992)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(9996), 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a9 as u32), |j| (((cx.fp as u64).wrapping_add(9996)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10000), 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a10 as u32), |j| (((cx.fp as u64).wrapping_add(10000)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10004), 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a11 as u32), |j| (((cx.fp as u64).wrapping_add(10004)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(18944), 280);
	cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(9728), &v0, 280);
	return ;
}

/// `packed_perm`, called.
pub(super) unsafe fn iac4e731d5a718a47(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v36: R<2>;
	let mut v60: R<2>;
	v5 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v13 = 0u64;
	v16 = (((40u32 & ((!7u32)))) as i64);
	v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
	v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v5, splat(0u32 as u32), splat64(v13 as u64), v9);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v45 = mul_r(v29, splat(200u32 as u32));
					v47 = add64(splat64(v24 as u64), cat_w(v45, R([vdupq_n_u32(0); 2])));
					v49 = ld_u32((0u64.wrapping_add((v24 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v41, v45), 1);
					v51 = ceq_r(v49, a1);
					v52 = and_r(v41, v51);
					v53 = bsl_w(v52, v47, v30);
					v54 = orr_r(v31, v52);
					v55 = bic_r(v41, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31) = (v55, v60, v53, v54);
						continue 'l1;
					} else {
						(v34, v35) = (v54, v53);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v5, v34);
		return bsl_w(v36, splat64(0u64 as u64), v35);
	}
}

/// `wave_source_count`'s chunk of every lane.
pub(super) unsafe fn iac844541e3c27fc5(cx: Cx) {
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
	iee334fc2f1e7c3b0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of`, called.
pub(super) unsafe fn iac89018542e8be7f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	'b3: {
		v0 = k;
		v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
		v7 = fla((cx.fp as u64).wrapping_add(18176), 368);
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, a0, a1);
			v15 = fla((cx.fp as u64).wrapping_add(59904), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v0, 368);
			break 'b3;
		} else {
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, v8, a1);
			v19 = fla((cx.fp as u64).wrapping_add(59904), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v23 = fla((cx.fp as u64).wrapping_add(6704), 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6704)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6680), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(6664), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(30208), 368);
	cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(6400), &v0, 368);
	return ;
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn iac8bf93e07674248(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v2) & 7] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v34 = lo::<2, 4>(shr64(v32, (32u64 as u32) % 64));
				v35 = lo::<2, 4>(v32);
				v40 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v43 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v40)), v35);
				v44 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, v43, 1u32);
				v45 = lo::<2, 4>(v44);
				v46 = cge_r(v45, splat(240u32 as u32));
				v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
				v50 = bic_r(v2, v49);
				v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
				v53 = sub_r(a3, v52);
				v55 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, sub_r(v43, v52), 1u32);
				v56 = lo::<2, 4>(v55);
				v58 = ceq_r(v56, splat(255u32 as u32));
				v59 = and_r(v2, v58);
				v60 = any(&v59);
				if v60 {
					v66 = i10fe3e6cda46b731(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v59, a0, a1, a2, 4u32, v53);
					v67 = bsl_r(v59, v66, v56);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			v71 = ceq_r(v70, splat(0u32 as u32));
			v74 = orr_r(v71, cgt_r(v70, v53));
			v75 = bic_r(v2, v74);
			v77 = bsl_r(v75, sub_r(v53, v70), splat(4294967295u32 as u32));
			v64 = v77;
			break 'b5;
		} else {
			v62 = i8083239cce0dc7bd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, v20, v25, a3);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `sk_reading`, called.
pub(super) unsafe fn iacb125092564abe0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v71: u32;
	let mut v79: R<4>;
	let mut v80: u32;
	let mut v103: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v198: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v213: bool;
	let mut v205: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v181: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v422: u64;
	let mut v427: R<2>;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v248: R<4>;
	let mut v251: R<4>;
	let mut v254: R<4>;
	let mut v281: bool;
	let mut v273: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v257: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v318: R<4>;
	let mut v321: R<4>;
	let mut v322: bool;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v345: R<2>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v326: R<4>;
	let mut v350: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v367: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v383: R<4>;
	let mut v391: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v403: R<4>;
	let mut v388: R<4>;
	'b5: {
		v8 = k;
		v24 = fla((cx.fp as u64).wrapping_add(1024), 24);
		{ let i = words2(iota(0)); stj_u64(v8, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1032), 24);
		{ let i = words2(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64).wrapping_add(1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v28 = fla((cx.fp as u64).wrapping_add(1036), 24);
		{ let i = words2(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64).wrapping_add(1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(1040), 24);
		{ let i = words2(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v32 = ib82afb036c59f16c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v24);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = ib82afb036c59f16c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				v41 = v40;
				v42 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = ib82afb036c59f16c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<2, 4>(eor_r(v83, sub64(R([vdupq_n_u32(0); 4]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 4]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
			v105 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 2]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, splat64(0u64 as u64), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(v146, v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v162 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v181 = bsl_w(v176, add64(v146, splat64(1u64 as u64)), v146);
											(v145, v146, v147, v148) = (v176, v181, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v185 = ceq_r(v41, splat(1u32 as u32));
							v186 = and_r(v126, v185);
							v187 = bic_r(v126, v185);
							v188 = any(&v186);
							if v188 {
								v198 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v186, v24);
								(v207, v208, v209, v210, v211, v212) = (v186, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v213 = any(&v207);
										if v213 {
											v222 = lt64(v208, v104);
											v223 = v222;
											v224 = and_r(v207, v223);
											v225 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v227 = and_r(v222, v225);
											v228 = and_r(v207, v227);
											v229 = any(&v228);
											if v229 {
												'b62: {
													v232 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v228, v24);
													v234 = bsl_w(v228, add64(v209, v232), v209);
													v235 = lt64(splat64(0u64 as u64), v208);
													v237 = and_r(v235, eq64(v232, splat64(0u64 as u64)));
													v240 = orr_r(v237, ge64(v234, splat64(4096u64 as u64)));
													v241 = and_r(v228, v240);
													v242 = bsl_r(v241, splat(if false { u32::MAX } else { 0 }), v210);
													v243 = orr_r(v211, v241);
													v244 = bic_r(v228, v243);
													v245 = any(&v244);
													if v245 {
														v248 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v244, v24);
														v251 = bsl_w(v244, add64(v212, mul64(v248, v248)), v212);
														v254 = v251;
														break 'b62;
													} else {
														v254 = v212;
														break 'b62;
													}
												}
												if v245 {
													v257 = bsl_w(v244, add64(v208, splat64(1u64 as u64)), v208);
													(v207, v208, v209, v210, v211, v212) = (v244, v257, v234, v242, v243, v254);
													continue 'l41;
												} else {
													(v215, v216, v217) = (v243, v242, v254);
													break 'b55;
												}
											} else {
												(v215, v216, v217) = (v211, v210, v212);
												break 'b55;
											}
										} else {
											(v215, v216, v217) = (v211, v210, v212);
											break 'b55;
										}
									}
									v218 = bic_r(v186, v215);
									v220 = bsl_w(v218, v104, v140);
									(v201, v202, v203, v204) = (v216, v215, v220, v217);
									break 'b42;
								}
							} else {
								(v201, v202, v203, v204) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v205 = any(&v187);
						if v205 {
							'b61: {
								v261 = ceq_r(v41, splat(2u32 as u32));
								v262 = and_r(v187, v261);
								v263 = bic_r(v187, v261);
								v264 = any(&v262);
								if v264 {
									(v275, v276, v277, v278, v279, v280) = (v262, splat64(0u64 as u64), v201, v202, v203, v204);
									'l60: loop {
										'b71: {
											v281 = any(&v275);
											if v281 {
												v294 = lt64(v276, v104);
												v295 = v294;
												v296 = and_r(v275, v295);
												v297 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
												v299 = and_r(v294, v297);
												v300 = and_r(v275, v299);
												v301 = any(&v300);
												if v301 {
													v304 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v300, v24);
													v305 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v300, v24);
													v307 = ge64(v304, splat64(4294967296u64 as u64));
													v308 = and_r(v300, v307);
													v309 = bsl_r(v308, splat(if false { u32::MAX } else { 0 }), v277);
													v310 = orr_r(v278, v308);
													v311 = bic_r(v300, v310);
													v313 = lt64(splat64(0u64 as u64), v305);
													v314 = and_r(v311, v313);
													v318 = bsl_w(v314, add64(v279, splat64(1u64 as u64)), v279);
													v321 = bsl_w(v314, add64(v280, mul64(v305, v305)), v280);
													v322 = any(&v311);
													if v322 {
														v326 = bsl_w(v311, add64(v276, splat64(1u64 as u64)), v276);
														(v275, v276, v277, v278, v279, v280) = (v311, v326, v309, v310, v318, v321);
														continue 'l60;
													} else {
														(v283, v284, v285, v286) = (v310, v309, v318, v321);
														break 'b71;
													}
												} else {
													(v283, v284, v285, v286) = (v278, v277, v279, v280);
													break 'b71;
												}
											} else {
												(v283, v284, v285, v286) = (v278, v277, v279, v280);
												break 'b71;
											}
										}
										v287 = bic_r(v262, v283);
										v289 = lt64(splat64(1024u64 as u64), v104);
										v290 = and_r(v287, v289);
										v291 = bsl_r(v290, splat(if false { u32::MAX } else { 0 }), v284);
										v292 = orr_r(v283, v290);
										(v269, v270, v271, v272) = (v291, v292, v285, v286);
										break 'b61;
									}
								} else {
									(v269, v270, v271, v272) = (v201, v202, v203, v204);
									break 'b61;
								}
							}
							v273 = any(&v263);
							if v273 {
								'b77: {
									v330 = ceq_r(v41, splat(3u32 as u32));
									v331 = and_r(v263, v330);
									v332 = bic_r(v263, v330);
									v333 = any(&v331);
									if v333 {
										(v345, v346, v347, v348, v349) = (v331, splat64(0u64 as u64), splat64(0u64 as u64), v269, v270);
										'l76: loop {
											'b82: {
												v350 = any(&v345);
												if v350 {
													v357 = lt64(v346, v104);
													v358 = v357;
													v359 = and_r(v345, v358);
													v360 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
													v362 = and_r(v357, v360);
													v363 = and_r(v345, v362);
													v364 = any(&v363);
													if v364 {
														'b87: {
															v367 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v363, v24);
															v369 = bsl_w(v363, add64(v347, v367), v347);
															v370 = lt64(splat64(0u64 as u64), v346);
															v372 = and_r(v370, eq64(v367, splat64(0u64 as u64)));
															v375 = orr_r(v372, ge64(v369, splat64(8192u64 as u64)));
															v376 = and_r(v363, v375);
															v377 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v348);
															v378 = orr_r(v349, v376);
															v379 = bic_r(v363, v378);
															v380 = any(&v379);
															if v380 {
																v383 = i324a57a590b40a4b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v379, v24);
																break 'b87;
															} else {
																break 'b87;
															}
														}
														if v380 {
															v388 = bsl_w(v379, add64(v346, splat64(1u64 as u64)), v346);
															(v345, v346, v347, v348, v349) = (v379, v388, v369, v377, v378);
															continue 'l76;
														} else {
															(v352, v353) = (v378, v377);
															break 'b82;
														}
													} else {
														(v352, v353) = (v349, v348);
														break 'b82;
													}
												} else {
													(v352, v353) = (v349, v348);
													break 'b82;
												}
											}
											v354 = bic_r(v331, v352);
											v355 = any(&v354);
											if v355 {
												v391 = i2b0d8bde26a6041b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v354, v66, v67, v42);
												v393 = bsl_w(v354, v391, v271);
												v394 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v354, v42, v42);
												v396 = lt64(v103, v42);
												v397 = bic_r(v354, v396);
												v399 = lt64(v394, v103);
												v400 = bic_r(v397, v399);
												v403 = bsl_w(v354, bsl_w(v397, bsl_w(v400, v103, v394), v42), v272);
												(v338, v339, v340, v341) = (v353, v352, v393, v403);
												break 'b77;
											} else {
												(v338, v339, v340, v341) = (v353, v352, v271, v272);
												break 'b77;
											}
										}
									} else {
										(v338, v339, v340, v341) = (v269, v270, v271, v272);
										break 'b77;
									}
								}
								v342 = bsl_r(v332, splat(if false { u32::MAX } else { 0 }), v338);
								v343 = orr_r(v339, v332);
								(v191, v192, v193, v194) = (v343, v342, v340, v341);
								break 'b38;
							} else {
								(v191, v192, v193, v194) = (v270, v269, v271, v272);
								break 'b38;
							}
						} else {
							(v191, v192, v193, v194) = (v202, v201, v203, v204);
							break 'b38;
						}
					} else {
						(v191, v192, v193, v194) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v195 = bic_r(v110, v191);
				v196 = any(&v195);
				if v196 {
					v406 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v407 = ceq_r(v406, R([vdupq_n_u32(0); 2]));
					v408 = v407;
					v409 = bic_r(v195, v408);
					v410 = ld_u32(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
					v413 = orr_r(v407, cne_r(v410, a2));
					v414 = and_r(v195, v413);
					v415 = bsl_r(v414, splat(if false { u32::MAX } else { 0 }), v192);
					v416 = orr_r(v191, v414);
					v417 = bic_r(v195, v416);
					v418 = any(&v417);
					if v418 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v42)[last(&v417)] as u64));
						v422 = a3.wrapping_add(8u64);
						(((v422 as u64)) as *mut u64).write_unaligned((l64(v193)[last(&v417)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v194)[last(&v417)] as u64));
						v427 = bsl_r(v417, splat(if true { u32::MAX } else { 0 }), v415);
						v45 = v427;
						break 'b5;
					} else {
						v45 = v415;
						break 'b5;
					}
				} else {
					v45 = v192;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `wave_gate_gate_items_inner`, called.
pub(super) unsafe fn iacd5e4ae8117b861(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_parent`, called.
pub(super) unsafe fn iad384c08280b601d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v22: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(32u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = i3446394ac60eb88b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = i084681b465804d5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn iad459fdf1b96b1f2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v19: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<4>;
	let mut v128: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v159: bool;
	let mut v191: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v215: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v241: R<4>;
	let mut v203: R<4>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v260: R<4>;
	let mut v242: bool;
	let mut v251: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v323: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v335: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v358: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v408: R<2>;
	let mut v411: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v348: R<4>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v427: bool;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<4>;
	let mut v437: R<4>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v477: R<4>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v498: R<4>;
	let mut v499: R<2>;
	let mut v502: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v517: R<4>;
	let mut v522: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v541: R<4>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v551: R<4>;
	let mut v554: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	'b5: {
		v8 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v33 = cat_w(a2, R([vdupq_n_u32(0); 2]));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v37 = add_r(a1, splat(4u32 as u32));
		v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v37), 1);
		v41 = cat_w(v40, R([vdupq_n_u32(0); 2]));
		v42 = add_r(a1, splat(24u32 as u32));
		v45 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v42), 1);
		v49 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v40, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v53 = cne_r(and_r(ge64(v41, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v54 = bic_r(v8, v53);
		v55 = bsl_w(v54, v49, splat64(18446744073709551615u64 as u64));
		v59 = cne_r(and_r(ceq_r(v36, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v59);
		v62 = bsl_w(v60, v45, splat64(0u64 as u64));
		v63 = any(&v61);
		if v63 {
			'b6: {
				v65 = add_r(a1, splat(48u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
				v70 = v68;
				v71 = (18446744073709551608u64 as u32);
				v72 = and_r(v65, splat(v71 as u32));
				v75 = bsl_r(v61, add_r(v72, mul_r(v70, splat(8u32 as u32))), splat(0u32 as u32));
				v79 = cne_r(and_r(ceq_r(v36, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v80 = and_r(v61, v79);
				v81 = bic_r(v61, v79);
				v82 = any(&v80);
				if v82 {
					v87 = mul64(v33, v41);
					v89 = lo::<2, 4>(shr64(v87, (6u64 as u32) % 64));
					v91 = and_r((lo::<2, 4>(v87)), splat(63u32 as u32));
					v93 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v93), 1);
					v97 = add_r(v93, splat(8u32 as u32));
					v100 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v97), 1);
					v103 = shrv64(v96, and_r(lo::<2, 4>(cat_w(and_r(v91, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v104 = shl64(v100, (1u64 as u32) % 64);
					v112 = bsl_w(v80, add64(v45, and_r(orr_r(v103, shlv64(v104, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v91), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
					v115 = v112;
					break 'b6;
				} else {
					v115 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v116 = any(&v81);
				if v116 {
					'b14: {
						v121 = cne_r(and_r(ceq_r(v36, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v122 = and_r(v81, v121);
						v123 = bic_r(v81, v121);
						v124 = any(&v122);
						if v124 {
							'b15: {
								v130 = add_r(a1, splat(32u32 as u32));
								v133 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v130), 1);
								v134 = add_r(a1, splat(40u32 as u32));
								v137 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v134), 1);
								v138 = bsl_w(v122, v137, splat64(0u64 as u64));
								v141 = sar64(v133, ((16i64 as i64) as u32) % 64);
								v142 = and_r(v133, splat64(65535u64 as u64));
								v143 = mul64(v33, v141);
								v147 = bsl_w(v122, add64(v143, shr64(mul64(v33, v142), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v149 = and_r(eq64(v41, splat64(0u64 as u64)), splat(1));
								v151 = bsl_w(v122, mul64(v33, v41), splat64(0u64 as u64));
								v153 = cne_r(v149, splat((0i64 as i32) as u32));
								v154 = bic_r(v122, v153);
								v155 = any(&v154);
								if v155 {
									v162 = lo::<2, 4>(shr64(v151, (6u64 as u32) % 64));
									v164 = and_r((lo::<2, 4>(v151)), splat(63u32 as u32));
									v166 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v169 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v166), 1);
									v170 = add_r(v166, splat(8u32 as u32));
									v173 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v170), 1);
									v176 = shrv64(v169, and_r(lo::<2, 4>(cat_w(and_r(v164, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
									v177 = shl64(v173, (1u64 as u32) % 64);
									v184 = bsl_w(v154, and_r(orr_r(v176, shlv64(v177, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v164), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55), splat64(0u64 as u64));
									v187 = v184;
									break 'b15;
								} else {
									v187 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v191 = bsl_w(v122, add64(add64(add64(v45, v147), v138), v187), splat64(0u64 as u64));
							v158 = v191;
							break 'b14;
						} else {
							v158 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v159 = any(&v123);
						if v159 {
							'b23: {
								v196 = cne_r(and_r(ceq_r(v36, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v197 = and_r(v123, v196);
								v198 = bic_r(v123, v196);
								v199 = any(&v197);
								if v199 {
									'b25: {
										v205 = add_r(a1, splat(12u32 as u32));
										v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v205), 1);
										v210 = bsl_w(v197, cat_w(v208, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
										v215 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v210)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v219 = cne_r(and_r(ge64(v210, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v220 = bic_r(v197, v219);
										v222 = bsl_w(v197, bsl_w(v220, v215, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v223 = add_r(a1, splat(16u32 as u32));
										v226 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v223), 1);
										v227 = cat_w(v226, R([vdupq_n_u32(0); 2]));
										v228 = add_r(a1, splat(56u32 as u32));
										v231 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v228), 1);
										v233 = v231;
										v234 = and_r(v228, splat(v71 as u32));
										v237 = bsl_r(v197, add_r(v234, mul_r(v233, splat(8u32 as u32))), splat(0u32 as u32));
										v238 = bsl_w(v197, v227, splat64(0u64 as u64));
										if v199 {
											(v244, v245, v246, v247, v248, v249) = (v197, v238, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v19);
											'l24: loop {
												'b35: {
													v251 = bsl_w(v244, sub64(v245, v246), v247);
													v255 = cne_r(and_r(lt64(splat64(1u64 as u64), v251), splat(1)), splat((0i64 as i32) as u32));
													v256 = and_r(v244, v255);
													v257 = bic_r(v244, v255);
													v258 = any(&v256);
													if v258 {
														v265 = add64(v246, shr64(v251, (1u64 as u32) % 64));
														v266 = mul64(v265, v210);
														v268 = lo::<2, 4>(shr64(v266, (6u64 as u32) % 64));
														v270 = and_r((lo::<2, 4>(v266)), splat(63u32 as u32));
														v272 = add_r(v237, R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
														v275 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v272), 1);
														v276 = add_r(v272, splat(8u32 as u32));
														v279 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v276), 1);
														v282 = shrv64(v275, and_r(lo::<2, 4>(cat_w(and_r(v270, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
														v283 = shl64(v279, (1u64 as u32) % 64);
														v293 = cne_r(and_r(ge64(v33, and_r(orr_r(v282, shlv64(v283, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v270), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v222)), splat(1)), splat((0i64 as i32) as u32));
														v294 = bic_r(v256, v293);
														v295 = bsl_w(v294, v246, v265);
														v296 = bsl_w(v294, v265, v245);
														v297 = bsl_w(v256, v295, v246);
														v298 = bsl_w(v256, v296, v245);
														(v301, v302) = (v297, v298);
														break 'b35;
													} else {
														(v301, v302) = (v246, v245);
														break 'b35;
													}
												}
												v303 = bsl_w(v257, v301, v248);
												v304 = orr_r(v249, v257);
												v305 = bic_r(v244, v304);
												v306 = any(&v305);
												if v306 {
													(v244, v245, v246, v247, v248, v249) = (v305, v302, v301, v251, v303, v304);
													continue 'l24;
												} else {
													v260 = v303;
													break 'b25;
												}
											}
										} else {
											v260 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v199 {
										v310 = mul64(v260, v41);
										v312 = lo::<2, 4>(shr64(v310, (6u64 as u32) % 64));
										v314 = and_r((lo::<2, 4>(v310)), splat(63u32 as u32));
										v316 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v319 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v316), 1);
										v320 = add_r(v316, splat(8u32 as u32));
										v323 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v320), 1);
										v326 = shrv64(v319, and_r(lo::<2, 4>(cat_w(and_r(v314, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v327 = shl64(v323, (1u64 as u32) % 64);
										v335 = bsl_w(v197, add64(v45, and_r(orr_r(v326, shlv64(v327, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v314), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
										v241 = v335;
										break 'b23;
									} else {
										v241 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v241 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v242 = any(&v198);
								if v242 {
									'b36: {
										v341 = cne_r(and_r(ceq_r(v36, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v342 = and_r(v198, v341);
										v343 = bic_r(v198, v341);
										v344 = any(&v342);
										if v344 {
											v350 = add_r(a1, splat(12u32 as u32));
											v353 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v350), 1);
											v354 = cat_w(v353, R([vdupq_n_u32(0); 2]));
											v358 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v353, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v362 = cne_r(and_r(ge64(v354, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v363 = bic_r(v342, v362);
											v364 = bsl_w(v363, v358, splat64(18446744073709551615u64 as u64));
											v365 = mul64(v33, v354);
											v367 = lo::<2, 4>(shr64(v365, (6u64 as u32) % 64));
											v369 = and_r((lo::<2, 4>(v365)), splat(63u32 as u32));
											v371 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v367.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v374 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v371), 1);
											v375 = add_r(v371, splat(8u32 as u32));
											v378 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v375), 1);
											v381 = shrv64(v374, and_r(lo::<2, 4>(cat_w(and_r(v369, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v382 = shl64(v378, (1u64 as u32) % 64);
											v388 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v369), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v364);
											v389 = add_r(a1, splat(56u32 as u32));
											v392 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v389), 1);
											v394 = v392;
											v395 = and_r(v389, splat(v71 as u32));
											v397 = add_r(v395, mul_r(v394, splat(8u32 as u32)));
											v398 = mul64(v388, v41);
											v400 = lo::<2, 4>(shr64(v398, (6u64 as u32) % 64));
											v402 = and_r((lo::<2, 4>(v398)), splat(63u32 as u32));
											v404 = add_r(v397, R(core::array::from_fn(|r| vshlq_u32(v400.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v407 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v404), 1);
											v408 = add_r(v404, splat(8u32 as u32));
											v411 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v408), 1);
											v414 = shrv64(v407, and_r(lo::<2, 4>(cat_w(and_r(v402, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v415 = shl64(v411, (1u64 as u32) % 64);
											v423 = bsl_w(v342, add64(v45, and_r(orr_r(v414, shlv64(v415, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v402), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
											v426 = v423;
											break 'b36;
										} else {
											v426 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v427 = any(&v343);
										if v427 {
											v429 = add_r(a1, splat(12u32 as u32));
											v432 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v429), 1);
											v433 = cat_w(v432, R([vdupq_n_u32(0); 2]));
											v437 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v432, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v441 = cne_r(and_r(ge64(v433, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v442 = bic_r(v343, v441);
											v443 = bsl_w(v442, v437, splat64(18446744073709551615u64 as u64));
											v444 = add_r(a1, splat(16u32 as u32));
											v447 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v444), 1);
											v448 = cat_w(v447, R([vdupq_n_u32(0); 2]));
											v449 = add_r(a1, splat(56u32 as u32));
											v452 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v449), 1);
											v454 = v452;
											v455 = and_r(v449, splat(v71 as u32));
											v457 = add_r(v455, mul_r(v454, splat(8u32 as u32)));
											v462 = shl64(add64(shr64(add64(mul64(v448, v41), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v463 = shr64(v33, (7u64 as u32) % 64);
											v464 = mul64(v463, v41);
											v466 = lo::<2, 4>(shr64(v464, (6u64 as u32) % 64));
											v468 = and_r((lo::<2, 4>(v464)), splat(63u32 as u32));
											v470 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v466.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v473 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v470), 1);
											v474 = add_r(v470, splat(8u32 as u32));
											v477 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v474), 1);
											v480 = shrv64(v473, and_r(lo::<2, 4>(cat_w(and_r(v468, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v481 = shl64(v477, (1u64 as u32) % 64);
											v487 = and_r(orr_r(v480, shlv64(v481, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v468), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55);
											v489 = add64(v462, mul64(v463, v433));
											v491 = lo::<2, 4>(shr64(v489, (6u64 as u32) % 64));
											v493 = and_r((lo::<2, 4>(v489)), splat(63u32 as u32));
											v495 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v498 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v495), 1);
											v499 = add_r(v495, splat(8u32 as u32));
											v502 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v499), 1);
											v505 = shrv64(v498, and_r(lo::<2, 4>(cat_w(and_r(v493, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v506 = shl64(v502, (1u64 as u32) % 64);
											v512 = and_r(orr_r(v505, shlv64(v506, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v493), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v443);
											v513 = and_r(v512, splat64(127u64 as u64));
											v514 = shr64(v512, (7u64 as u32) % 64);
											v517 = add64(v514, mul64(and_r(v33, splat64(127u64 as u64)), v513));
											v522 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v513)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v526 = cne_r(and_r(ge64(v513, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v527 = bic_r(v343, v526);
											v528 = bsl_w(v527, v522, splat64(18446744073709551615u64 as u64));
											v530 = lo::<2, 4>(shr64(v517, (6u64 as u32) % 64));
											v532 = and_r((lo::<2, 4>(v517)), splat(63u32 as u32));
											v534 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v530.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v537 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v534), 1);
											v538 = add_r(v534, splat(8u32 as u32));
											v541 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v538), 1);
											v544 = shrv64(v537, and_r(lo::<2, 4>(cat_w(and_r(v532, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v545 = shl64(v541, (1u64 as u32) % 64);
											v551 = and_r(orr_r(v544, shlv64(v545, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v532), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v528);
											v554 = bsl_w(v343, add64(add64(v45, v487), v551), v426);
											v557 = v554;
											break 'b41;
										} else {
											v557 = v426;
											break 'b41;
										}
									}
									v558 = bsl_w(v198, v557, v241);
									v347 = v558;
									break 'b34;
								} else {
									v347 = v241;
									break 'b34;
								}
							}
							v348 = bsl_w(v123, v347, v158);
							v202 = v348;
							break 'b20;
						} else {
							v202 = v158;
							break 'b20;
						}
					}
					v203 = bsl_w(v81, v202, v115);
					v127 = v203;
					break 'b11;
				} else {
					v127 = v115;
					break 'b11;
				}
			}
			v128 = bsl_w(v61, v127, v62);
			v85 = v128;
			break 'b5;
		} else {
			v85 = v62;
			break 'b5;
		}
	}
	return v85;
}

