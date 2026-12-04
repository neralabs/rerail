//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib09915ea77994baa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, splat(0u32 as u32), v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(v42, v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, mul_r(splat(4u32 as u32), v42));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v120 = bsl_r(v89, add_r(v42, splat(1u32 as u32)), v42);
										(v41, v42, v43, v44, v45) = (v89, v120, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `own_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib09c392eb358cae3(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `plan_lines_fold_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0af9f9e8ec1ab96(cx: Cx) {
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
	i1ba5bf6afec0bc1b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0b221fb3e031cef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v63: bool;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v316: u32;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v340: u32;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v392: R<2>;
	let mut v390: bool;
	let mut v397: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v409: R<1>;
	let mut v415: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v438: R<1>;
	v19 = k;
	v49 = R([vdupq_n_u32(0); 1]);
	v50 = 0u32;
	v63 = false;
	v73 = (l64(a3)[first(&v19)] as u64);
	v75 = eq64(a3, splat64(v73 as u64));
	v76 = bic_r(v19, v75);
	v77 = any(&v76);
	if v77 {
		v79 = (cx.fp as u64 + 7936);
		v80 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v82 = (cx.fp as u64 + 40960);
		{ let f = [(v82 as u64); 16]; core::ptr::copy(f[first(&v19)] as *const u8, (v80 as u64) as *mut u8, 176); }
		{ let f = [(v80 as u64); 16]; core::ptr::copy(f[first(&v19)] as *const u8, (v79 as u64) as *mut u8, 176); }
		v85 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
		v87 = ceq_r(v85, splat(4294967295u32 as u32));
		v88 = and_r(v19, v87);
		v89 = bic_r(v19, v88);
		v90 = any(&v89);
		if v90 {
			'b7: {
				v94 = (words1(v85)[first(&v89)] as u32);
				v95 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v89, a5, a3, v94);
				v97 = lda_u32(add64(a3, splat64(12u64 as u64)), v89);
				v102 = bsl_w(v89, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v104 = lda_u32(add64(a3, splat64(16u64 as u64)), v89);
				v108 = bsl_w(v89, add64(splat64(a2 as u64), cat_w(mul_r(v85, v104), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v114 = mul64(cat_w(mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v116 = bsl_w(v89, add64(splat64(a4 as u64), v114), splat64(a4 as u64));
				v118 = bsl_w(v89, add64(splat64(a5 as u64), v114), splat64(a5 as u64));
				v121 = add_r(mul_r(sub_r(splat(a27 as u32), v95), splat(16u32 as u32)), a28);
				v122 = lda_u32(a3, v89);
				v127 = lda_u32(add64(v116, mul64(cat_w(add_r(splat(0u32 as u32), v122), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v89);
				v128 = cge_r(v121, v127);
				v129 = v128;
				v130 = bic_r(v89, v129);
				v131 = any(&v130);
				if v131 {
					v135 = lda_u32(add64(v118, splat64(360u64 as u64)), v130);
					v136 = cne_r(v135, splat(0u32 as u32));
					v137 = v136;
					v138 = bic_r(v130, v137);
					v140 = lda_u32(add64(v118, splat64(364u64 as u64)), v138);
					v143 = bsl_r(v130, orr_r(v136, cne_r(v140, splat(0u32 as u32))), v128);
					v146 = v143;
					break 'b7;
				} else {
					v146 = v128;
					break 'b7;
				}
			}
			v147 = v146;
			v148 = and_r(v89, v147);
			v149 = orr_r(v88, v148);
			v150 = bic_r(v89, v149);
			v151 = any(&v150);
			if v151 {
				'b14: {
					v154 = lda_u32(add64(v108, splat64(4u64 as u64)), v150);
					v155 = lda_u32(v108, v150);
					v156 = ceq_r(v155, splat(4u32 as u32));
					v157 = ceq_r(v155, splat(3u32 as u32));
					v159 = orr_r(v156, v157);
					v160 = and_r(v150, v159);
					v161 = any(&v160);
					if v161 {
						v165 = lda_u32(add64(v102, splat64(4u64 as u64)), v160);
						v166 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v160, v79, v165);
						v168 = lda_u32(add64(v166, splat64(320u64 as u64)), v160);
						v171 = cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v168)), R([vdupq_n_u32(0); 1]));
						v172 = (l64(v118)[first(&v160)] as u64);
						v173 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v160, v172, 10u32, v171);
						v175 = ceq_r(v173, R([vdupq_n_u32(0); 1]));
						v176 = and_r(v160, v175);
						v177 = bic_r(v160, v176);
						v178 = bic_r(v177, v149);
						v179 = any(&v178);
						if v179 {
							v188 = lda_u32(add64(v102, splat64(40u64 as u64)), v178);
							v189 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v178, v79, v188);
							sta_u32(add64(v189, splat64(320u64 as u64)), v178, splat(0u32 as u32));
							v192 = v157;
							v193 = and_r(v178, v192);
							v194 = orr_r(v176, v193);
							v182 = v194;
							break 'b14;
						} else {
							v182 = v176;
							break 'b14;
						}
					} else {
						v182 = v49;
						break 'b14;
					}
				}
				'b19: {
					v183 = bic_r(v150, v182);
					v184 = bic_r(v183, v149);
					v185 = any(&v184);
					if v185 {
						v198 = lda_u32(add64(v102, splat64(0u64 as u64)), v184);
						v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v184, v79, v198);
						v201 = lda_u32(add64(v102, splat64(4u64 as u64)), v184);
						v202 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v184, v79, v201);
						v203 = add64(v202, splat64(352u64 as u64));
						v204 = lda_u32(v203, v184);
						v205 = ceq_r(v204, splat(0u32 as u32));
						v206 = v205;
						v207 = bic_r(v184, v206);
						v208 = add64(v202, splat64(356u64 as u64));
						v209 = lda_u32(v208, v207);
						v212 = orr_r(v205, cne_r(v209, splat(0u32 as u32)));
						v213 = and_r(v184, v212);
						v214 = orr_r(v182, v213);
						v215 = bic_r(v184, v214);
						v216 = bic_r(v215, v149);
						v217 = any(&v216);
						if v217 {
							'b24: {
								v221 = add64(v202, splat64(324u64 as u64));
								v222 = lda_u32(v221, v216);
								v224 = cne_r(v222, splat(0u32 as u32));
								v225 = and_r(v216, v224);
								v226 = any(&v225);
								if v226 {
									sta_u32(v208, v225, splat(1u32 as u32));
									v230 = orr_r(v214, v225);
									v233 = v230;
									break 'b24;
								} else {
									v233 = v214;
									break 'b24;
								}
							}
							v234 = bic_r(v216, v233);
							v235 = bic_r(v234, v149);
							v236 = any(&v235);
							if v236 {
								'b32: {
									if v236 {
										(v240, v241, v242, v243, v244, v245, v246, v247) = (0u32, splat(if v63 { u32::MAX } else { 0 }), splat(if v63 { u32::MAX } else { 0 }), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l31: loop {
											'b39: {
												v249 = add_r(mul_r(v154, splat(8u32 as u32)), splat(v240 as u32));
												v251 = lda_u32(add64(v199, splat64(324u64 as u64)), v235);
												v257 = lda_u32(add64(v199, cat_w(add_r(add_r(v251, mul_r(splat(128u32 as u32), v249)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v235);
												v259 = bsl_r(v235, cne_r(v257, splat(0u32 as u32)), v241);
												v261 = ceq_r(v259, R([vdupq_n_u32(0); 1]));
												v262 = and_r(v235, v261);
												v263 = bic_r(v235, v262);
												v264 = bic_r(v263, v149);
												v265 = any(&v264);
												if v265 {
													'b42: {
														v276 = lda_u32(add64(v102, splat64((((2u32.wrapping_add(v240) as u64)).wrapping_mul(4u64)) as u64)), v264);
														v277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v264, v79, v276);
														v279 = lda_u32(add64(v277, splat64(328u64 as u64)), v264);
														v281 = bsl_r(v264, ceq_r(v279, splat(810440018u32 as u32)), v242);
														v282 = v281;
														v283 = and_r(v264, v282);
														v284 = bic_r(v264, v282);
														v285 = any(&v283);
														if v285 {
															v296 = lda_u32(add64(v277, splat64(336u64 as u64)), v283);
															v298 = lda_u32(add64(v277, splat64(332u64 as u64)), v283);
															v300 = clt_r(v296, v298);
															v301 = and_r(v283, v300);
															v302 = bic_r(v283, v300);
															v304 = bsl_r(v302, v298, bsl_r(v301, v296, v243));
															v305 = bsl_r(v283, v304, v244);
															(v308, v309) = (v305, v304);
															break 'b42;
														} else {
															(v308, v309) = (v244, v243);
															break 'b42;
														}
													}
													v310 = bsl_r(v284, splat(0u32 as u32), v308);
													v312 = lda_u32(add64(v277, splat64(340u64 as u64)), v283);
													v314 = bsl_r(v284, splat(0u32 as u32), bsl_r(v283, v312, v245));
													v316 = 384u32.wrapping_add(8u32.wrapping_mul(v240));
													v319 = add64(v202, splat64(((v316.wrapping_add(4u32) as u64)) as u64));
													v320 = lda_u32(v319, v264);
													v322 = cgt_r(v314, splat(0u32 as u32));
													v323 = and_r(v264, v322);
													v324 = bsl_r(v323, splat(if true { u32::MAX } else { 0 }), v246);
													v326 = cgt_r(v310, v320);
													v327 = and_r(v264, v326);
													v328 = bsl_r(v327, splat(if true { u32::MAX } else { 0 }), v247);
													v330 = ceq_r(v155, splat(2u32 as u32));
													v331 = and_r(v264, v330);
													v332 = any(&v331);
													if v332 {
														sta_u32(add64(v202, splat64(((v316 as u64)) as u64)), v331, v320);
														sta_u32(v319, v331, v310);
														(v288, v289, v290, v291, v292, v293) = (v281, v309, v310, v314, v324, v328);
														break 'b39;
													} else {
														(v288, v289, v290, v291, v292, v293) = (v281, v309, v310, v314, v324, v328);
														break 'b39;
													}
												} else {
													(v288, v289, v290, v291, v292, v293) = (v242, v243, v244, v245, v246, v247);
													break 'b39;
												}
											}
											if v236 {
												v340 = v240.wrapping_add(1u32);
												if v236 {
													if ((v340 < 8u32)) {
														(v240, v241, v242, v243, v244, v245, v246, v247) = (v340, v259, v288, v289, v290, v291, v292, v293);
														continue 'l31;
													} else {
														(v267, v268) = (v292, v293);
														break 'b32;
													}
												} else {
													(v267, v268) = (v292, v293);
													break 'b32;
												}
											} else {
												(v267, v268) = (v292, v293);
												break 'b32;
											}
										}
									} else {
										(v267, v268) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										break 'b32;
									}
								}
								if v236 {
									v349 = ceq_r(v155, splat(2u32 as u32));
									v350 = and_r(v235, v349);
									v351 = orr_r(v233, v350);
									v352 = bic_r(v235, v351);
									v353 = bic_r(v352, v149);
									v354 = any(&v353);
									if v354 {
										'b51: {
											v357 = v267;
											v358 = and_r(v353, v357);
											v359 = any(&v358);
											if v359 {
												sta_u32(v208, v358, splat(2u32 as u32));
												v363 = orr_r(v351, v358);
												v366 = v363;
												break 'b51;
											} else {
												v366 = v351;
												break 'b51;
											}
										}
										v367 = bic_r(v353, v366);
										v368 = bic_r(v367, v149);
										v369 = any(&v368);
										if v369 {
											'b60: {
												v371 = add64(v202, splat64(364u64 as u64));
												v372 = lda_u32(v371, v368);
												v374 = ceq_r(v372, splat(1u32 as u32));
												v375 = and_r(v368, v374);
												v376 = bic_r(v368, v374);
												v377 = any(&v375);
												if v377 {
													'b61: {
														v380 = add64(v202, splat64(372u64 as u64));
														v381 = lda_u32(v380, v375);
														sta_u32(v380, v375, splat(0u32 as u32));
														v384 = cne_r(v381, splat(0u32 as u32));
														v385 = and_r(v375, v384);
														v386 = bic_r(v375, v384);
														v387 = any(&v385);
														if v387 {
															v392 = add64(v202, splat64(368u64 as u64));
															sta_u32(v392, v385, sub_r(splat(4294967295u32 as u32), v381));
															break 'b61;
														} else {
															break 'b61;
														}
													}
													v397 = any(&v386);
													if v397 {
														sta_u32(v371, v386, splat(2u32 as u32));
														break 'b60;
													} else {
														break 'b60;
													}
												} else {
													break 'b60;
												}
											}
											'b68: {
												v390 = any(&v376);
												if v390 {
													sta_u32(v371, v376, splat(0u32 as u32));
													v404 = ceq_r(v268, R([vdupq_n_u32(0); 1]));
													v405 = and_r(v376, v404);
													v406 = any(&v405);
													if v406 {
														sta_u32(v208, v405, splat(1u32 as u32));
														v415 = orr_r(v366, v405);
														v409 = v415;
														break 'b68;
													} else {
														v409 = v366;
														break 'b68;
													}
												} else {
													v409 = v366;
													break 'b68;
												}
											}
											v410 = bic_r(v368, v409);
											v411 = bic_r(v410, v149);
											v412 = any(&v411);
											if v412 {
												'b73: {
													v418 = lda_u32(v203, v411);
													v420 = cge_r(v418, splat(1024u32 as u32));
													v421 = and_r(v411, v420);
													v422 = any(&v421);
													if v422 {
														sta_u32(v208, v421, splat(1u32 as u32));
														{ let a = l64(v221); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v421); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
														v427 = add64(v118, splat64(360u64 as u64));
														sta_u32(v427, v421, splat(((2147483648u32 | 6u32)) as u32));
														v430 = orr_r(v409, v421);
														v433 = v430;
														break 'b73;
													} else {
														v433 = v409;
														break 'b73;
													}
												}
												v434 = bic_r(v411, v433);
												v435 = bic_r(v434, v149);
												v436 = any(&v435);
												if v436 {
													v438 = lda_u32(v203, v435);
													sta_u32(v203, v435, add_r(v438, splat(1u32 as u32)));
													break 'b19;
												} else {
													break 'b19;
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v151 {
					v444 = lda_u32(add64(v102, splat64(4u64 as u64)), v150);
					v445 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v150, v79, v444);
					v447 = lda_u32(add64(v108, splat64(8u64 as u64)), v150);
					v449 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v447));
					v450 = add_r(v449, splat(4u32 as u32));
					v452 = lda_u32(add64(v118, splat64(44u64 as u64)), v150);
					v454 = cle_r(v450, v452);
					v455 = and_r(v150, v454);
					v456 = any(&v455);
					if v456 {
						v460 = lda_u32(add64(v102, splat64(44u64 as u64)), v455);
						v461 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v455, v79, v460);
						v463 = add64(v461, cat_w(v449, R([vdupq_n_u32(0); 1])));
						v465 = lda_u32(add64(v445, splat64(352u64 as u64)), v455);
						v466 = cne_r(v465, splat(0u32 as u32));
						v467 = v466;
						v468 = and_r(v455, v467);
						v470 = lda_u32(add64(v445, splat64(356u64 as u64)), v468);
						v473 = and_r(v466, ceq_r(v470, splat(0u32 as u32)));
						v474 = bic_r(v455, v473);
						sta_u32(v463, v455, bsl_r(v474, splat(0u32 as u32), splat(1u32 as u32)));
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
	} else {
		if2fbf2d36cbbf296(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v19, a0, a1, a2, v73, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0c4a0262af113c9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i50963d3e1ad0513b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0e06395cbc9e276(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v71: u64;
	let mut v77: u32;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v156: u64;
	let mut v157: u32;
	let mut v359: u64;
	let mut v360: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v178: u64;
	let mut v180: u32;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v185: u32;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v114: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v191: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v210: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v222: u32;
	let mut v368: u32;
	let mut v125: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v250: u32;
	let mut v251: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v227: R<1>;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v242: R<1>;
	let mut v247: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: u64;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v248: R<1>;
	let mut v137: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v352: u32;
	let mut v353: u32;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: u64;
	let mut v304: R<1>;
	let mut v310: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v313: R<1>;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v326: u64;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v337: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: u64;
	let mut v349: R<1>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v29 = 0u32;
	(v31, v32, v33, v34, v35, v36) = (v2, v4, splat(v29 as u32), splat(v29 as u32), splat(v29 as u32), splat(v29 as u32));
	'l1: loop {
		(v38, v39, v40) = (v31, v32, v33);
		'l2: loop {
			'b7: {
				v41 = any(&v38);
				if v41 {
					'b8: {
						v47 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v48 = (v47 == 3u32);
						if v48 {
							v52 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v54 = bsl_r(v38, splat(if ((v52 != 0u32)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
							v57 = v54;
							break 'b8;
						} else {
							v57 = splat(if v48 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v58 = v57;
					v59 = and_r(v38, v58);
					v60 = any(&v59);
					if v60 {
						'b23: {
							v62 = a0.wrapping_add(328u64);
							v63 = (((v62 as u64)) as *const u32).read_unaligned();
							v64 = v63.wrapping_sub(1u32);
							v65 = a0.wrapping_add(184u64);
							v67 = (((v65.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v68 = v67.wrapping_add(v64);
							v69 = (((v65 as u64)) as *const u64).read_unaligned();
							v71 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v77 = (((v69.wrapping_add(((v71.wrapping_add(((4u32.wrapping_mul(v64) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v62 as u64)) as *mut u32).write_unaligned(v77);
							v80 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v81 = i39d403de1c2e2313(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v59, splat64(a0 as u64), splat64(v65 as u64), splat(v68 as u32), splat(v80 as u32));
							v82 = cne_r(v81, splat((0i64 as i32) as u32));
							v83 = v82;
							v84 = bic_r(v59, v83);
							v85 = any(&v84);
							if v85 {
								v88 = ibeca95f0bc8a3209(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v84, splat64(a0 as u64), splat64(v65 as u64), splat(v68 as u32));
								v89 = bsl_r(v84, v88, v82);
								v92 = v89;
								break 'b23;
							} else {
								v92 = v82;
								break 'b23;
							}
						}
						'b35: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = bic_r(v59, v94);
							v96 = bic_r(v95, v39);
							v97 = any(&v96);
							if v97 {
								'b43: {
									v100 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v102 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v103 = idb2f0f2c984c9650(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v96, splat64(a0 as u64), splat(v100 as u32), splat(v102 as u32), splat64(v65 as u64), splat(v68 as u32));
									v104 = v103;
									v105 = and_r(v96, v104);
									v106 = any(&v105);
									if v106 {
										'b49: {
											v114 = (((v65.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v114 != 0u64)) {
												{ let b = bits(&v105); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v114.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b49;
											} else {
												break 'b49;
											}
										}
										v128 = bsl_r(v105, splat(v68 as u32), v40);
										v129 = orr_r(v39, v105);
										(v118, v119) = (v129, v128);
										break 'b43;
									} else {
										(v118, v119) = (v39, v40);
										break 'b43;
									}
								}
								v120 = bic_r(v96, v94);
								v121 = bic_r(v120, v118);
								v122 = any(&v121);
								if v122 {
									v132 = (((v65.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v132 != 0u64)) {
										{ let b = bits(&v121); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v132.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v109, v110) = (v118, v119);
										break 'b35;
									} else {
										(v109, v110) = (v118, v119);
										break 'b35;
									}
								} else {
									(v109, v110) = (v118, v119);
									break 'b35;
								}
							} else {
								(v109, v110) = (v39, v40);
								break 'b35;
							}
						}
						v111 = bic_r(v59, v109);
						(v38, v39, v40) = (v111, v109, v110);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v43 = bic_r(v31, v39);
				v44 = any(&v43);
				if v44 {
					'b20: {
						if v44 {
							v168 = a0.wrapping_add(328u64);
							v169 = (((v168 as u64)) as *const u32).read_unaligned();
							v170 = a0.wrapping_add(332u64);
							v171 = (((v170 as u64)) as *const u32).read_unaligned();
							if ((v169 < v171)) {
								(v150, v151, v152, v153, v154, v155) = (v43, v34, v35, v36, v39, v40);
								'l24: loop {
									'b36: {
										v156 = a0.wrapping_add(320u64);
										v157 = (((base_on(&v150, (v156 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v157 == 1u32)) {
											v178 = (((base_on(&v150, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v180 = (((base_on(&v150, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v181 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
											v182 = ie4b2dc1641d93749(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v150, splat64(v178 as u64), 0u32, splat(v180 as u32), splat(v181 as u32));
											v183 = bsl_r(v150, v182, v151);
											(v188, v189, v190) = (v183, v152, v153);
											break 'b36;
										} else {
											'b46: {
												v185 = (((base_on(&v150, (v156 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v185 == 4u32)) {
													v210 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
													v212 = (((base_on(&v150, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
													v214 = (((base_on(&v150, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v219 = (((base_on(&v150, (v212.wrapping_add(((v214.wrapping_add(4u32.wrapping_mul(v210)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v220 = bsl_r(v150, splat(v219 as u32), v152);
													(v225, v226) = (v220, v153);
													break 'b46;
												} else {
													'b55: {
														v222 = (((base_on(&v150, (v156 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v222 == 5u32)) {
															v229 = a0.wrapping_add(184u64);
															v231 = (((base_on(&v150, (v229.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
															v233 = (((base_on(&v150, (v229.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
															v235 = (((base_on(&v150, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
															v237 = v233.wrapping_add(((v235 as u64)));
															v238 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
															v239 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v150, splat64(v237 as u64), splat(v238 as u32));
															v242 = bsl_r(v150, add_r(splat(v231 as u32), (lo::<1, 2>(v239))), v153);
															v247 = v242;
															break 'b55;
														} else {
															v244 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
															v245 = bsl_r(v150, splat(v244 as u32), v153);
															v247 = v245;
															break 'b55;
														}
													}
													v248 = bsl_r(v150, v247, v152);
													(v225, v226) = (v248, v247);
													break 'b46;
												}
											}
											v227 = bsl_r(v150, v225, v151);
											(v188, v189, v190) = (v227, v225, v226);
											break 'b36;
										}
									}
									'b54: {
										v191 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v150) { (((v168 as u64)) as *mut u32).write_unaligned(v191.wrapping_add(1u32)); }
										v194 = a0.wrapping_add(184u64);
										v196 = (((base_on(&v150, (v194.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v197 = clt_r(v188, splat(v196 as u32));
										v198 = v197;
										v199 = bic_r(v150, v198);
										v201 = (((base_on(&v199, (v194.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v204 = orr_r(v197, cge_r(v188, splat(v201 as u32)));
										v205 = and_r(v150, v204);
										v206 = bic_r(v150, v205);
										v207 = bic_r(v206, v154);
										v208 = any(&v207);
										if v208 {
											'b58: {
												v250 = (((v156 as u64)) as *const u32).read_unaligned();
												v251 = (v250 == 0u32);
												if v251 {
													v260 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v261 = i39d403de1c2e2313(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v207, splat64(a0 as u64), splat64(v194 as u64), v188, splat(v260 as u32));
													v263 = bsl_r(v207, cne_r(v261, splat((0i64 as i32) as u32)), splat(if v251 { u32::MAX } else { 0 }));
													v266 = v263;
													break 'b58;
												} else {
													v266 = splat(if v251 { u32::MAX } else { 0 });
													break 'b58;
												}
											}
											'b65: {
												v267 = v266;
												v268 = and_r(v207, v267);
												v269 = any(&v268);
												if v269 {
													v271 = (((v170 as u64)) as *const u32).read_unaligned();
													(((v168 as u64)) as *mut u32).write_unaligned(v271);
													v273 = orr_r(v205, v268);
													v276 = v273;
													break 'b65;
												} else {
													v276 = v205;
													break 'b65;
												}
											}
											v277 = bic_r(v207, v276);
											v278 = bic_r(v277, v154);
											v279 = any(&v278);
											if v279 {
												'b70: {
													v282 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v283 = i39d403de1c2e2313(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v278, splat64(a0 as u64), splat64(v194 as u64), v188, splat(v282 as u32));
													v284 = cne_r(v283, splat((0i64 as i32) as u32));
													v285 = v284;
													v286 = bic_r(v278, v285);
													v287 = any(&v286);
													if v287 {
														v290 = ibeca95f0bc8a3209(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v286, splat64(a0 as u64), splat64(v194 as u64), v188);
														v291 = bsl_r(v286, v290, v284);
														v294 = v291;
														break 'b70;
													} else {
														v294 = v284;
														break 'b70;
													}
												}
												'b75: {
													v295 = v294;
													v296 = and_r(v278, v295);
													v297 = any(&v296);
													if v297 {
														'b76: {
															v300 = (((v194.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v300 != 0u64)) {
																{ let b = bits(&v296); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v300.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b76;
															} else {
																break 'b76;
															}
														}
														v313 = orr_r(v276, v296);
														v304 = v313;
														break 'b75;
													} else {
														v304 = v276;
														break 'b75;
													}
												}
												v305 = bic_r(v278, v304);
												v306 = bic_r(v305, v154);
												v307 = any(&v306);
												if v307 {
													'b83: {
														v316 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v318 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v319 = idb2f0f2c984c9650(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v306, splat64(a0 as u64), splat(v316 as u32), splat(v318 as u32), splat64(v194 as u64), v188);
														v320 = v319;
														v321 = and_r(v306, v320);
														v322 = any(&v321);
														if v322 {
															'b84: {
																v326 = (((v194.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v326 != 0u64)) {
																	{ let b = bits(&v321); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v326.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b84;
																} else {
																	break 'b84;
																}
															}
															v340 = bsl_r(v321, v188, v155);
															v341 = orr_r(v154, v321);
															(v330, v331) = (v341, v340);
															break 'b83;
														} else {
															(v330, v331) = (v154, v155);
															break 'b83;
														}
													}
													v332 = bic_r(v306, v304);
													v333 = bic_r(v332, v330);
													v334 = any(&v333);
													if v334 {
														v344 = (((v194.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v344 != 0u64)) {
															{ let b = bits(&v333); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v344.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v254, v255) = (v330, v331);
															break 'b54;
														} else {
															(v254, v255) = (v330, v331);
															break 'b54;
														}
													} else {
														(v254, v255) = (v330, v331);
														break 'b54;
													}
												} else {
													(v254, v255) = (v154, v155);
													break 'b54;
												}
											} else {
												(v254, v255) = (v154, v155);
												break 'b54;
											}
										} else {
											(v254, v255) = (v154, v155);
											break 'b54;
										}
									}
									v256 = bic_r(v150, v254);
									v257 = any(&v256);
									if v257 {
										v352 = (((v168 as u64)) as *const u32).read_unaligned();
										v353 = (((v170 as u64)) as *const u32).read_unaligned();
										if ((v352 < v353)) {
											(v150, v151, v152, v153, v154, v155) = (v256, v188, v189, v190, v254, v255);
											continue 'l24;
										} else {
											(v160, v161, v162, v163, v164) = (v254, v255, v188, v189, v190);
											break 'b20;
										}
									} else {
										(v160, v161, v162, v163, v164) = (v254, v255, v188, v189, v190);
										break 'b20;
									}
								}
							} else {
								(v160, v161, v162, v163, v164) = (v39, v40, v34, v35, v36);
								break 'b20;
							}
						} else {
							(v160, v161, v162, v163, v164) = (v39, v40, v34, v35, v36);
							break 'b20;
						}
					}
					v165 = bic_r(v43, v160);
					v166 = any(&v165);
					if v166 {
						v359 = a0.wrapping_add(316u64);
						v360 = (((v359 as u64)) as *const u32).read_unaligned();
						if ((v360 == 4294967295u32)) {
							v364 = bsl_r(v165, splat(4294967295u32 as u32), v161);
							v365 = orr_r(v160, v165);
							(v142, v143, v144, v145, v146) = (v365, v364, v162, v163, v164);
							break 'b15;
						} else {
							if v166 {
								v368 = (((v359 as u64)) as *const u32).read_unaligned();
								i5e14d45da95c72b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v165, splat64(a0 as u64), splat(v368 as u32));
								(v142, v143, v144, v145, v146) = (v160, v161, v162, v163, v164);
								break 'b15;
							} else {
								(v142, v143, v144, v145, v146) = (v160, v161, v162, v163, v164);
								break 'b15;
							}
						}
					} else {
						(v142, v143, v144, v145, v146) = (v160, v161, v162, v163, v164);
						break 'b15;
					}
				} else {
					(v142, v143, v144, v145, v146) = (v39, v40, v34, v35, v36);
					break 'b15;
				}
			}
			v147 = bic_r(v31, v142);
			v148 = any(&v147);
			if v148 {
				(v31, v32, v33, v34, v35, v36) = (v147, v142, v143, v144, v145, v146);
				continue 'l1;
			} else {
				return v143;
			}
		}
	}
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0e9749e7dded0bb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v70: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v138: bool;
	let mut v125: R<1>;
	let mut v170: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v140: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v150: R<1>;
	let mut v157: R<1>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	'b5: {
		v2 = k;
		v8 = 0u32;
		v24 = (l64(a0)[first(&v2)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a3)[first(&v2)] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u64(add64(a0, splat64(216u64 as u64)), v2);
			v38 = lda_u32(add64(v36, splat64(360u64 as u64)), v2);
			v40 = ceq_r(v38, splat(0u32 as u32));
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v50 = lda_u64(add64(a0, splat64(224u64 as u64)), v42);
				v51 = add64(a0, splat64(176u64 as u64));
				v52 = lda_u64(v51, v42);
				v53 = icd58c53c6bc4fe80(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v42, v52, a1);
				v55 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v38));
				v58 = lda_u32(add64(v50, cat_w(v55, R([vdupq_n_u32(0); 1]))), v42);
				(v61, v62, v63, v64, v65, v66, v67) = (v42, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v8 as u32), splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
				'l6: loop {
					'b11: {
						v68 = any(&v61);
						if v68 {
							v78 = clt_r(v62, v58);
							v81 = and_r(v78, ceq_r(v63, splat(4294967295u32 as u32)));
							v82 = and_r(v61, v81);
							v83 = any(&v82);
							if v83 {
								'b16: {
									v86 = bsl_r(v82, v55, v64);
									v87 = add_r(v86, splat(4u32 as u32));
									v88 = mul_r(splat(5u32 as u32), v62);
									v94 = lda_u32(add64(v50, cat_w(add_r(v87, mul_r(splat(4u32 as u32), add_r(v88, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v82);
									v95 = bsl_r(v82, v94, v65);
									v96 = ceq_r(v95, a2);
									v97 = v96;
									v98 = and_r(v82, v97);
									v99 = any(&v98);
									if v99 {
										v102 = bsl_r(v98, v55, v66);
										v103 = add_r(v102, splat(4u32 as u32));
										v109 = lda_u32(add64(v50, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v88, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v98);
										v110 = bsl_r(v98, v109, v67);
										v112 = bsl_r(v98, ceq_r(v110, v53), v96);
										(v115, v116, v117) = (v112, v102, v110);
										break 'b16;
									} else {
										(v115, v116, v117) = (v96, v66, v67);
										break 'b16;
									}
								}
								v118 = v115;
								v119 = and_r(v82, v118);
								v120 = bsl_r(v119, v62, v63);
								v121 = bic_r(v82, v41);
								v122 = any(&v121);
								if v122 {
									v125 = bsl_r(v121, add_r(v62, splat(1u32 as u32)), v62);
									(v61, v62, v63, v64, v65, v66, v67) = (v121, v125, v120, v86, v95, v116, v117);
									continue 'l6;
								} else {
									v70 = v120;
									break 'b11;
								}
							} else {
								v70 = v63;
								break 'b11;
							}
						} else {
							v70 = v63;
							break 'b11;
						}
					}
					v72 = ceq_r(v70, splat(4294967295u32 as u32));
					v73 = and_r(v42, v72);
					v74 = orr_r(v41, v73);
					v75 = bic_r(v42, v74);
					v76 = any(&v75);
					if v76 {
						v130 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						(v133, v134, v135, v136, v137) = (v75, splat(0u32 as u32), splat(v8 as u32), v130, splat(v8 as u32));
						'l17: loop {
							'b24: {
								v138 = any(&v133);
								if v138 {
									v170 = lda_u64(v51, v133);
									v174 = lda_u32(add64(v170, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v133);
									v175 = bsl_r(v133, v174, v135);
									v177 = clt_r(v134, v175);
									v178 = and_r(v133, v177);
									v179 = any(&v178);
									if v179 {
										'b27: {
											v185 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v134.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v186 = and_r(v178, v185);
											v187 = any(&v186);
											if v187 {
												v194 = bsl_r(v186, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v134)))), v137);
												v195 = i416d281aabd0b3b8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v186, a0, v194);
												v196 = v195;
												v200 = bsl_r(v186, mul_r(eor_r(v136, (lo::<1, 2>(v196))), splat(2246822519u32 as u32)), v136);
												v205 = bsl_r(v186, mul_r(eor_r(v200, (lo::<1, 2>(shr64(v196, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v136);
												(v208, v209) = (v205, v194);
												break 'b27;
											} else {
												(v208, v209) = (v136, v137);
												break 'b27;
											}
										}
										v210 = bic_r(v178, v74);
										v211 = any(&v210);
										if v211 {
											v214 = bsl_r(v210, add_r(v134, splat(1u32 as u32)), v134);
											(v133, v134, v135, v136, v137) = (v210, v214, v175, v208, v209);
											continue 'l17;
										} else {
											v140 = v208;
											break 'b24;
										}
									} else {
										v140 = v136;
										break 'b24;
									}
								} else {
									v140 = v136;
									break 'b24;
								}
							}
							v142 = eor_r(v140, R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
							v143 = add_r(v55, splat(4u32 as u32));
							v144 = mul_r(splat(5u32 as u32), v70);
							v150 = lda_u32(add64(v50, cat_w(add_r(v143, mul_r(splat(4u32 as u32), add_r(v144, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v75);
							sta_u32(a3, v75, v150);
							v157 = lda_u32(add64(v50, cat_w(add_r(v143, mul_r(splat(4u32 as u32), add_r(v144, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v75);
							v163 = lda_u32(add64(v50, cat_w(add_r(v143, mul_r(splat(4u32 as u32), add_r(v144, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v75);
							v168 = bsl_r(v75, add_r(v157, mul_r(splat(4u32 as u32), and_r(v142, sub_r(v163, splat(1u32 as u32))))), splat(4294967295u32 as u32));
							v47 = v168;
							break 'b5;
						}
					} else {
						v47 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v47 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v45 = i5cb1c10840b60643(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v24, a1, a2, v28);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib10e12744ff644dd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i70582376adcfadce(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1032d5e71e56540e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib11931b4c024b9f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i6c9c56d82ce86395(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_count`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib13ca72024f7de33(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v17: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	(v11, v12, v13, v14) = (v1, a1, splat(if v9 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v15 = any(&v11);
			if v15 {
				v21 = cne_r(v12, splat(4294967295u32 as u32));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b11: {
						v26 = fla(cx.fp as u64 + 6912, 80);
						v27 = fla(cx.fp as u64 + 9472, 80);
						i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, a0, v12);
						v29 = fla(cx.fp as u64 + 22016, 80);
						cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v22, 80);
						cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v22, 80);
						v32 = fla(cx.fp as u64 + 6976, 80);
						v33 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v35 = ceq_r(v33, R([vdupq_n_u32(0); 1]));
						v36 = and_r(v22, v35);
						v37 = any(&v36);
						if v37 {
							'b12: {
								v40 = fla(cx.fp as u64 + 12032, 4);
								v41 = fla(cx.fp as u64 + 12288, 4);
								v42 = iafb5e3da2e2fb64a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v26, a2, v40, v41);
								v43 = v42;
								v44 = and_r(v36, v43);
								v45 = any(&v44);
								if v45 {
									v55 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
									v56 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12032)) as *const u32).add(16 * r))));
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12288)) as *const u32).add(16 * r))));
									v58 = id0ed23177773df89(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, v55, v56, v57, a3, splat64(a4 as u64));
									v59 = bsl_r(v44, v58, v42);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v42;
									break 'b12;
								}
							}
							v63 = bsl_r(v36, v62, v13);
							v64 = orr_r(v14, v36);
							(v48, v49) = (v64, v63);
							break 'b11;
						} else {
							(v48, v49) = (v14, v13);
							break 'b11;
						}
					}
					v50 = bic_r(v22, v48);
					v51 = fla(cx.fp as u64 + 6964, 80);
					v52 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
					v53 = bsl_r(v50, v52, v12);
					(v11, v12, v13, v14) = (v50, v53, v49, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = bic_r(v1, v14);
		return bsl_r(v17, splat(if false { u32::MAX } else { 0 }), v13);
	}
}

