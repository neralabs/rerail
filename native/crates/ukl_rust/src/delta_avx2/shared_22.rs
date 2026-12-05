//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58f32d70ae99f969(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v52: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v116: R<1>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u64;
	let mut v184: bool;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v194: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: R<1>;
	v10 = k;
	v52 = 0u64;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64).wrapping_add(7936);
	v60 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v87 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v92 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v87, splat(v92 as u32));
			v94 = v93;
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v99 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v100 = (v99 != 0u32);
					if v100 {
						v115 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v113 = bsl_r(v95, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
						v115 = v113;
						break 'b8;
					}
				}
				v116 = bsl_r(v95, v115, v93);
				v103 = v116;
				break 'b7;
			} else {
				v103 = v93;
				break 'b7;
			}
		}
		v104 = v103;
		v105 = and_r(v10, v104);
		v106 = bic_r(v10, v105);
		v107 = any(&v106);
		if v107 {
			v119 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v119);
			v122 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v122);
			v125 = (((v123.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v125 as u32), v87), splat(3u32 as u32))));
			v132 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v106, v129), 1);
			v133 = (((v76 as u64)) as *const u32).read_unaligned();
			v136 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v137 = and_r(v106, v136);
			v138 = orr_r(v105, v137);
			v139 = bic_r(v106, v138);
			v140 = any(&v139);
			if v140 {
				v143 = v73.wrapping_add(20u64);
				v144 = (((v143 as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v139, v59, v144);
				v146 = ieefdbdf2e071fce6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v139, v120, v145, v123, v87, v133, 3u32);
				v148 = ceq_r(v146, splat(4294967295u32 as u32));
				v149 = and_r(v139, v148);
				v150 = orr_r(v138, v149);
				v151 = bic_r(v139, v150);
				v152 = any(&v151);
				if v152 {
					'b17: {
						v155 = (cx.fp as u64).wrapping_add(21248);
						v156 = v73.wrapping_add(24u64);
						v157 = (((v156 as u64)) as *const u32).read_unaligned();
						v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v157);
						v160 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v161 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v160);
						v163 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v165 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v166 = (cx.fp as u64).wrapping_add(22784);
						ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v73, v158, v161, 8u32, v163, v165);
						v168 = (cx.fp as u64).wrapping_add(28160);
						core::ptr::copy((v168 as u64) as *const u8, (v166 as u64) as *mut u8, 48);
						core::ptr::copy((v166 as u64) as *const u8, (v155 as u64) as *mut u8, 48);
						v171 = i472e3da6c54709c7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v120, v123, v87, v133);
						v172 = v171;
						v173 = and_r(v151, v172);
						v174 = bic_r(v151, v172);
						v175 = any(&v173);
						if v175 {
							v179 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v173, v59, v179);
							v183 = v180;
							break 'b17;
						} else {
							v183 = v52;
							break 'b17;
						}
					}
					'b20: {
						v184 = any(&v174);
						if v184 {
							v187 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v59, v187);
							v189 = bsl_w(v174, splat64(v188 as u64), splat64(v183 as u64));
							v192 = v189;
							break 'b20;
						} else {
							v192 = splat64(v183 as u64);
							break 'b20;
						}
					}
					v194 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v194);
					v197 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v197);
					v199 = (((v143 as u64)) as *const u32).read_unaligned();
					v200 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v199);
					v201 = (((v156 as u64)) as *const u32).read_unaligned();
					v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v201);
					v204 = i6c5af2f88dfec28a(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, splat64(v59 as u64), splat64(v120 as u64), splat64(v195 as u64), splat64(v198 as u64), splat64(v200 as u64), splat64(v202 as u64), splat64(v155 as u64), splat64(v123 as u64), v87, v146, 3u32, v192, and_r(v132, splat(268435455u32 as u32)));
					return ;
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

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58fcd59b5962f334(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v195: R<1>;
	let mut v211: u32;
	let mut v212: bool;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v215: bool;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v234: u64;
	let mut v235: bool;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v227: u32;
	let mut v247: u32;
	let mut v248: u64;
	let mut v250: u32;
	let mut v251: bool;
	let mut v255: u32;
	let mut v256: bool;
	let mut v259: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v275: u32;
	let mut v277: u32;
	let mut v283: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v299: R<1>;
	let mut v304: u32;
	let mut v305: u64;
	let mut v307: u32;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v332: R<1>;
	let mut v333: u32;
	let mut v334: R<1>;
	let mut v793: u32;
	let mut v794: R<2>;
	let mut v796: R<2>;
	let mut v317: u32;
	let mut v319: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v335: bool;
	let mut v800: R<1>;
	let mut v801: u32;
	let mut v802: R<1>;
	let mut v322: u32;
	let mut v343: u32;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v337: R<1>;
	let mut v803: bool;
	let mut v954: R<1>;
	let mut v955: u32;
	let mut v956: R<1>;
	let mut v350: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v805: R<1>;
	let mut v957: bool;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v819: u32;
	let mut v820: bool;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v959: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v427: bool;
	let mut v823: u32;
	let mut v830: u32;
	let mut v833: R<1>;
	let mut v836: R<1>;
	let mut v857: u32;
	let mut v858: u64;
	let mut v859: u32;
	let mut v860: u32;
	let mut v864: R<2>;
	let mut v967: u32;
	let mut v968: bool;
	let mut v371: u32;
	let mut v377: u32;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: bool;
	let mut v868: R<1>;
	let mut v869: u32;
	let mut v870: R<1>;
	let mut v871: R<2>;
	let mut v976: R<1>;
	let mut v972: bool;
	let mut v974: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: u32;
	let mut v449: R<1>;
	let mut v450: u32;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v841: u32;
	let mut v843: R<1>;
	let mut v846: R<1>;
	let mut v872: bool;
	let mut v944: u32;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: bool;
	let mut v1008: u32;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<1>;
	let mut v453: bool;
	let mut v847: R<1>;
	let mut v848: bool;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v984: u32;
	let mut v990: u64;
	let mut v994: R<1>;
	let mut v997: R<1>;
	let mut v1015: R<1>;
	let mut v1016: u32;
	let mut v1017: R<1>;
	let mut v405: R<2>;
	let mut v406: u64;
	let mut v408: u64;
	let mut v411: R<1>;
	let mut v412: u32;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v850: u32;
	let mut v880: u32;
	let mut v881: bool;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v1018: bool;
	let mut v1131: u64;
	let mut v1132: u64;
	let mut v418: R<1>;
	let mut v420: u32;
	let mut v466: u32;
	let mut v471: u32;
	let mut v473: u32;
	let mut v478: u32;
	let mut v482: u32;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v457: bool;
	let mut v897: R<1>;
	let mut v885: u32;
	let mut v892: u32;
	let mut v895: R<1>;
	let mut v1001: u32;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: bool;
	let mut v1020: R<1>;
	let mut v489: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v1034: u32;
	let mut v1035: bool;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v573: R<1>;
	let mut v574: u64;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v902: u32;
	let mut v904: R<1>;
	let mut v907: R<1>;
	let mut v1038: bool;
	let mut v1040: R<1>;
	let mut v1043: R<1>;
	let mut v1058: u32;
	let mut v1059: u64;
	let mut v1060: u32;
	let mut v1061: u32;
	let mut v1065: R<2>;
	let mut v502: u32;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: bool;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v1069: R<1>;
	let mut v1070: u32;
	let mut v1071: R<1>;
	let mut v1072: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v507: bool;
	let mut v563: u32;
	let mut v585: u64;
	let mut v586: bool;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: bool;
	let mut v927: R<1>;
	let mut v928: R<2>;
	let mut v1051: u32;
	let mut v1073: bool;
	let mut v1123: u32;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v590: R<1>;
	let mut v932: u32;
	let mut v934: R<1>;
	let mut v935: u32;
	let mut v938: R<2>;
	let mut v929: R<1>;
	let mut v930: bool;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v560: u32;
	let mut v523: u32;
	let mut v524: u64;
	let mut v526: u32;
	let mut v593: u32;
	let mut v594: u64;
	let mut v597: R<1>;
	let mut v598: u32;
	let mut v941: u32;
	let mut v1081: u32;
	let mut v1082: bool;
	let mut v531: u32;
	let mut v534: u32;
	let mut v599: bool;
	let mut v1089: R<1>;
	let mut v1086: bool;
	let mut v1087: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: bool;
	let mut v538: bool;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v625: R<1>;
	let mut v626: u32;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v1097: u32;
	let mut v1103: u64;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1110: R<1>;
	let mut v1112: R<2>;
	let mut v1115: R<1>;
	let mut v1116: R<2>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v622: u32;
	let mut v629: bool;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v546: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v1120: u32;
	let mut v639: u32;
	let mut v644: u32;
	let mut v646: u32;
	let mut v651: u32;
	let mut v655: u32;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v675: u32;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v680: bool;
	let mut v784: u32;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v781: u32;
	let mut v690: u32;
	let mut v691: u32;
	let mut v693: R<1>;
	let mut v698: u32;
	let mut v699: u64;
	let mut v701: u32;
	let mut v706: u32;
	let mut v709: u32;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v720: R<1>;
	let mut v722: R<2>;
	let mut v725: R<1>;
	let mut v729: R<1>;
	let mut v733: R<1>;
	let mut v735: R<2>;
	let mut v752: R<1>;
	let mut v753: u32;
	let mut v754: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v769: u32;
	let mut v770: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v778: u32;
	v24 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v24, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v24, v131);
		v133 = bic_r(v24, v132);
		v134 = any(&v133);
		if v134 {
			v146 = cne_r(v114, splat(0u32 as u32));
			v147 = and_r(v133, v146);
			v148 = orr_r(v132, v147);
			v149 = bic_r(v133, v148);
			v150 = any(&v149);
			if v150 {
				v154 = (((v100.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v154);
				v157 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v157);
				v160 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v161 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v160);
				v163 = (((v100.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v164 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v163);
				v166 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v166);
				v169 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v169);
				v171 = (((v103 as u64)) as *const u32).read_unaligned();
				v173 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v176 = (cx.fp as u64).wrapping_add(22528);
				v177 = v100.wrapping_add(56u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v178);
				v180 = v100.wrapping_add(60u64);
				v181 = (((v180 as u64)) as *const u32).read_unaligned();
				v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v181);
				v183 = (cx.fp as u64).wrapping_add(24064);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v100, v179, v182, 5u32, v173, 2u32);
				v185 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v185 as u64) as *const u8, (v183 as u64) as *mut u8, 48);
				core::ptr::copy((v183 as u64) as *const u8, (v176 as u64) as *mut u8, 48);
				(v190, v191, v192) = (v149, 0u32, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v193 = any(&v190);
						if v193 {
							v206 = splat(if ((v191 < v175)) { u32::MAX } else { 0 });
							v207 = and_r(v190, v206);
							v208 = any(&v207);
							if v208 {
								'b23: {
									v211 = i5f79513eccbe5348(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v207, v155, v164, v167, v191, v171, v173);
									v212 = (v211 != 4294967295u32);
									if v212 {
										v215 = ice81817f7d6ac388(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v207, v155, v164, v167, v191, v171);
										v216 = bsl_r(v207, splat(if v215 { u32::MAX } else { 0 }), splat(if v212 { u32::MAX } else { 0 }));
										v219 = v216;
										break 'b23;
									} else {
										v219 = splat(if v212 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v220 = v219;
								v221 = and_r(v207, v220);
								v223 = bsl_r(v221, add_r(v192, splat(1u32 as u32)), v192);
								v224 = bic_r(v207, v148);
								v225 = any(&v224);
								if v225 {
									v227 = v191.wrapping_add(1u32);
									(v190, v191, v192) = (v224, v227, v223);
									continue 'l13;
								} else {
									v195 = v223;
									break 'b18;
								}
							} else {
								v195 = v192;
								break 'b18;
							}
						} else {
							v195 = v192;
							break 'b18;
						}
					}
					'b24: {
						v196 = (((v177 as u64)) as *const u32).read_unaligned();
						v197 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v196);
						v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v200 = cgt_r(v195, splat(0u32 as u32));
						v201 = v200;
						v202 = and_r(v149, v201);
						v203 = any(&v202);
						if v203 {
							v234 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v199 as u32), v195))), R([vdupq_n_u32(0); 1])))[first(&v202) & 7] as u64);
							v235 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v202, v111, 14u32, v234);
							v237 = bsl_r(v202, splat(if ((!v235)) { u32::MAX } else { 0 }), v200);
							v240 = v237;
							break 'b24;
						} else {
							v240 = v200;
							break 'b24;
						}
					}
					v241 = v240;
					v242 = and_r(v149, v241);
					v243 = orr_r(v148, v242);
					v244 = bic_r(v149, v243);
					v245 = any(&v244);
					if v245 {
						'b31: {
							v247 = (((v177 as u64)) as *const u32).read_unaligned();
							v248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v86, v247);
							v250 = (((v248.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v251 = (v250 != 0u32);
							if v251 {
								v255 = (((v248.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v256 = (v255 == 0u32);
								v259 = v256;
								break 'b31;
							} else {
								v259 = v251;
								break 'b31;
							}
						}
						'b36: {
							v260 = splat(if v259 { u32::MAX } else { 0 });
							v261 = and_r(v244, v260);
							v262 = any(&v261);
							if v262 {
								'b38: {
									if v262 {
										(v270, v271, v272, v273) = (v261, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l37: loop {
											'b49: {
												v275 = v173.wrapping_mul(8u32).wrapping_add(v271);
												v277 = (((base_on(&v270, (v164.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v283 = (((base_on(&v270, (v164.wrapping_add(((v277.wrapping_add(128u32.wrapping_mul(v275)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v286 = splat(if ((!((v283 != 0u32)))) { u32::MAX } else { 0 });
												v287 = and_r(v270, v286);
												v288 = bic_r(v270, v287);
												v289 = bic_r(v288, v243);
												v290 = any(&v289);
												if v290 {
													v299 = bsl_r(v289, splat(if true { u32::MAX } else { 0 }), v272);
													v304 = (((v100.wrapping_add((((5u32.wrapping_add(v271) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v305 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v289, v86, v304);
													v307 = (((v305.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													if ((v307 == 810440018u32)) {
														v317 = (((v305.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v319 = bsl_r(v289, add_r(v273, splat(v317 as u32)), v273);
														(v311, v312) = (v299, v319);
														break 'b49;
													} else {
														(v311, v312) = (v299, v273);
														break 'b49;
													}
												} else {
													(v311, v312) = (v272, v273);
													break 'b49;
												}
											}
											v313 = bic_r(v270, v243);
											v314 = any(&v313);
											if v314 {
												v322 = v271.wrapping_add(1u32);
												if v314 {
													if ((v322 < 8u32)) {
														(v270, v271, v272, v273) = (v313, v322, v311, v312);
														continue 'l37;
													} else {
														(v292, v293) = (v312, v311);
														break 'b38;
													}
												} else {
													(v292, v293) = (v312, v311);
													break 'b38;
												}
											} else {
												(v292, v293) = (v312, v311);
												break 'b38;
											}
										}
									} else {
										(v292, v293) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b38;
									}
								}
								v294 = bic_r(v261, v243);
								v295 = any(&v294);
								if v295 {
									(v332, v333, v334) = (v294, 0u32, v292);
									'l50: loop {
										'b64: {
											v335 = any(&v332);
											if v335 {
												v343 = (((v164.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v345 = splat(if ((v333 < v343)) { u32::MAX } else { 0 });
												v346 = and_r(v332, v345);
												v347 = any(&v346);
												if v347 {
													'b79: {
														v350 = 8u32.wrapping_mul(v333);
														v356 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v350.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v357 = (v356 != 4294967295u32);
														if v357 {
															v362 = bsl_r(v346, splat(if ((v356.checked_div(8u32).unwrap_or(0) == v173)) { u32::MAX } else { 0 }), splat(if v357 { u32::MAX } else { 0 }));
															v365 = v362;
															break 'b79;
														} else {
															v365 = splat(if v357 { u32::MAX } else { 0 });
															break 'b79;
														}
													}
													'b100: {
														v366 = v365;
														v367 = and_r(v346, v366);
														v368 = any(&v367);
														if v368 {
															v371 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v377 = (((v164.wrapping_add(((v371.wrapping_add(128u32.wrapping_mul(v356)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v379 = bsl_r(v367, splat(if ((v377 != 0u32)) { u32::MAX } else { 0 }), v365);
															v382 = v379;
															break 'b100;
														} else {
															v382 = v365;
															break 'b100;
														}
													}
													'b126: {
														v383 = v382;
														v384 = and_r(v346, v383);
														v385 = any(&v384);
														if v385 {
															'b139: {
																v392 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v350.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v393 = fla((cx.fp as u64).wrapping_add(31744), 176);
																cpy(at((cx.fp as u64).wrapping_add(31744), iota(0), 176), [(v86 as u64); 8], &v384, 176);
																v396 = splat(if ((v392 == 4294967295u32)) { u32::MAX } else { 0 });
																v397 = bic_r(v384, v396);
																v398 = any(&v397);
																if v398 {
																	v405 = fla((cx.fp as u64).wrapping_add(37632), 80);
																	v406 = (l64(v393)[first(&v397) & 7] as u64);
																	ia3593d3b56f6f529(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v397, v406, v392);
																	v408 = (cx.fp as u64).wrapping_add(49664);
																	cpy(at((cx.fp as u64).wrapping_add(37632), iota(0), 80), [(v408 as u64); 8], &v397, 80);
																	v411 = ld_u32(((cx.fp as u64).wrapping_add(37632).wrapping_add(48u64)) as *const u8, iota(0), 80);
																	v412 = (((cx.fp as u64).wrapping_add(37632).wrapping_add(48u64).wrapping_add(first(&v397) as u64 * 80)) as *const u32).read_unaligned();
																	v413 = bsl_r(v397, splat(v412 as u32), splat(0u32 as u32));
																	v416 = v413;
																	break 'b139;
																} else {
																	v416 = splat(0u32 as u32);
																	break 'b139;
																}
															}
															v418 = bsl_r(v384, add_r(v334, v416), v334);
															v401 = v418;
															break 'b126;
														} else {
															v401 = v334;
															break 'b126;
														}
													}
													v402 = bic_r(v346, v243);
													v403 = any(&v402);
													if v403 {
														v420 = v333.wrapping_add(1u32);
														(v332, v333, v334) = (v402, v420, v401);
														continue 'l50;
													} else {
														v337 = v401;
														break 'b64;
													}
												} else {
													v337 = v334;
													break 'b64;
												}
											} else {
												v337 = v334;
												break 'b64;
											}
										}
										v338 = v293;
										v339 = and_r(v294, v338);
										v340 = any(&v339);
										if v340 {
											(v425, v426) = (v339, splat(16u32 as u32));
											'l80: loop {
												'b103: {
													v427 = any(&v425);
													if v427 {
														v439 = clt_r(v426, mul_r(splat(2u32 as u32), v337));
														v440 = and_r(v425, v439);
														v441 = any(&v440);
														if v441 {
															v445 = bsl_r(v440, mul_r(v426, splat(2u32 as u32)), v426);
															v446 = bic_r(v440, v243);
															(v425, v426) = (v446, v445);
															continue 'l80;
														} else {
															break 'b103;
														}
													} else {
														break 'b103;
													}
												}
												v429 = bic_r(v339, v243);
												v431 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v426));
												v432 = add_r(v431, splat(4u32 as u32));
												v433 = add_r(v432, splat(160u32 as u32));
												v435 = (((base_on(&v429, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												(v449, v450, v451, v452) = (v429, 0u32, splat(0u32 as u32), v433);
												'l114: loop {
													'b144: {
														v453 = any(&v449);
														if v453 {
															v460 = splat(if ((v450 < v435)) { u32::MAX } else { 0 });
															v461 = and_r(v449, v460);
															v462 = any(&v461);
															if v462 {
																v466 = (((v155.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																v471 = (((v155.wrapping_add(((v466.wrapping_add(4u32.wrapping_mul(v450)) as u64))) as u64)) as *const u32).read_unaligned();
																v473 = (((v155.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v478 = (((v155.wrapping_add(((v473.wrapping_add(4u32.wrapping_mul(v471)) as u64))) as u64)) as *const u32).read_unaligned();
																v482 = (((v155.wrapping_add(((v478.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v485, v486, v487, v488) = (v461, 1u32, v451, v452);
																'l151: loop {
																	'b170: {
																		v489 = any(&v485);
																		if v489 {
																			v497 = splat(if ((v486 < v482)) { u32::MAX } else { 0 });
																			v498 = and_r(v485, v497);
																			v499 = any(&v498);
																			if v499 {
																				'b190: {
																					v502 = i22ac71f3e93df6b3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v155, v164, v173, v450, v486);
																					if ((v502 == 0u32)) {
																						(v512, v513) = (v487, v488);
																						break 'b190;
																					} else {
																						v507 = ifb4cdaa292061ebc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v155, v164, v173, v450, v486, v502);
																						if ((!v507)) {
																							(v512, v513) = (v487, v488);
																							break 'b190;
																						} else {
																							if v499 {
																								'b219: {
																									v523 = (((v100.wrapping_add((((5u32.wrapping_add(((v502.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v524 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v86, v523);
																									v526 = (((v524.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									if ((v526 == 810440018u32)) {
																										v531 = (((v524.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v534 = v531;
																										break 'b219;
																									} else {
																										v534 = 0u32;
																										break 'b219;
																									}
																								}
																								(v536, v537) = (v498, splat(16u32 as u32));
																								'l223: loop {
																									'b237: {
																										v538 = any(&v536);
																										if v538 {
																											v550 = clt_r(v537, splat(2u32.wrapping_mul(v534) as u32));
																											v551 = and_r(v536, v550);
																											v552 = any(&v551);
																											if v552 {
																												v556 = bsl_r(v551, mul_r(v537, splat(2u32 as u32)), v537);
																												v557 = bic_r(v551, v243);
																												(v536, v537) = (v557, v556);
																												continue 'l223;
																											} else {
																												break 'b237;
																											}
																										} else {
																											break 'b237;
																										}
																									}
																									v540 = bic_r(v498, v243);
																									v542 = bsl_r(v540, add_r(v487, splat(1u32 as u32)), v487);
																									v546 = bsl_r(v540, add_r(v488, mul_r(splat(4u32 as u32), add_r(v537, splat(v534 as u32)))), v488);
																									(v512, v513) = (v542, v546);
																									break 'b190;
																								}
																							} else {
																								(v512, v513) = (v487, v488);
																								break 'b190;
																							}
																						}
																					}
																				}
																				v514 = bic_r(v498, v243);
																				v515 = any(&v514);
																				if v515 {
																					v560 = v486.wrapping_add(1u32);
																					(v485, v486, v487, v488) = (v514, v560, v512, v513);
																					continue 'l151;
																				} else {
																					(v491, v492) = (v512, v513);
																					break 'b170;
																				}
																			} else {
																				(v491, v492) = (v487, v488);
																				break 'b170;
																			}
																		} else {
																			(v491, v492) = (v487, v488);
																			break 'b170;
																		}
																	}
																	v493 = bic_r(v461, v243);
																	v494 = any(&v493);
																	if v494 {
																		v563 = v450.wrapping_add(1u32);
																		(v449, v450, v451, v452) = (v493, v563, v491, v492);
																		continue 'l114;
																	} else {
																		(v455, v456) = (v491, v492);
																		break 'b144;
																	}
																}
															} else {
																(v455, v456) = (v451, v452);
																break 'b144;
															}
														} else {
															(v455, v456) = (v451, v452);
															break 'b144;
														}
													}
													v457 = any(&v429);
													if v457 {
														'b171: {
															v567 = cgt_r(v455, splat(8u32 as u32));
															v568 = and_r(v429, v567);
															v569 = any(&v568);
															if v569 {
																{ let a = [(v248.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v568); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v574 = v111.wrapping_add(360u64);
																(((v574 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v577 = orr_r(v243, v568);
																v580 = v577;
																break 'b171;
															} else {
																v580 = v243;
																break 'b171;
															}
														}
														v581 = bic_r(v429, v580);
														v582 = any(&v581);
														if v582 {
															v585 = (l64(cat_w(v456, R([vdupq_n_u32(0); 1])))[first(&v581) & 7] as u64);
															v586 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v581, v111, 15u32, v585);
															if ((!v586)) {
																v590 = orr_r(v580, v581);
																v266 = v590;
																break 'b36;
															} else {
																if v582 {
																	v593 = (((v180 as u64)) as *const u32).read_unaligned();
																	v594 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v581, v86, v593);
																	(v597, v598) = (v581, 0u32);
																	'l216: loop {
																		'b226: {
																			v599 = any(&v597);
																			if v599 {
																				v608 = clt_r(splat(v598 as u32), v426);
																				v609 = and_r(v597, v608);
																				v610 = any(&v609);
																				if v610 {
																					(((v594.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v598)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v618 = bic_r(v609, v580);
																					v619 = any(&v618);
																					if v619 {
																						v622 = v598.wrapping_add(1u32);
																						(v597, v598) = (v618, v622);
																						continue 'l216;
																					} else {
																						break 'b226;
																					}
																				} else {
																					break 'b226;
																				}
																			} else {
																				break 'b226;
																			}
																		}
																		(((v594.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v426)[last(&v581)] as u32));
																		{ let i = words1(v431); stj_u32(v581, v455, |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v625, v626, v627, v628) = (v581, 0u32, splat(0u32 as u32), v433);
																		'l233: loop {
																			'b244: {
																				v629 = any(&v625);
																				if v629 {
																					v633 = splat(if ((v626 < v435)) { u32::MAX } else { 0 });
																					v634 = and_r(v625, v633);
																					v635 = any(&v634);
																					if v635 {
																						v639 = (((v155.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v644 = (((v155.wrapping_add(((v639.wrapping_add(4u32.wrapping_mul(v626)) as u64))) as u64)) as *const u32).read_unaligned();
																						v646 = (((v155.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v651 = (((v155.wrapping_add(((v646.wrapping_add(4u32.wrapping_mul(v644)) as u64))) as u64)) as *const u32).read_unaligned();
																						v655 = (((v155.wrapping_add(((v651.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v658, v659, v660, v661) = (v634, 1u32, v627, v628);
																						'l245: loop {
																							'b252: {
																								v662 = any(&v658);
																								if v662 {
																									v670 = splat(if ((v659 < v655)) { u32::MAX } else { 0 });
																									v671 = and_r(v658, v670);
																									v672 = any(&v671);
																									if v672 {
																										'b257: {
																											v675 = i22ac71f3e93df6b3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v671, v155, v164, v173, v626, v659);
																											if ((v675 == 0u32)) {
																												(v685, v686) = (v660, v661);
																												break 'b257;
																											} else {
																												v680 = ifb4cdaa292061ebc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v671, v155, v164, v173, v626, v659, v675);
																												if ((!v680)) {
																													(v685, v686) = (v660, v661);
																													break 'b257;
																												} else {
																													if v672 {
																														'b266: {
																															v690 = v675.wrapping_sub(1u32);
																															v691 = (v690 & 255u32);
																															v693 = add_r(v432, mul_r(splat(20u32 as u32), v660));
																															v698 = (((v100.wrapping_add((((5u32.wrapping_add(v691) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v699 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v671, v86, v698);
																															v701 = (((v699.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v701 == 810440018u32)) {
																																v706 = (((v699.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v709 = v706;
																																break 'b266;
																															} else {
																																v709 = 0u32;
																																break 'b266;
																															}
																														}
																														(v711, v712) = (v671, splat(16u32 as u32));
																														'l267: loop {
																															'b272: {
																																v713 = any(&v711);
																																if v713 {
																																	v742 = clt_r(v712, splat(2u32.wrapping_mul(v709) as u32));
																																	v743 = and_r(v711, v742);
																																	v744 = any(&v743);
																																	if v744 {
																																		v748 = bsl_r(v743, mul_r(v712, splat(2u32 as u32)), v712);
																																		v749 = bic_r(v743, v580);
																																		(v711, v712) = (v749, v748);
																																		continue 'l267;
																																	} else {
																																		break 'b272;
																																	}
																																} else {
																																	break 'b272;
																																}
																															}
																															v715 = bic_r(v671, v580);
																															v716 = add_r(v693, splat(0u32 as u32));
																															{ let i = words1(v716); stj_u32(v715, splat(v691 as u32), |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v720 = add_r(v693, splat(4u32 as u32));
																															v722 = add64(splat64(v594 as u64), cat_w(v720, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v720); stj_u32(v715, splat(v690.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v725 = add_r(v693, splat(8u32 as u32));
																															{ let i = words1(v725); stj_u32(v715, v712, |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v729 = add_r(v693, splat(12u32 as u32));
																															{ let i = words1(v729); stj_u32(v715, v661, |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v733 = add_r(v693, splat(16u32 as u32));
																															v735 = add64(splat64(v594 as u64), cat_w(v733, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v733); stj_u32(v715, add_r(v661, mul_r(splat(4u32 as u32), v712)), |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v752, v753) = (v715, 0u32);
																															'l273: loop {
																																'b278: {
																																	v754 = any(&v752);
																																	if v754 {
																																		v764 = clt_r(splat(v753 as u32), v712);
																																		v765 = and_r(v752, v764);
																																		v766 = any(&v765);
																																		if v766 {
																																			v769 = 4u32.wrapping_mul(v753);
																																			v770 = add_r(v661, splat(v769 as u32));
																																			{ let i = words1(v770); stj_u32(v765, splat(0u32 as u32), |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v774 = bic_r(v765, v580);
																																			v775 = any(&v774);
																																			if v775 {
																																				v778 = v753.wrapping_add(1u32);
																																				(v752, v753) = (v774, v778);
																																				continue 'l273;
																																			} else {
																																				break 'b278;
																																			}
																																		} else {
																																			break 'b278;
																																		}
																																	} else {
																																		break 'b278;
																																	}
																																}
																																v759 = bsl_r(v715, add_r(v661, mul_r(splat(4u32 as u32), add_r(v712, splat(v709 as u32)))), v661);
																																v761 = bsl_r(v715, add_r(v660, splat(1u32 as u32)), v660);
																																(v685, v686) = (v761, v759);
																																break 'b257;
																															}
																														}
																													} else {
																														(v685, v686) = (v660, v661);
																														break 'b257;
																													}
																												}
																											}
																										}
																										v687 = bic_r(v671, v580);
																										v688 = any(&v687);
																										if v688 {
																											v781 = v659.wrapping_add(1u32);
																											(v658, v659, v660, v661) = (v687, v781, v685, v686);
																											continue 'l245;
																										} else {
																											(v664, v665) = (v685, v686);
																											break 'b252;
																										}
																									} else {
																										(v664, v665) = (v660, v661);
																										break 'b252;
																									}
																								} else {
																									(v664, v665) = (v660, v661);
																									break 'b252;
																								}
																							}
																							v666 = bic_r(v634, v580);
																							v667 = any(&v666);
																							if v667 {
																								v784 = v626.wrapping_add(1u32);
																								(v625, v626, v627, v628) = (v666, v784, v664, v665);
																								continue 'l233;
																							} else {
																								break 'b244;
																							}
																						}
																					} else {
																						break 'b244;
																					}
																				} else {
																					break 'b244;
																				}
																			}
																			if v582 {
																				(((v248.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v426)[last(&v581)] as u32));
																				v266 = v580;
																				break 'b36;
																			} else {
																				v266 = v580;
																				break 'b36;
																			}
																		}
																	}
																} else {
																	v266 = v580;
																	break 'b36;
																}
															}
														} else {
															v266 = v580;
															break 'b36;
														}
													} else {
														v266 = v243;
														break 'b36;
													}
												}
											}
										} else {
											v266 = v243;
											break 'b36;
										}
									}
								} else {
									v266 = v243;
									break 'b36;
								}
							} else {
								v266 = v243;
								break 'b36;
							}
						}
						v267 = bic_r(v244, v266);
						v268 = any(&v267);
						if v268 {
							'b52: {
								if v268 {
									(v793, v794) = (0u32, splat64(0u64 as u64));
									'l51: loop {
										(v800, v801, v802) = (v267, 0u32, splat(0u32 as u32));
										'l57: loop {
											'b76: {
												v803 = any(&v800);
												if v803 {
													v814 = splat(if ((v801 < v175)) { u32::MAX } else { 0 });
													v815 = and_r(v800, v814);
													v816 = any(&v815);
													if v816 {
														'b92: {
															v819 = ia84b9a6e662ff38c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v815, v86, v155, v158, v161, v164, v176, v167, v170, v801, v171, v173);
															v820 = (v819 != 4294967295u32);
															if v820 {
																v823 = i72bc45ae36d16264(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v815, v155, v164, v167, v801, v171);
																v830 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v823).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v833 = bsl_r(v815, splat(if ((v830.checked_rem(8u32).unwrap_or(0) == v793)) { u32::MAX } else { 0 }), splat(if v820 { u32::MAX } else { 0 }));
																v836 = v833;
																break 'b92;
															} else {
																v836 = splat(if v820 { u32::MAX } else { 0 });
																break 'b92;
															}
														}
														'b115: {
															v837 = v836;
															v838 = and_r(v815, v837);
															v839 = any(&v838);
															if v839 {
																v841 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v838, v170, v819);
																v843 = bsl_r(v838, add_r(v802, splat(v841 as u32)), v802);
																v846 = v843;
																break 'b115;
															} else {
																v846 = v802;
																break 'b115;
															}
														}
														v847 = bic_r(v815, v266);
														v848 = any(&v847);
														if v848 {
															v850 = v801.wrapping_add(1u32);
															(v800, v801, v802) = (v847, v850, v846);
															continue 'l57;
														} else {
															v805 = v846;
															break 'b76;
														}
													} else {
														v805 = v802;
														break 'b76;
													}
												} else {
													v805 = v802;
													break 'b76;
												}
											}
											'b95: {
												v807 = ceq_r(v805, splat(0u32 as u32));
												v808 = and_r(v267, v807);
												v809 = bic_r(v267, v808);
												v810 = bic_r(v809, v266);
												v811 = any(&v810);
												if v811 {
													'b106: {
														v857 = (((v100.wrapping_add((((5u32.wrapping_add(v793) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v858 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v810, v86, v857);
														v859 = (words1(v805)[first(&v810) & 7] as u32);
														v860 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v810, v858, v859);
														if ((v860 == 4294967295u32)) {
															(v868, v869, v870, v871) = (v810, 0u32, splat(268435455u32 as u32), v794);
															break 'b106;
														} else {
															(v868, v869, v870, v871) = (v810, 0u32, splat(v860 as u32), v794);
															break 'b106;
														}
													}
													'l106: loop {
														v872 = any(&v868);
														if v872 {
															v875 = splat(if ((v869 < v175)) { u32::MAX } else { 0 });
															v876 = and_r(v868, v875);
															v877 = any(&v876);
															if v877 {
																'b154: {
																	v880 = ia84b9a6e662ff38c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v876, v86, v155, v158, v161, v164, v176, v167, v170, v869, v171, v173);
																	v881 = (v880 == 4294967295u32);
																	if v881 {
																		v897 = splat(if v881 { u32::MAX } else { 0 });
																		break 'b154;
																	} else {
																		v885 = i72bc45ae36d16264(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v876, v155, v164, v167, v869, v171);
																		v892 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v885).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		v895 = bsl_r(v876, splat(if ((v892.checked_rem(8u32).unwrap_or(0) != v793)) { u32::MAX } else { 0 }), splat(if v881 { u32::MAX } else { 0 }));
																		v897 = v895;
																		break 'b154;
																	}
																}
																'b172: {
																	v898 = v897;
																	v899 = bic_r(v876, v898);
																	v900 = any(&v899);
																	if v900 {
																		v902 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v899, v170, v880);
																		v904 = bsl_r(v899, splat(if ((v902 == 0u32)) { u32::MAX } else { 0 }), v897);
																		v907 = v904;
																		break 'b172;
																	} else {
																		v907 = v897;
																		break 'b172;
																	}
																}
																'b197: {
																	v908 = v907;
																	v909 = and_r(v876, v908);
																	v910 = bic_r(v876, v909);
																	v911 = bic_r(v910, v266);
																	v912 = any(&v911);
																	if v912 {
																		(((v170.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v880).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v870)[last(&v911)] as u32));
																		v922 = cne_r(v870, splat(268435455u32 as u32));
																		v923 = and_r(v911, v922);
																		v924 = any(&v923);
																		if v924 {
																			v932 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v923, v170, v880);
																			v934 = bsl_r(v923, add_r(v870, splat(v932 as u32)), v870);
																			v935 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v923, v170, v880);
																			v938 = bsl_w(v923, add64(v871, splat64(((v935 as u64)) as u64)), v871);
																			(v927, v928) = (v934, v938);
																			break 'b197;
																		} else {
																			(v927, v928) = (v870, v871);
																			break 'b197;
																		}
																	} else {
																		(v927, v928) = (v870, v871);
																		break 'b197;
																	}
																}
																v929 = bic_r(v876, v266);
																v930 = any(&v929);
																if v930 {
																	v941 = v869.wrapping_add(1u32);
																	(v868, v869, v870, v871) = (v929, v941, v927, v928);
																	continue 'l106;
																} else {
																	v864 = v928;
																	break 'b95;
																}
															} else {
																v864 = v871;
																break 'b95;
															}
														} else {
															v864 = v871;
															break 'b95;
														}
													}
												} else {
													v864 = v794;
													break 'b95;
												}
											}
											if v268 {
												v944 = v793.wrapping_add(1u32);
												if v268 {
													if ((v944 < 8u32)) {
														(v793, v794) = (v944, v864);
														continue 'l51;
													} else {
														v796 = v864;
														break 'b52;
													}
												} else {
													v796 = v864;
													break 'b52;
												}
											} else {
												v796 = v864;
												break 'b52;
											}
										}
									}
								} else {
									v796 = splat64(0u64 as u64);
									break 'b52;
								}
							}
							if v268 {
								(v954, v955, v956) = (v267, 0u32, splat(v199 as u32));
								'l67: loop {
									'b87: {
										v957 = any(&v954);
										if v957 {
											v962 = splat(if ((v955 < v175)) { u32::MAX } else { 0 });
											v963 = and_r(v954, v962);
											v964 = any(&v963);
											if v964 {
												'b109: {
													v967 = i5f79513eccbe5348(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v963, v155, v164, v167, v955, v171, v173);
													v968 = (v967 == 4294967295u32);
													if v968 {
														v976 = splat(if v968 { u32::MAX } else { 0 });
														break 'b109;
													} else {
														v972 = ice81817f7d6ac388(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v963, v155, v164, v167, v955, v171);
														v974 = bsl_r(v963, splat(if ((!v972)) { u32::MAX } else { 0 }), splat(if v968 { u32::MAX } else { 0 }));
														v976 = v974;
														break 'b109;
													}
												}
												'b135: {
													v977 = v976;
													v978 = and_r(v963, v977);
													v979 = bic_r(v963, v978);
													v980 = bic_r(v979, v266);
													v981 = any(&v980);
													if v981 {
														v984 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v990 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v984.wrapping_mul(v955).wrapping_add(3u32))) as u64)));
														(((v990 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v956))[last(&v980)] as u32));
														v994 = bsl_r(v980, add_r(v956, splat(1u32 as u32)), v956);
														v997 = v994;
														break 'b135;
													} else {
														v997 = v956;
														break 'b135;
													}
												}
												v998 = bic_r(v963, v266);
												v999 = any(&v998);
												if v999 {
													v1001 = v955.wrapping_add(1u32);
													(v954, v955, v956) = (v998, v1001, v997);
													continue 'l67;
												} else {
													v959 = v997;
													break 'b87;
												}
											} else {
												v959 = v956;
												break 'b87;
											}
										} else {
											v959 = v956;
											break 'b87;
										}
									}
									if v268 {
										'b123: {
											(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v959)[last(&v267)] as u32));
											if v268 {
												(v1008, v1009) = (0u32, v796);
												'l122: loop {
													(v1015, v1016, v1017) = (v267, 0u32, splat(0u32 as u32));
													'l136: loop {
														'b157: {
															v1018 = any(&v1015);
															if v1018 {
																v1029 = splat(if ((v1016 < v175)) { u32::MAX } else { 0 });
																v1030 = and_r(v1015, v1029);
																v1031 = any(&v1030);
																if v1031 {
																	'b173: {
																		v1034 = i5f79513eccbe5348(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1030, v155, v164, v167, v1016, v171, v173);
																		v1035 = (v1034 == v1008);
																		if v1035 {
																			v1038 = ice81817f7d6ac388(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1030, v155, v164, v167, v1016, v171);
																			v1040 = bsl_r(v1030, splat(if ((!v1038)) { u32::MAX } else { 0 }), splat(if v1035 { u32::MAX } else { 0 }));
																			v1043 = v1040;
																			break 'b173;
																		} else {
																			v1043 = splat(if v1035 { u32::MAX } else { 0 });
																			break 'b173;
																		}
																	}
																	v1044 = v1043;
																	v1045 = and_r(v1030, v1044);
																	v1047 = bsl_r(v1045, add_r(v1017, splat(1u32 as u32)), v1017);
																	v1048 = bic_r(v1030, v266);
																	v1049 = any(&v1048);
																	if v1049 {
																		v1051 = v1016.wrapping_add(1u32);
																		(v1015, v1016, v1017) = (v1048, v1051, v1047);
																		continue 'l136;
																	} else {
																		v1020 = v1047;
																		break 'b157;
																	}
																} else {
																	v1020 = v1017;
																	break 'b157;
																}
															} else {
																v1020 = v1017;
																break 'b157;
															}
														}
														'b176: {
															v1022 = ceq_r(v1020, splat(0u32 as u32));
															v1023 = and_r(v267, v1022);
															v1024 = bic_r(v267, v1023);
															v1025 = bic_r(v1024, v266);
															v1026 = any(&v1025);
															if v1026 {
																'b187: {
																	v1058 = (((v100.wrapping_add((((5u32.wrapping_add(v1008) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v1059 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v86, v1058);
																	v1060 = (words1(v1020)[first(&v1025) & 7] as u32);
																	v1061 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v1059, v1060);
																	if ((v1061 == 4294967295u32)) {
																		(v1069, v1070, v1071, v1072) = (v1025, 0u32, splat(268435455u32 as u32), v1009);
																		break 'b187;
																	} else {
																		(v1069, v1070, v1071, v1072) = (v1025, 0u32, splat(v1061 as u32), v1009);
																		break 'b187;
																	}
																}
																'l187: loop {
																	v1073 = any(&v1069);
																	if v1073 {
																		v1076 = splat(if ((v1070 < v175)) { u32::MAX } else { 0 });
																		v1077 = and_r(v1069, v1076);
																		v1078 = any(&v1077);
																		if v1078 {
																			'b222: {
																				v1081 = i5f79513eccbe5348(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1077, v155, v164, v167, v1070, v171, v173);
																				v1082 = (v1081 != v1008);
																				if v1082 {
																					v1089 = splat(if v1082 { u32::MAX } else { 0 });
																					break 'b222;
																				} else {
																					v1086 = ice81817f7d6ac388(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1077, v155, v164, v167, v1070, v171);
																					v1087 = bsl_r(v1077, splat(if v1086 { u32::MAX } else { 0 }), splat(if v1082 { u32::MAX } else { 0 }));
																					v1089 = v1087;
																					break 'b222;
																				}
																			}
																			'b234: {
																				v1090 = v1089;
																				v1091 = and_r(v1077, v1090);
																				v1092 = bic_r(v1077, v1091);
																				v1093 = bic_r(v1092, v266);
																				v1094 = any(&v1093);
																				if v1094 {
																					v1097 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1103 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1097.wrapping_mul(v1070).wrapping_add(3u32))) as u64)));
																					(((v1103 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1071))[last(&v1093)] as u32));
																					v1107 = cne_r(v1071, splat(268435455u32 as u32));
																					v1108 = and_r(v1093, v1107);
																					v1110 = bsl_r(v1108, add_r(v1071, splat(1u32 as u32)), v1071);
																					v1112 = bsl_w(v1108, add64(v1072, splat64(1u64 as u64)), v1072);
																					(v1115, v1116) = (v1110, v1112);
																					break 'b234;
																				} else {
																					(v1115, v1116) = (v1071, v1072);
																					break 'b234;
																				}
																			}
																			v1117 = bic_r(v1077, v266);
																			v1118 = any(&v1117);
																			if v1118 {
																				v1120 = v1070.wrapping_add(1u32);
																				(v1069, v1070, v1071, v1072) = (v1117, v1120, v1115, v1116);
																				continue 'l187;
																			} else {
																				v1065 = v1116;
																				break 'b176;
																			}
																		} else {
																			v1065 = v1072;
																			break 'b176;
																		}
																	} else {
																		v1065 = v1072;
																		break 'b176;
																	}
																}
															} else {
																v1065 = v1009;
																break 'b176;
															}
														}
														if v268 {
															v1123 = v1008.wrapping_add(1u32);
															if v268 {
																if ((v1123 < 8u32)) {
																	(v1008, v1009) = (v1123, v1065);
																	continue 'l122;
																} else {
																	v1011 = v1065;
																	break 'b123;
																}
															} else {
																v1011 = v1065;
																break 'b123;
															}
														} else {
															v1011 = v1065;
															break 'b123;
														}
													}
												}
											} else {
												v1011 = v796;
												break 'b123;
											}
										}
										if v268 {
											v1131 = v248.wrapping_add(344u64);
											v1132 = (((v1131 as u64)) as *const u64).read_unaligned();
											(((v1131 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1132 as u64), v1011))[last(&v267)] as u64));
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

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59642f466b1ba829(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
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
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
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
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v111 = bsl_r(v57, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v57, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v57, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v57, v103);
							if v105 {
								v131 = a1.wrapping_add((((v74.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v132 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v104, 176);
								v135 = (((v131.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v136 = (l64(v132)[first(&v104) & 7] as u64);
								v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v136, v135);
								v139 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v142 = v139;
								break 'b25;
							} else {
								v142 = v42;
								break 'b25;
							}
						}
						v144 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v142 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v81, a3, v144);
						if v58 {
							v147 = v74.wrapping_add(1u32);
							if v58 {
								if ((v147 < v45)) {
									v74 = v147;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_settle_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59828836cc669706(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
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
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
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
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v111 = bsl_r(v57, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v57, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v57, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v57, v103);
							if v105 {
								v131 = a1.wrapping_add((((v74.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v132 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v104, 176);
								v135 = (((v131.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v136 = (l64(v132)[first(&v104) & 7] as u64);
								v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v136, v135);
								v139 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v142 = v139;
								break 'b25;
							} else {
								v142 = v42;
								break 'b25;
							}
						}
						v144 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v142 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v81, a3, v144);
						if v58 {
							v147 = v74.wrapping_add(1u32);
							if v58 {
								if ((v147 < v45)) {
									v74 = v147;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a8226a36b2eb6cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aabb9dec9866146(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ic092611a9ea94b55(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aac3bafc79ba964(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac292996eca108b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = (cx.fp as u64).wrapping_add(19200);
	(((v57 as u64)) as *mut u64).write_unaligned(v22.wrapping_add(((v28 as u64))));
	v61 = (cx.fp as u64).wrapping_add(19208);
	(((v61 as u64)) as *mut u64).write_unaligned(v36.wrapping_add(((v42 as u64))));
	v65 = (cx.fp as u64).wrapping_add(19216);
	(((v65 as u64)) as *mut u64).write_unaligned(v56);
	v67 = (cx.fp as u64).wrapping_add(19224);
	(((v67 as u64)) as *mut u64).write_unaligned(a2);
	v69 = (((v61 as u64)) as *const u64).read_unaligned();
	i20157f5e26775d20(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, v57.wrapping_add(32u64));
	v72 = (cx.fp as u64).wrapping_add(24576);
	core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 168);
	v74 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v72 as u64) as *const u8, (v74 as u64) as *mut u8, 168);
	v76 = (cx.fp as u64).wrapping_add(11776);
	core::ptr::copy((v74 as u64) as *const u8, (v76 as u64) as *mut u8, 168);
	return ;
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b0530fc1debfeac(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v15 = i4d74ce7babb3fd65(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = i72bc45ae36d16264(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v36 = 2147483648u32;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	return ((v15 | v36));
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b10a8a26479cc0c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 1]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<1, 2>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 1]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i1b99bdf09e4a3023(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b3775e7bd0f6b11(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b3a1d8815a989fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v11 = ibe6dd4c175f488ce(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v15 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v18 = clt_r(v11, splat(v16 as u32));
	v19 = bic_r(v1, v18);
	v20 = bsl_r(v19, splat(v16 as u32), v11);
	v21 = ibe6dd4c175f488ce(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v22 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, a3);
	v24 = lo::<1, 2>(shr64(v22, (32u64 as u32) % 64));
	v26 = ia9f570c063394ef3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, v24, (lo::<1, 2>(v22)), 2u32, 3u32, a3);
	v27 = add_r(v21, v26);
	v29 = clt_r(v27, v20);
	v30 = bic_r(v1, v29);
	v31 = bsl_r(v30, v27, v20);
	v32 = (((v15 as u64)) as *const u32).read_unaligned();
	v34 = clt_r(v31, splat(v32 as u32));
	v35 = bic_r(v1, v34);
	return bsl_r(v35, splat(v32 as u32), v31);
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b8e3a113e21ab57(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = ib9841f9f26d28f59(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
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
						v57 = ic5f55d88a1eccfb6(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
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

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c5b81863c277ffc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v95: R<1>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = ld_u8(base_on(&v18, 0u64.wrapping_add((a0 as u64))), ix_on(v18, a1), 1);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v40), 1);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 1]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<1, 2>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

