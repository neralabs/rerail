//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if842e3c820846fda(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v30 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words1(iota(0)); stj_u64(v21, v32, |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words1(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words1(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = ibc4e81df59fc8df8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words1(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words1(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words1(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words1(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words1(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words1(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(8704), 80);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words1(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v135 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words1(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = i9604a50aa2747c1b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words1(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words1(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words1(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8492166943425c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v60: bool;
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
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v130: R<1>;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v131: R<1>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v197: u32;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v283: u64;
	let mut v286: R<1>;
	let mut v288: R<2>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v294: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v300: u32;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v319: u64;
	let mut v322: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v328: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v269: u32;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v461: u32;
	let mut v465: R<1>;
	let mut v338: R<1>;
	let mut v339: u64;
	let mut v340: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v358: R<1>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v359: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v459: R<1>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v413: R<1>;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(7936);
	v75 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v102 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v107 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v102, splat(v107 as u32));
			v109 = v108;
			v110 = bic_r(v17, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v114 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v115 = (v114 != 0u32);
					if v115 {
						v130 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v126 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v128 = bsl_r(v110, splat(if ((v126 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
						v130 = v128;
						break 'b8;
					}
				}
				v131 = bsl_r(v110, v130, v108);
				v118 = v131;
				break 'b7;
			} else {
				v118 = v108;
				break 'b7;
			}
		}
		v119 = v118;
		v120 = and_r(v17, v119);
		v121 = bic_r(v17, v120);
		v122 = any(&v121);
		if v122 {
			v134 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v134);
			v137 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v137);
			v140 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v140);
			v143 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v143);
			v146 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v146);
			v149 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v149);
			v151 = v147.wrapping_add(324u64);
			v152 = (((v151 as u64)) as *const u32).read_unaligned();
			v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v102), splat(3u32 as u32))));
			v159 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v121, v156), 1);
			v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v163 = and_r(v121, v162);
			v164 = orr_r(v120, v163);
			v165 = bic_r(v121, v164);
			v166 = any(&v165);
			if v166 {
				'b17: {
					v169 = (((v91 as u64)) as *const u32).read_unaligned();
					v171 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = i947d719fa98979b9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169);
					v173 = (((v151 as u64)) as *const u32).read_unaligned();
					v177 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v173 as u32), v102), splat(0u32 as u32))));
					v180 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v177), 1);
					v181 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v180, v169);
					v183 = (((v150.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v184 = v183.wrapping_sub(1u32);
					v185 = (cx.fp as u64).wrapping_add(22784);
					v187 = (((v88.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v187);
					v190 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v190);
					v192 = (cx.fp as u64).wrapping_add(24320);
					ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, v188, v191, 5u32, v171, 2u32);
					v194 = (cx.fp as u64).wrapping_add(36352);
					core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 48);
					core::ptr::copy((v192 as u64) as *const u8, (v185 as u64) as *mut u8, 48);
					v197 = (((v151 as u64)) as *const u32).read_unaligned();
					v201 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v197 as u32), v102), splat(2u32 as u32))));
					v204 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v201), 1);
					v205 = v204;
					v206 = i5135ffdeafc697a5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169);
					v207 = cne_r(v206, splat(4294967295u32 as u32));
					v208 = i66c2f5ef4b5abde8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169, v171);
					v209 = ib9841f9f26d28f59(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v135, v138, v141, v144, v185, v147, v102, v181, v208);
					v210 = and_r(v209, splat(v184 as u32));
					if v166 {
						if ((0u32 <= v184)) {
							(v213, v214, v215, v216, v217) = (v165, v210, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
							'l18: loop {
								'b25: {
									v218 = v150.wrapping_add(384u64);
									v219 = mul_r(splat(16u32 as u32), v214);
									v221 = add64(splat64(v218 as u64), cat_w(v219, R([vdupq_n_u32(0); 1])));
									v222 = { let a = at(0u64.wrapping_add((v218 as u64)), v219, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v213); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v224 = ceq_r(v222, splat(0u32 as u32));
									v225 = and_r(v213, v224);
									v226 = any(&v225);
									if v226 {
										v237 = { let a = at(0u64.wrapping_add((v218 as u64)), v219, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v102, splat(1u32 as u32))); let b = bits(&v225); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v238 = bsl_r(v225, v237, v222);
										v241 = v238;
										break 'b25;
									} else {
										v241 = v222;
										break 'b25;
									}
								}
								'b31: {
									v243 = ceq_r(v241, splat(0u32 as u32));
									v244 = and_r(v213, v243);
									v245 = bsl_r(v244, splat(if true { u32::MAX } else { 0 }), v215);
									v246 = orr_r(v216, v244);
									v247 = bic_r(v213, v246);
									v248 = bic_r(v247, v164);
									v249 = any(&v248);
									if v249 {
										v252 = ic5f55d88a1eccfb6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v248, v74, v135, v138, v141, v144, v185, v147, v102, v181, v208, sub_r(v241, splat(1u32 as u32)), v169, v171);
										v253 = v252;
										v254 = and_r(v248, v253);
										v255 = orr_r(v246, v254);
										v256 = bic_r(v248, v255);
										v257 = bic_r(v256, v164);
										v260 = bsl_r(v257, and_r(add_r(v214, splat(1u32 as u32)), splat(v184 as u32)), v214);
										(v263, v264) = (v255, v260);
										break 'b31;
									} else {
										(v263, v264) = (v246, v214);
										break 'b31;
									}
								}
								v265 = bic_r(v213, v263);
								v266 = bic_r(v265, v164);
								v267 = any(&v266);
								if v267 {
									v269 = v217.wrapping_add(1u32);
									if v267 {
										if ((v269 <= v184)) {
											(v213, v214, v215, v216, v217) = (v266, v264, v245, v263, v269);
											continue 'l18;
										} else {
											(v228, v229) = (v264, v245);
											break 'b17;
										}
									} else {
										(v228, v229) = (v264, v245);
										break 'b17;
									}
								} else {
									(v228, v229) = (v264, v245);
									break 'b17;
								}
							}
						} else {
							(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
							break 'b17;
						}
					} else {
						(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
						break 'b17;
					}
				}
				if v166 {
					'b26: {
						v277 = v207;
						v278 = and_r(v165, v277);
						v279 = bic_r(v165, v277);
						v280 = any(&v278);
						if v280 {
							v283 = v150.wrapping_add(384u64);
							v286 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(1u32 as u32)));
							v288 = add64(splat64(v283 as u64), cat_w(v286, R([vdupq_n_u32(0); 1])));
							{ let a = at(0u64.wrapping_add((v283 as u64)), v286, 1); let xs = words1(v205); let ys = [0; 8]; let b = bits(&v278); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v293 = v229;
							break 'b26;
						} else {
							v293 = splat(if v60 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b34: {
						v294 = any(&v279);
						if v294 {
							'b37: {
								v296 = and_r(v208, splat(2147483647u32 as u32));
								v298 = add_r(splat(v171.wrapping_mul(8u32) as u32), v296);
								v300 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v303 = add_r(add_r(splat(v300 as u32), mul_r(splat(128u32 as u32), v298)), splat(8u32 as u32));
								v306 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v279, v303), 1);
								v307 = cne_r(v306, splat(0u32 as u32));
								v308 = v307;
								v309 = and_r(v279, v308);
								v310 = any(&v309);
								if v310 {
									v319 = v150.wrapping_add(384u64);
									v322 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(2u32 as u32)));
									v324 = add64(splat64(v319 as u64), cat_w(v322, R([vdupq_n_u32(0); 1])));
									v325 = i85c8608665be49aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v74, v135, v144, v185, v147, v102);
									{ let a = at(0u64.wrapping_add((v319 as u64)), v322, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v325)))); let ys = [0; 8]; let b = bits(&v309); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v332 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
							v333 = and_r(v279, v332);
							v334 = bic_r(v279, v332);
							v335 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v293);
							v336 = any(&v334);
							if v336 {
								'b50: {
									v338 = and_r(v334, v308);
									v339 = (cx.fp as u64).wrapping_add(22816);
									v340 = (((base_on(&v338, (v339 as u64)) as u64)) as *const u32).read_unaligned();
									v343 = and_r(v307, splat(if ((v340 != 0u32)) { u32::MAX } else { 0 }));
									v344 = and_r(v334, v343);
									v345 = bic_r(v334, v343);
									v346 = any(&v344);
									if v346 {
										'b51: {
											v349 = fla((cx.fp as u64).wrapping_add(27904), 128);
											v350 = i4ebd542932ac6cc1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v344, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v185 as u64), splat64(v147 as u64), v102, v181, v349);
											v351 = ie12d483f5680841e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v344, splat64(v74 as u64), splat64(v144 as u64), splat64(v185 as u64), v296, v349, v350);
											v352 = cne_r(v172, splat(4294967295u32 as u32));
											v353 = v352;
											v354 = and_r(v344, v353);
											v355 = any(&v354);
											if v355 {
												v361 = fla((cx.fp as u64).wrapping_add(33280), 176);
												cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v354, 176);
												v363 = fla((cx.fp as u64).wrapping_add(39936), 48);
												cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 48), [(v185 as u64); 8], &v354, 48);
												v368 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
												v371 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v354, v368), 1);
												v372 = ia6097eb58c6ed273(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v354, v361, splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v363, splat64(v147 as u64), v102, v181, v371);
												v374 = bsl_r(v354, cne_r(v372, splat(4294967295u32 as u32)), v352);
												v377 = v374;
												break 'b51;
											} else {
												v377 = v352;
												break 'b51;
											}
										}
										v379 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v380 = and_r(v344, v379);
										v381 = bic_r(v344, v379);
										v382 = ceq_r(v351, splat(0u32 as u32));
										v384 = bsl_r(v380, and_r(v382, v377), v335);
										v385 = any(&v381);
										if v385 {
											v387 = v382;
											v388 = and_r(v381, v387);
											v389 = bic_r(v381, v387);
											v391 = bsl_r(v388, ceq_r(v377, R([vdupq_n_u32(0); 1])), v384);
											v392 = any(&v389);
											if v392 {
												'b63: {
													v396 = ceq_r(and_r(v351, splat(2147483648u32 as u32)), splat(0u32 as u32));
													v397 = v396;
													v398 = and_r(v389, v397);
													v399 = any(&v398);
													if v399 {
														v402 = fla((cx.fp as u64).wrapping_add(33280), 176);
														cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v398, 176);
														v404 = fla((cx.fp as u64).wrapping_add(38912), 48);
														cpy(at((cx.fp as u64).wrapping_add(38912), iota(0), 48), [(v185 as u64); 8], &v398, 48);
														v406 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 48);
														v407 = fla((cx.fp as u64).wrapping_add(38936), 48);
														v408 = ld_u32(((cx.fp as u64).wrapping_add(38936)) as *const u8, iota(0), 48);
														v413 = lda_u32(add64(v406, mul64(cat_w(add_r(v408, v296), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v398);
														v414 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v398, v402, v413);
														v416 = sub_r(and_r(v351, splat(268435455u32 as u32)), splat(1u32 as u32));
														v418 = lda_u64(add64(v414, splat64(600u64 as u64)), v398);
														v424 = lda_u32(add64(v414, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 1])))), v398);
														v426 = bsl_r(v398, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v424.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v396);
														v429 = v426;
														break 'b63;
													} else {
														v429 = v396;
														break 'b63;
													}
												}
												v430 = bsl_r(v389, v429, v391);
												v358 = v430;
												break 'b50;
											} else {
												v358 = v391;
												break 'b50;
											}
										} else {
											v358 = v384;
											break 'b50;
										}
									} else {
										v358 = v335;
										break 'b50;
									}
								}
								v359 = any(&v345);
								if v359 {
									'b60: {
										v432 = ceq_r(v172, splat(4294967295u32 as u32));
										v433 = v432;
										v434 = bic_r(v345, v433);
										v435 = any(&v434);
										if v435 {
											v438 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v434, 176);
											v440 = fla((cx.fp as u64).wrapping_add(39936), 48);
											cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 48), [(v185 as u64); 8], &v434, 48);
											v445 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
											v448 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v434, v445), 1);
											v449 = ia6097eb58c6ed273(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v434, v438, splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v440, splat64(v147 as u64), v102, v181, v448);
											v450 = cne_r(v449, splat(4294967295u32 as u32));
											v451 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v452 = and_r(v450, splat(1));
											v455 = bsl_r(v434, ceq_r(v452, and_r(v451, splat(1))), v432);
											v458 = v455;
											break 'b60;
										} else {
											v458 = v432;
											break 'b60;
										}
									}
									v459 = bsl_r(v345, v458, v358);
									v313 = v459;
									break 'b34;
								} else {
									v313 = v358;
									break 'b34;
								}
							} else {
								v313 = v335;
								break 'b34;
							}
						} else {
							v313 = v293;
							break 'b34;
						}
					}
					v315 = ceq_r(v313, R([vdupq_n_u32(0); 1]));
					v316 = and_r(v165, v315);
					v317 = any(&v316);
					if v317 {
						v461 = (((v151 as u64)) as *const u32).read_unaligned();
						v465 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v461 as u32), v102), splat(3u32 as u32))));
						{ let i = words1(v465); stj_u32(v316, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		} else {
			return ;
		}
	}
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if84cd44986dd3465(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = i72acc777bfc2597a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if853f5880fa847cb(cx: Cx) {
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
	ib77427066a650c21(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8b8850b062a057c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> u32 {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u32;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v18)).wrapping_add(a4), 1u32);
		v23 = (v22 as u32);
		if ((v23 != 255u32)) {
			v29 = v23;
			break 'b3;
		} else {
			v27 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a6, a7);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8f86835bd07b2c3(cx: Cx) {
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
	i2215d1309dec160f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if90b96f63ff7f142(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9352e0f58893e3a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if94afb8ca71a85da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<2>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7680);
	v48 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 8], &v56, 176);
				v64 = (l64(v62)[first(&v56) & 7] as u64);
				v65 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v56, v64);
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
			if v57 {
				if ((0u32 < v44)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v56, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v56, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v56, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v56, v102);
							if v104 {
								v129 = a2.wrapping_add(((v73.wrapping_mul(v46) as u64)));
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 8], &v103, 176);
								v132 = (l64(v130)[first(&v103) & 7] as u64);
								v133 = ia8c0834ee5ea863a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v103, v132, v129);
								v136 = v133;
								break 'b25;
							} else {
								v136 = v41;
								break 'b25;
							}
						}
						v138 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v136 as u32)))[first(&v56) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, v80, a3, v138);
						if v57 {
							v141 = v73.wrapping_add(1u32);
							if v57 {
								if ((v141 < v44)) {
									v73 = v141;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9776c8357ff57c2(cx: Cx) {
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
	i4bbfbfd7cce782f0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if97ea10d525818c8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: u32;
	'b3: {
		v3 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = i0f25e1f89fc74348(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0, a1, a2, a3);
			v26 = v19;
			break 'b3;
		} else {
			'b7: {
				v21 = ic7d453ad919ffe0e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, a0, a1, a2, a3);
				v22 = 1u64.wrapping_shl(32u64 as u32);
				if ((((v21 & v22)) != 0u64)) {
					v28 = v21;
					'l6: loop {
						v30 = ic7d453ad919ffe0e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, a0, a1, a2, ((v28 as u32)));
						v31 = any(&v3);
						if v31 {
							if ((((v30 & v22)) != 0u64)) {
								v28 = v30;
								continue 'l6;
							} else {
								v33 = v30;
								break 'b7;
							}
						} else {
							v33 = v30;
							break 'b7;
						}
					}
				} else {
					v33 = v21;
					break 'b7;
				}
			}
			v34 = (v33 as u32);
			v26 = v34;
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa725b506fa5f80b(cx: Cx) {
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
	i2f7b7e064688c77b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa7736e56560a08f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v158: u32;
	let mut v165: u32;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v195: u32;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v206: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v191: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v217: u64;
	let mut v218: bool;
	let mut v227: u64;
	let mut v228: bool;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v259: u64;
	let mut v260: u32;
	let mut v267: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v285: u32;
	let mut v291: u64;
	let mut v296: R<1>;
	let mut v298: u32;
	let mut v304: u64;
	let mut v309: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v311: u32;
	v11 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v11, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v11, v106);
		v108 = bic_r(v11, v107);
		v109 = any(&v108);
		if v109 {
			v121 = cne_r(v89, splat(0u32 as u32));
			v122 = and_r(v108, v121);
			v123 = orr_r(v107, v122);
			v124 = bic_r(v108, v123);
			v125 = any(&v124);
			if v125 {
				v129 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v129);
				v132 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v132);
				v135 = (((v133.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v130.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v138 = 4u32.wrapping_add(v137);
				v139 = (((v78 as u64)) as *const u32).read_unaligned();
				(v142, v143, v144, v145) = (v124, 0u32, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v146 = any(&v142);
						if v146 {
							v152 = splat(if ((v143 < v135)) { u32::MAX } else { 0 });
							v153 = and_r(v142, v152);
							v154 = any(&v153);
							if v154 {
								'b25: {
									v158 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v165 = (((v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v158.wrapping_mul(v143).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v168 = splat(if ((v165.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
									v169 = and_r(v153, v168);
									v170 = bic_r(v153, v169);
									v171 = bic_r(v170, v123);
									v172 = any(&v171);
									if v172 {
										v175 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v171, v130, v133, v143, v139);
										if v175 {
											v185 = bsl_r(v171, add_r(v144, splat(((v165 & 268435455u32)) as u32)), v144);
											(v178, v179) = (v185, v145);
											break 'b25;
										} else {
											v189 = bsl_r(v171, add_r(v145, splat(((v165 & 268435455u32)) as u32)), v145);
											(v178, v179) = (v144, v189);
											break 'b25;
										}
									} else {
										(v178, v179) = (v144, v145);
										break 'b25;
									}
								}
								v180 = bic_r(v153, v123);
								v181 = any(&v180);
								if v181 {
									v191 = v143.wrapping_add(1u32);
									(v142, v143, v144, v145) = (v180, v191, v178, v179);
									continue 'l13;
								} else {
									(v148, v149) = (v179, v178);
									break 'b18;
								}
							} else {
								(v148, v149) = (v145, v144);
								break 'b18;
							}
						} else {
							(v148, v149) = (v145, v144);
							break 'b18;
						}
					}
					if v125 {
						'b30: {
							v195 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v195 != 0u32)) {
								v206 = 0u32;
								break 'b30;
							} else {
								v201 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v201);
								v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v206 = v204;
								break 'b30;
							}
						}
						v207 = v75.wrapping_add(28u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v208);
						v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v212 = 4u32.wrapping_mul(v138);
						v217 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v206 as u32), v148))), R([vdupq_n_u32(0); 1])))[first(&v124) & 7] as u64);
						v218 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v86, 4u32, v217);
						if ((!v218)) {
							return ;
						} else {
							if v125 {
								v227 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v211 as u32), v149))), R([vdupq_n_u32(0); 1])))[first(&v124) & 7] as u64);
								v228 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v86, 7u32, v227);
								if ((!v228)) {
									return ;
								} else {
									if v125 {
										v235 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v236 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v235);
										v237 = (((v207 as u64)) as *const u32).read_unaligned();
										v238 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v237);
										v240 = (((v75.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v241 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v240);
										(v244, v245, v246, v247) = (v124, 0u32, splat(v211 as u32), splat(v206 as u32));
										'l39: loop {
											'b44: {
												v248 = any(&v244);
												if v248 {
													v254 = splat(if ((v245 < v135)) { u32::MAX } else { 0 });
													v255 = and_r(v244, v254);
													v256 = any(&v255);
													if v256 {
														'b51: {
															v259 = v133.wrapping_add(324u64);
															v260 = (((v259 as u64)) as *const u32).read_unaligned();
															v267 = (((v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v260.wrapping_mul(v245).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v270 = splat(if ((v267.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
															v271 = and_r(v255, v270);
															v272 = bic_r(v255, v271);
															v273 = bic_r(v272, v123);
															v274 = any(&v273);
															if v274 {
																v277 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v273, v130, v133, v245, v139);
																if v277 {
																	v285 = (((v259 as u64)) as *const u32).read_unaligned();
																	v291 = v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v285.wrapping_mul(v245).wrapping_add(3u32))) as u64)));
																	(((v291 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v246))[last(&v273)] as u32));
																	v296 = bsl_r(v273, add_r(v246, splat(((v267 & 268435455u32)) as u32)), v246);
																	(v280, v281) = (v296, v247);
																	break 'b51;
																} else {
																	v298 = (((v259 as u64)) as *const u32).read_unaligned();
																	v304 = v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v298.wrapping_mul(v245).wrapping_add(3u32))) as u64)));
																	(((v304 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v247))[last(&v273)] as u32));
																	v309 = bsl_r(v273, add_r(v247, splat(((v267 & 268435455u32)) as u32)), v247);
																	(v280, v281) = (v246, v309);
																	break 'b51;
																}
															} else {
																(v280, v281) = (v246, v247);
																break 'b51;
															}
														}
														v282 = bic_r(v255, v123);
														v283 = any(&v282);
														if v283 {
															v311 = v245.wrapping_add(1u32);
															(v244, v245, v246, v247) = (v282, v311, v280, v281);
															continue 'l39;
														} else {
															(v250, v251) = (v281, v280);
															break 'b44;
														}
													} else {
														(v250, v251) = (v247, v246);
														break 'b44;
													}
												} else {
													(v250, v251) = (v247, v246);
													break 'b44;
												}
											}
											if v125 {
												(((v236.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v250)[last(&v124)] as u32));
												(((v236.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v138);
												(((v238.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v251)[last(&v124)] as u32));
												(((v238.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v138);
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa848b0c6e4d339d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 7] as u32);
			v38 = (words1(a2)[first(&v36) & 7] as u32);
			v39 = i52d7c6354943fd68(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa908e2bb19dc392(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v20: u32;
	let mut v28: i32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v75: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v72: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v84: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: i32;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v172: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v165: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v229: u64;
	let mut v209: u32;
	let mut v240: u32;
	let mut v243: u32;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v237: u32;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v226: R<1>;
	let mut v245: u64;
	let mut v257: bool;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v247: u32;
	let mut v250: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v400: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v402: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v417: u32;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v425: bool;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v445: u32;
	let mut v447: u32;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v455: R<1>;
	let mut v456: R<2>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v349: u64;
	let mut v350: u32;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v323: u32;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v340: u64;
	let mut v341: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: u32;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v377: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v356: u32;
	let mut v392: u32;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: u64;
	let mut v518: R<1>;
	let mut v359: u32;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v533: u32;
	let mut v535: u32;
	let mut v536: R<2>;
	let mut v555: u64;
	let mut v540: R<2>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<2>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<2>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v563: u32;
	'b5: {
		v3 = k;
		v20 = 0u32;
		v28 = 0i32;
		v34 = (cx.fp as u64).wrapping_add(7936);
		v35 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (cx.fp as u64).wrapping_add(19204);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v35 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		v47 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v45 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		core::ptr::copy((v47 as u64) as *const u8, (v34 as u64) as *mut u8, 8);
		v50 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v53 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v57 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
		core::ptr::copy((v35 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		v61 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v45 as u64) as *const u8, (v61 as u64) as *mut u8, 8);
		core::ptr::copy((v61 as u64) as *const u8, (v50 as u64) as *mut u8, 8);
		v64 = (cx.fp as u64).wrapping_add(7940);
		v65 = (((v64 as u64)) as *const u32).read_unaligned();
		v66 = (v65 != 4294967295u32);
		if v66 {
			v68 = (!a2);
			if v68 {
				v71 = v68;
				break 'b5;
			} else {
				v75 = (cx.fp as u64).wrapping_add(8452);
				v76 = (((v75 as u64)) as *const u32).read_unaligned();
				v77 = (v76 != 4294967295u32);
				v71 = v77;
				break 'b5;
			}
		} else {
			v71 = v66;
			break 'b5;
		}
	}
	'b8: {
		v72 = (a5 != 0u64);
		if v72 {
			v79 = (cx.fp as u64).wrapping_add(8452);
			v80 = (((v79 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 4294967295u32);
			v84 = v81;
			break 'b8;
		} else {
			v84 = v72;
			break 'b8;
		}
	}
	'b11: {
		v85 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v86 = fla((cx.fp as u64).wrapping_add(10240), 24);
		i68e09be12a11df71(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v34);
		v88 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v91 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v92 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i68e09be12a11df71(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v50);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		if v71 {
			v97 = fla((cx.fp as u64).wrapping_add(9488), 24);
			v98 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
			v101 = v98;
			break 'b11;
		} else {
			v101 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v84 {
				v105 = splat(if v84 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v71 {
					v115 = fla((cx.fp as u64).wrapping_add(9492), 24);
					v116 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v117 = ceq_r(v116, R([vdupq_n_u32(0); 1]));
					v105 = v117;
					break 'b16;
				} else {
					v105 = splat(if v71 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v105 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v106 = v105;
		v107 = and_r(v3, v106);
		v108 = bic_r(v3, v106);
		v109 = fla((cx.fp as u64).wrapping_add(11024), 24);
		v110 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
		v111 = bsl_r(v108, splat(0u32 as u32), v110);
		if v71 {
			v122 = a2;
			break 'b21;
		} else {
			v122 = v71;
			break 'b21;
		}
	}
	'b24: {
		if v122 {
			v124 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v125 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v126 = ceq_r(v125, R([vdupq_n_u32(0); 1]));
			v129 = v126;
			break 'b24;
		} else {
			v129 = splat(if v122 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v131 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v132 = (v131 as u32);
	(v134, v135, v136) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v137 = any(&v134);
			if v137 {
				v140 = clt_r(v135, v101);
				v141 = and_r(v134, v140);
				v142 = any(&v141);
				if v142 {
					'b35: {
						v145 = ib9eafa3fbf096245(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, splat64(a0 as u64), v85, v135);
						v146 = cne_r(v145, splat(4294967295u32 as u32));
						v147 = v146;
						v148 = and_r(v141, v147);
						v149 = any(&v148);
						if v149 {
							v152 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v153 = i5d300596a41ed9ae(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v148, splat64(a0 as u64), a1, a2, v145, v152);
							v155 = bsl_r(v148, cne_r(v153, splat((0i64 as i32) as u32)), v146);
							v158 = v155;
							break 'b35;
						} else {
							v158 = v146;
							break 'b35;
						}
					}
					v159 = v158;
					v160 = bic_r(v141, v159);
					v163 = bsl_r(v141, add_r(v136, bsl_r(v160, splat(0u32 as u32), splat(1u32 as u32))), v136);
					if v142 {
						v165 = add_r(v135, splat(a7 as u32));
						(v134, v135, v136) = (v141, v165, v163);
						continue 'l25;
					} else {
						(v168, v169, v170, v171) = (v3, a6, splat(0u32 as u32), v163);
						break 'b30;
					}
				} else {
					(v168, v169, v170, v171) = (v3, a6, splat(0u32 as u32), v136);
					break 'b30;
				}
			} else {
				(v168, v169, v170, v171) = (v3, a6, splat(0u32 as u32), v136);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v172 = any(&v168);
				if v172 {
					v184 = clt_r(v169, v111);
					v185 = and_r(v168, v184);
					v186 = any(&v185);
					if v186 {
						'b47: {
							v190 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v191 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v192 = i0a3eea62e554b35d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v185, splat64(a0 as u64), v91, splat64(v50 as u64), v190, v169, v191);
							v196 = ceq_r(v192, splat((0i64 as i32) as u32));
							v197 = and_r(v185, v196);
							v198 = bic_r(v185, v197);
							v199 = any(&v198);
							if v199 {
								'b51: {
									if v84 {
										v209 = 1u32;
										break 'b51;
									} else {
										v209 = 0u32;
										break 'b51;
									}
								}
								v211 = bsl_r(v198, add_r(v170, splat(v209 as u32)), v170);
								v212 = v129;
								v213 = and_r(v198, v212);
								v214 = any(&v213);
								if v214 {
									v217 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v219 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v220 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v221 = idc9c8176e0105f85(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v213, a0, v34, v217, v219, v220, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v132);
									v223 = bsl_r(v213, add_r(v171, v221), v171);
									(v204, v205) = (v211, v223);
									break 'b47;
								} else {
									(v204, v205) = (v211, v171);
									break 'b47;
								}
							} else {
								(v204, v205) = (v170, v171);
								break 'b47;
							}
						}
						if v186 {
							v226 = add_r(v169, splat(a7 as u32));
							(v168, v169, v170, v171) = (v185, v226, v204, v205);
							continue 'l30;
						} else {
							(v174, v175) = (v205, v204);
							break 'b38;
						}
					} else {
						(v174, v175) = (v171, v170);
						break 'b38;
					}
				} else {
					(v174, v175) = (v171, v170);
					break 'b38;
				}
			}
			'b50: {
				v176 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v174, a6, a7, a8);
				v177 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v175, a6, a7, a8);
				v179 = ceq_r(a6, splat(0u32 as u32));
				v180 = and_r(v3, v179);
				v181 = any(&v180);
				if v181 {
					'b54: {
						v229 = a9.wrapping_add(0u64);
						if v71 {
							v240 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v180, a3, v176);
							v243 = v240;
							break 'b54;
						} else {
							v243 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v229 as u64)) as *mut u32).write_unaligned(v243);
						v245 = a9.wrapping_add(4u64);
						if v84 {
							v247 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v180, a5, v177);
							v250 = v247;
							break 'b62;
						} else {
							v250 = 4294967295u32;
							break 'b62;
						}
					}
					(((v245 as u64)) as *mut u32).write_unaligned(v250);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v234 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v235 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v237 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v237 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v253, v254, v255, v256) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v257 = any(&v253);
					if v257 {
						v260 = clt_r(splat(v254 as u32), v101);
						v261 = and_r(v253, v260);
						v262 = any(&v261);
						if v262 {
							'b70: {
								v265 = add_r(splat(v254 as u32), a6);
								v266 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v261, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v269 = clt_r(v265, v101);
								v270 = and_r(v261, v269);
								v271 = bic_r(v261, v269);
								v272 = any(&v270);
								if v272 {
									v275 = ib9eafa3fbf096245(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v270, splat64(a0 as u64), v85, v265);
									v278 = v275;
									break 'b70;
								} else {
									v278 = splat(v20 as u32);
									break 'b70;
								}
							}
							'b78: {
								v279 = bsl_r(v271, splat(4294967295u32 as u32), v278);
								v281 = cne_r(v279, splat(4294967295u32 as u32));
								v282 = and_r(v261, v281);
								v283 = bic_r(v261, v281);
								v284 = any(&v282);
								if v284 {
									v286 = i5d300596a41ed9ae(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v282, splat64(a0 as u64), a1, a2, v279, v266);
									v289 = v286;
									break 'b78;
								} else {
									v289 = splat(v28 as u32);
									break 'b78;
								}
							}
							'b86: {
								v290 = bsl_r(v283, splat((0i64 as i32) as u32), v289);
								v291 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v292 = cne_r(v290, splat((0i64 as i32) as u32));
								v293 = v292;
								v294 = bic_r(v261, v293);
								v295 = bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32));
								v296 = fla((cx.fp as u64).wrapping_add(16896), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v261, v295, a6, a7, a8);
								v298 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v261, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v261, 8);
								v301 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v305 = and_r(v292, ceq_r(v290, splat(v132 as u32)));
								v306 = bic_r(v261, v305);
								v307 = bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32));
								v308 = fla((cx.fp as u64).wrapping_add(17408), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v261, v307, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v261, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v261, 8);
								v314 = and_r(v292, splat(if ((v234 != 4294967295u32)) { u32::MAX } else { 0 }));
								v315 = and_r(v261, v314);
								v316 = any(&v315);
								if v316 {
									'b90: {
										if v316 {
											v349 = a1.wrapping_add(32u64);
											v350 = (((v349 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v350)) {
												v323 = 0u32;
												'l95: loop {
													v324 = add_r(splat(v234 as u32), v255);
													v325 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v326 = add_r(v324, v325);
													v327 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
													v328 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v315, a0, v327, v279);
													v329 = fla((cx.fp as u64).wrapping_add(25344), 80);
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v315, a0, v328);
													v331 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v315, 80);
													v333 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v315, v329, v279, splat(v323 as u32));
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v315, a3, v326, v323, v333);
													if v316 {
														v356 = v323.wrapping_add(1u32);
														if v316 {
															v359 = (((v349 as u64)) as *const u32).read_unaligned();
															if ((v356 < v359)) {
																v323 = v356;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v336 = add_r(splat(v234 as u32), v255);
									v337 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v338 = add_r(v336, v337);
									v340 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v341 = mul_r(splat(4u32 as u32), v338);
									{ let i = words1(v341); stj_u32(v315, v290, |j| ((0u64.wrapping_add((v340 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ifacbefef0a687edc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a3, v338, v290);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v320 = and_r(v261, v305);
								v321 = any(&v320);
								if v321 {
									v365 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v366 = add_r(v256, v365);
									v367 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v369 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v370 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v320, a0, v367, v279);
									v371 = fla((cx.fp as u64).wrapping_add(25344), 80);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v320, a0, v370);
									v373 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v320, 80);
									v375 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v320, v371, v279, splat(v369 as u32));
									v377 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v366));
									{ let i = words1(v377); stj_u64(v320, v375, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v383 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v384 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v386 = bsl_r(v261, add_r(v255, v384), v255);
							v387 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v388 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v390 = bsl_r(v261, add_r(v256, v388), v256);
							if v262 {
								v392 = v254.wrapping_add(a7);
								(v253, v254, v255, v256) = (v261, v392, v386, v390);
								continue 'l55;
							} else {
								(v395, v396, v397, v398, v399) = (v3, 0u32, splat(0u32 as u32), v386, v390);
								break 'b65;
							}
						} else {
							(v395, v396, v397, v398, v399) = (v3, 0u32, splat(0u32 as u32), v255, v256);
							break 'b65;
						}
					} else {
						(v395, v396, v397, v398, v399) = (v3, 0u32, splat(0u32 as u32), v255, v256);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v400 = any(&v395);
						if v400 {
							v408 = clt_r(splat(v396 as u32), v111);
							v409 = and_r(v395, v408);
							v410 = any(&v409);
							if v410 {
								'b79: {
									v413 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v409, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v415 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v417 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v419 = i0a3eea62e554b35d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v409, splat64(a0 as u64), v91, splat64(v50 as u64), v417, add_r(splat(v396 as u32), a6), v413);
									{ let i = words1(iota(0)); stj_u32(v409, v419, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v421 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v422 = ceq_r(v421, splat((1i64 as i32) as u32));
									v424 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v425 = (v424 != 0u32);
									v426 = and_r(v422, splat(1));
									v429 = cne_r(v426, splat(((v425 as i32)) as u32));
									v430 = bic_r(v409, v429);
									v432 = bsl_r(v430, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v433 = v129;
									v434 = and_r(v409, v433);
									v435 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v438 = and_r(v129, cne_r(v435, splat((0i64 as i32) as u32)));
									v439 = and_r(v409, v438);
									v440 = bic_r(v409, v438);
									v441 = any(&v439);
									if v441 {
										v445 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v447 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v448 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v450 = ic53861c7a7fbbcbb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v439, a0, v34, v445, v447, v448, v432, 0u64, 0u32, 0u64, 0u32, v132);
										v453 = v450;
										break 'b79;
									} else {
										v453 = splat(v20 as u32);
										break 'b79;
									}
								}
								'b87: {
									v455 = bsl_r(v440, splat(0u32 as u32), v453);
									v456 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v84 {
										v458 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v460 = bsl_r(v409, cne_r(v458, splat((0i64 as i32) as u32)), splat(if v84 { u32::MAX } else { 0 }));
										v463 = v460;
										break 'b87;
									} else {
										v463 = splat(if v84 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v464 = v463;
									v465 = bic_r(v409, v464);
									v466 = bsl_r(v465, splat(0u32 as u32), splat(1u32 as u32));
									v467 = fla((cx.fp as u64).wrapping_add(16896), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v409, v466, a6, a7, a8);
									v469 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v409, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v409, 8);
									v472 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v473 = v455;
									v474 = fla((cx.fp as u64).wrapping_add(17408), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v409, v473, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v409, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v409, 8);
									v478 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v479 = v432;
									v482 = ceq_r(v479, splat(v132 as u32));
									v483 = bic_r(v409, v482);
									v484 = bsl_r(v483, splat(0u32 as u32), v473);
									v485 = fla((cx.fp as u64).wrapping_add(17920), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v409, v484, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v409, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v409, 8);
									if v84 {
										v490 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v492 = bsl_r(v409, cne_r(v490, splat((0i64 as i32) as u32)), splat(if v84 { u32::MAX } else { 0 }));
										v495 = v492;
										break 'b97;
									} else {
										v495 = splat(if v84 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v496 = v495;
									v497 = and_r(v409, v496);
									v498 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
									v501 = and_r(v495, cne_r(v498, splat(4294967295u32 as u32)));
									v502 = and_r(v409, v501);
									v503 = any(&v502);
									if v503 {
										v505 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v506 = add_r(v505, v397);
										v507 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v508 = add_r(v506, v507);
										v509 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v502, a5, v508, 0u32, v509);
										v511 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v512 = add_r(v511, v397);
										v513 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v514 = add_r(v512, v513);
										v515 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v517 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v518 = mul_r(splat(4u32 as u32), v514);
										{ let i = words1(v518); stj_u32(v502, v515, |j| ((0u64.wrapping_add((v517 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ifacbefef0a687edc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v502, a5, v514, v515);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v528 = cne_r(v473, splat(0u32 as u32));
									v529 = and_r(v409, v528);
									v530 = any(&v529);
									if v530 {
										'b114: {
											v533 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v535 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v536 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v234 != 4294967295u32)) {
												v555 = a3;
												break 'b114;
											} else {
												v555 = 0u64;
												break 'b114;
											}
										}
										v556 = add_r(splat(v234 as u32), v398);
										v557 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v558 = add_r(v556, v557);
										v559 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v561 = ieb2a1b05ffe5db66(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v529, a0, v34, v533, v535, v536, v479, v555, v558, a4, add_r(v399, v559), v132);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v540 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v541 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v543 = bsl_r(v409, add_r(v397, v541), v397);
								v544 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v545 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v547 = bsl_r(v409, add_r(v398, v545), v398);
								v548 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v549 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v551 = bsl_r(v409, add_r(v399, v549), v399);
								if v410 {
									v563 = v396.wrapping_add(a7);
									(v395, v396, v397, v398, v399) = (v409, v563, v543, v547, v551);
									continue 'l65;
								} else {
									v402 = v551;
									break 'b73;
								}
							} else {
								v402 = v399;
								break 'b73;
							}
						} else {
							v402 = v399;
							break 'b73;
						}
					}
					v404 = (words1(v402)[first(&v3) & 7] as u32);
					v405 = i557d7a1fc2154f22(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v404, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

