//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32fa800d3bfc2cad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = if7bdc01de24a73c9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3324e0d809ea5c1f(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u32;
	let mut v125: bool;
	let mut v139: R<1>;
	let mut v136: u32;
	let mut v137: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v140: bool;
	let mut v148: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v156: u32;
	let mut v150: i32;
	let mut v152: R<1>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v226: u32;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v227: R<2>;
	let mut v228: u64;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: u32;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v238: R<2>;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v241: R<2>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v424: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: u32;
	let mut v448: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v438: R<2>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v456: R<2>;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v463: R<1>;
	let mut v459: R<2>;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v503: R<1>;
	let mut v642: R<2>;
	let mut v643: u64;
	let mut v644: R<1>;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v647: u32;
	let mut v653: R<2>;
	let mut v654: u64;
	let mut v655: R<1>;
	let mut v656: u32;
	let mut v657: R<1>;
	let mut v658: u32;
	let mut v664: R<2>;
	let mut v665: u64;
	let mut v668: R<2>;
	let mut v669: u64;
	let mut v672: R<2>;
	let mut v673: u64;
	let mut v674: R<2>;
	let mut v675: R<1>;
	let mut v676: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: bool;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: u32;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: u32;
	let mut v410: R<1>;
	let mut v479: R<1>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v488: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v686: R<2>;
	let mut v687: u64;
	let mut v689: u32;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: u32;
	let mut v419: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v336: R<1>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: bool;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: u32;
	let mut v628: R<1>;
	let mut v699: R<2>;
	let mut v701: u32;
	let mut v702: u64;
	let mut v704: R<2>;
	let mut v705: u64;
	let mut v707: u32;
	let mut v708: R<2>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: u64;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v391: u32;
	let mut v366: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v375: R<2>;
	let mut v379: u32;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v635: u32;
	let mut v636: u32;
	let mut v637: u32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v552: R<1>;
	let mut v553: u32;
	let mut v554: R<1>;
	let mut v721: R<2>;
	let mut v725: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v382: u32;
	let mut v383: u32;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: u32;
	let mut v730: u64;
	let mut v731: u32;
	let mut v732: bool;
	let mut v386: u64;
	let mut v387: u32;
	let mut v389: u32;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v609: u32;
	let mut v584: R<2>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v593: R<2>;
	let mut v597: u32;
	let mut v740: R<1>;
	let mut v736: u32;
	let mut v738: R<1>;
	let mut v402: u32;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v600: u32;
	let mut v601: u32;
	let mut v742: i32;
	let mut v604: u64;
	let mut v605: u32;
	let mut v607: u32;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v620: u32;
	let mut v754: R<2>;
	let mut v758: R<2>;
	let mut v750: u32;
	let mut v751: bool;
	let mut v769: R<1>;
	let mut v765: u32;
	let mut v767: R<1>;
	let mut v771: i32;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v780: R<2>;
	let mut v784: R<2>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v41 = 0u32;
		v51 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v61 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v57 >= v61)) {
				return;
			} else {
				v66 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v71 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v66 >= v71)) {
					return;
				} else {
					v75 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v80 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v75 >= v80)) {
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
	v85 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v86 = iota(cx.lid0);
	v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v88 = (cx.fp as u64 + 16896);
	v89 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v91 = (cx.fp as u64 + 101376);
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v13, v11, v85);
	if ((v94 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v13, v11, v94);
			v102 = v9.wrapping_add((((v94.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v105 = v10.wrapping_add(((v94.wrapping_mul(v53) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = v12.wrapping_add(v111);
			v113 = v13.wrapping_add(v111);
			v114 = v85.wrapping_sub(v98);
			v116 = ceq_r(v86, splat(0u32 as u32));
			v117 = any(&v116);
			if v117 {
				'b17: {
					v119 = v40.wrapping_add(0u64);
					v124 = (((v112.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v125 = (v114 >= v124);
					if v125 {
						v139 = splat(if v125 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v136 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v137 = (v136 != 0u32);
							if v137 {
								v148 = splat(if v137 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v144 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v146 = bsl_r(v116, splat(if ((v144 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
								v148 = v146;
								break 'b24;
							}
						}
						v150 = (words1(and_r(v148, splat(1)))[first(&v116)] as i32);
						v152 = bsl_r(v116, splat(if ((v150 != 0)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
						v139 = v152;
						break 'b17;
					}
				}
				'b27: {
					v140 = (words1(v139)[first(&v116)] != 0);
					if v140 {
						v156 = 1u32;
						break 'b27;
					} else {
						v156 = 0u32;
						break 'b27;
					}
				}
				(((v119 as u64)) as *mut u32).write_unaligned(v156);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v130 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v131 = (v130 != 0u32);
		if v131 {
			return;
		} else {
			'b28: {
				v160 = fla(cx.fp as u64 + 29184, 208);
				v161 = fla(cx.fp as u64 + 35840, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v88, v102, v105, true);
				v163 = fla(cx.fp as u64 + 103936, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 103936), iota(0), 208), &v7, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v7, 208);
				v166 = fla(cx.fp as u64 + 42496, 64);
				v167 = v102.wrapping_add(4u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v88, v168);
				v170 = fla(cx.fp as u64 + 29388, 208);
				v171 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v172 = (((cx.fp as u64 + 29388).wrapping_add(first(&v7) as u64 * 208)) as *const u32).read_unaligned();
				v173 = fla(cx.fp as u64 + 44544, 64);
				v175 = splat(if ((v169 == v169)) { u32::MAX } else { 0 });
				v176 = bic_r(v7, v175);
				v177 = any(&v176);
				if v177 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, splat64(v169 as u64), splat(v172 as u32));
					v180 = fla(cx.fp as u64 + 87552, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v7, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v169, v172);
					v184 = fla(cx.fp as u64 + 87552, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v7, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v7, 64);
				v188 = (((v167 as u64)) as *const u32).read_unaligned();
				v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, v88, v188);
				v190 = fla(cx.fp as u64 + 84480, 64);
				cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v7, 64);
				v192 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v193 = (((cx.fp as u64 + 84480).wrapping_add(first(&v7) as u64 * 64)) as *const u64).read_unaligned();
				v194 = fla(cx.fp as u64 + 84508, 64);
				v195 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
				v196 = (((cx.fp as u64 + 84508).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				v197 = fla(cx.fp as u64 + 84492, 64);
				v198 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v199 = (((cx.fp as u64 + 84492).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v199)) {
					(v202, v203, v204, v205, v206, v207, v208) = (0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), 0u32);
					'l31: loop {
						'b49: {
							v209 = add_r(splat(v202 as u32), v86);
							v211 = clt_r(v209, splat(v199 as u32));
							v212 = bic_r(v7, v211);
							v214 = add_r(splat(v196 as u32), mul_r(splat(4u32 as u32), v209));
							v216 = add64(splat64(v193 as u64), cat_w(v214, R([vdupq_n_u32(0); 1])));
							v217 = ld_u32(base_on(&v211, 0u64.wrapping_add((v193 as u64))), ix_on(v211, v214), 1);
							v219 = bsl_r(v212, splat(0u32 as u32), bsl_r(v211, v217, v203));
							v220 = fla(cx.fp as u64 + 91136, 8);
							v221 = and_r(v86, splat(15));
							v222 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
							v223 = v87.checked_div(16u32).unwrap_or(0);
							if ((v223 <= 1u32)) {
								v238 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
								(v243, v244, v245) = (v219, 1u32, v204);
								'l37: loop {
									v246 = { let v = words1(v243); let l = words1(splat(v244 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v247 = iota(cx.lid0 % 32);
									v249 = cge_r(v247, splat(v244 as u32));
									v250 = bic_r(v7, v249);
									v252 = bsl_r(v250, v243, bsl_r(v249, v246, v245));
									v254 = cge_r(v221, splat(v244 as u32));
									v256 = bsl_r(v254, add_r(v243, v252), v243);
									v257 = v244.wrapping_shl(1u32 as u32);
									if ((v257 < 16u32)) {
										(v243, v244, v245) = (v256, v257, v252);
										continue 'l37;
									} else {
										v261 = { let v = words1(v256); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v261; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
										v263 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v256, v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v266 = fla(cx.fp as u64 + 93956, 8);
										v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
										v268 = (((cx.fp as u64 + 94208).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v268 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v270 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v7, 8);
										(v273, v274, v275, v276) = (v252, v205, v206, v207);
										break 'b49;
									}
								}
							} else {
								v241 = fla(cx.fp as u64 + 94208, 4);
								(v283, v284, v285) = (v219, 1u32, v205);
								'l38: loop {
									v286 = { let v = words1(v283); let l = words1(splat(v284 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v287 = iota(cx.lid0 % 32);
									v289 = cge_r(v287, splat(v284 as u32));
									v290 = bic_r(v7, v289);
									v292 = bsl_r(v290, v283, bsl_r(v289, v286, v285));
									v294 = cge_r(v221, splat(v284 as u32));
									v296 = bsl_r(v294, add_r(v283, v292), v283);
									v297 = v284.wrapping_shl(1u32 as u32);
									if ((v297 < 16u32)) {
										(v283, v284, v285) = (v296, v297, v292);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v296; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
											v303 = ceq_r(v221, splat(15u32 as u32));
											v304 = any(&v303);
											if v304 {
												v308 = add64(splat64(v40 as u64), mul64(cat_w(v222, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v309 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
												{ let i = words1(v222); stj_u32(v303, v309, |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v223 <= 16u32)) {
												v317 = clt_r(v221, splat(v223 as u32));
												v318 = bic_r(v7, v317);
												v322 = ld_u32(base_on(&v317, 0u64.wrapping_add((v40 as u64))), ix_on(v317, v221), 4);
												v324 = bsl_r(v318, splat(0u32 as u32), bsl_r(v317, v322, v206));
												(v334, v335, v336) = (v324, 1u32, v207);
												'l73: loop {
													v337 = { let v = words1(v334); let l = words1(splat(v335 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v339 = cge_r(v287, splat(v335 as u32));
													v340 = bic_r(v7, v339);
													v342 = bsl_r(v340, v334, bsl_r(v339, v337, v336));
													v344 = cge_r(v221, splat(v335 as u32));
													v346 = bsl_r(v344, add_r(v334, v342), v334);
													v347 = v335.wrapping_shl(1u32 as u32);
													if ((v347 < 16u32)) {
														(v334, v335, v336) = (v346, v347, v342);
														continue 'l73;
													} else {
														v351 = fla(cx.fp as u64 + 93952, 8);
														v352 = sub_r(v346, v324);
														v354 = { let v = words1(v352); let l = words1(and_r(v222, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v355 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v354, v355), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v359 = fla(cx.fp as u64 + 93956, 8);
														v360 = { let v = words1(v346); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v360, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v327, v328) = (v324, v342);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v117 {
														'b94: {
															if v117 {
																if ((0u32 < v223)) {
																	(v382, v383) = (0u32, 0u32);
																	'l101: loop {
																		v386 = v40.wrapping_add((((v382 as u64)).wrapping_mul(4u64)));
																		v387 = (((v386 as u64)) as *const u32).read_unaligned();
																		(((v386 as u64)) as *mut u32).write_unaligned(v383);
																		v389 = v383.wrapping_add(v387);
																		if v117 {
																			v402 = v382.wrapping_add(1u32);
																			if v117 {
																				if ((v402 < v223)) {
																					(v382, v383) = (v402, v389);
																					continue 'l101;
																				} else {
																					v391 = v389;
																					break 'b94;
																				}
																			} else {
																				v391 = v389;
																				break 'b94;
																			}
																		} else {
																			v391 = v389;
																			break 'b94;
																		}
																	}
																} else {
																	v391 = 0u32;
																	break 'b94;
																}
															} else {
																v391 = 0u32;
																break 'b94;
															}
														}
														(((v40.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v391);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v366 = fla(cx.fp as u64 + 93952, 8);
												v370 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, v222, 4);
												v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v370, v371), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v375 = fla(cx.fp as u64 + 93956, 8);
												v379 = (((v40.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v379 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v327, v328) = (v206, v207);
												break 'b91;
											}
										}
										v330 = fla(cx.fp as u64 + 93952, 8);
										v331 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v7, 8);
										(v273, v274, v275, v276) = (v204, v292, v327, v328);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v277 = fla(cx.fp as u64 + 95232, 8);
							v278 = fla(cx.fp as u64 + 91392, 8);
							cpy(at((cx.fp as u64 + 91392), iota(0), 8), at((cx.fp as u64 + 95232), iota(0), 8), &v7, 8);
							cpy(at((cx.fp as u64 + 91136), iota(0), 8), at((cx.fp as u64 + 91392), iota(0), 8), &v7, 8);
							v281 = any(&v211);
							if v281 {
								v410 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words1(v214); stj_u32(v211, add_r(splat(v208 as u32), v410), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v415 = fla(cx.fp as u64 + 91140, 8);
						v416 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v417 = (((cx.fp as u64 + 91140).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
						v418 = v208.wrapping_add(v417);
						v419 = v202.wrapping_add(v87);
						if ((v419 < v199)) {
							(v202, v203, v204, v205, v206, v207, v208) = (v419, v219, v273, v274, v275, v276, v418);
							continue 'l31;
						} else {
							v226 = v418;
							break 'b32;
						}
					}
				} else {
					v226 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v227 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v228 = (((cx.fp as u64 + 84480).wrapping_add(first(&v7) as u64 * 64)) as *const u64).read_unaligned();
				v229 = fla(cx.fp as u64 + 84512, 64);
				v230 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 84512).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				v232 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v233 = (((cx.fp as u64 + 84492).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v233)) {
					(v424, v425, v426, v427, v428, v429, v430) = (0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), 0u32);
					'l39: loop {
						'b67: {
							v431 = add_r(splat(v424 as u32), v86);
							v433 = clt_r(v431, splat(v233 as u32));
							v434 = bic_r(v7, v433);
							v436 = add_r(splat(v231 as u32), mul_r(splat(4u32 as u32), v431));
							v438 = add64(splat64(v228 as u64), cat_w(v436, R([vdupq_n_u32(0); 1])));
							v439 = ld_u32(base_on(&v433, 0u64.wrapping_add((v228 as u64))), ix_on(v433, v436), 1);
							v441 = bsl_r(v434, splat(0u32 as u32), bsl_r(v433, v439, v425));
							v442 = fla(cx.fp as u64 + 91136, 8);
							v443 = and_r(v86, splat(15));
							v444 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
							v445 = v87.checked_div(16u32).unwrap_or(0);
							if ((v445 <= 1u32)) {
								v456 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
								(v461, v462, v463) = (v441, 1u32, v426);
								'l52: loop {
									v464 = { let v = words1(v461); let l = words1(splat(v462 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v465 = iota(cx.lid0 % 32);
									v467 = cge_r(v465, splat(v462 as u32));
									v468 = bic_r(v7, v467);
									v470 = bsl_r(v468, v461, bsl_r(v467, v464, v463));
									v472 = cge_r(v443, splat(v462 as u32));
									v474 = bsl_r(v472, add_r(v461, v470), v461);
									v475 = v462.wrapping_shl(1u32 as u32);
									if ((v475 < 16u32)) {
										(v461, v462, v463) = (v474, v475, v470);
										continue 'l52;
									} else {
										v479 = { let v = words1(v474); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v479; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
										v481 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v474, v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v484 = fla(cx.fp as u64 + 93956, 8);
										v485 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
										v486 = (((cx.fp as u64 + 94208).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v486 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v488 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v7, 8);
										(v491, v492, v493, v494) = (v470, v427, v428, v429);
										break 'b67;
									}
								}
							} else {
								v459 = fla(cx.fp as u64 + 94208, 4);
								(v501, v502, v503) = (v441, 1u32, v427);
								'l53: loop {
									v504 = { let v = words1(v501); let l = words1(splat(v502 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v505 = iota(cx.lid0 % 32);
									v507 = cge_r(v505, splat(v502 as u32));
									v508 = bic_r(v7, v507);
									v510 = bsl_r(v508, v501, bsl_r(v507, v504, v503));
									v512 = cge_r(v443, splat(v502 as u32));
									v514 = bsl_r(v512, add_r(v501, v510), v501);
									v515 = v502.wrapping_shl(1u32 as u32);
									if ((v515 < 16u32)) {
										(v501, v502, v503) = (v514, v515, v510);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v514; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(16 * r), v.0[r]); } }
											v521 = ceq_r(v443, splat(15u32 as u32));
											v522 = any(&v521);
											if v522 {
												v526 = add64(splat64(v40 as u64), mul64(cat_w(v444, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v527 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
												{ let i = words1(v444); stj_u32(v521, v527, |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b111: {
											if ((v445 <= 16u32)) {
												v535 = clt_r(v443, splat(v445 as u32));
												v536 = bic_r(v7, v535);
												v540 = ld_u32(base_on(&v535, 0u64.wrapping_add((v40 as u64))), ix_on(v535, v443), 4);
												v542 = bsl_r(v536, splat(0u32 as u32), bsl_r(v535, v540, v428));
												(v552, v553, v554) = (v542, 1u32, v429);
												'l97: loop {
													v555 = { let v = words1(v552); let l = words1(splat(v553 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v557 = cge_r(v505, splat(v553 as u32));
													v558 = bic_r(v7, v557);
													v560 = bsl_r(v558, v552, bsl_r(v557, v555, v554));
													v562 = cge_r(v443, splat(v553 as u32));
													v564 = bsl_r(v562, add_r(v552, v560), v552);
													v565 = v553.wrapping_shl(1u32 as u32);
													if ((v565 < 16u32)) {
														(v552, v553, v554) = (v564, v565, v560);
														continue 'l97;
													} else {
														v569 = fla(cx.fp as u64 + 93952, 8);
														v570 = sub_r(v564, v542);
														v572 = { let v = words1(v570); let l = words1(and_r(v444, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v573 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v572, v573), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v577 = fla(cx.fp as u64 + 93956, 8);
														v578 = { let v = words1(v564); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v578, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v545, v546) = (v542, v560);
														break 'b111;
													}
												}
											} else {
												'b106: {
													if v117 {
														'b114: {
															if v117 {
																if ((0u32 < v445)) {
																	(v600, v601) = (0u32, 0u32);
																	'l118: loop {
																		v604 = v40.wrapping_add((((v600 as u64)).wrapping_mul(4u64)));
																		v605 = (((v604 as u64)) as *const u32).read_unaligned();
																		(((v604 as u64)) as *mut u32).write_unaligned(v601);
																		v607 = v601.wrapping_add(v605);
																		if v117 {
																			v620 = v600.wrapping_add(1u32);
																			if v117 {
																				if ((v620 < v445)) {
																					(v600, v601) = (v620, v607);
																					continue 'l118;
																				} else {
																					v609 = v607;
																					break 'b114;
																				}
																			} else {
																				v609 = v607;
																				break 'b114;
																			}
																		} else {
																			v609 = v607;
																			break 'b114;
																		}
																	}
																} else {
																	v609 = 0u32;
																	break 'b114;
																}
															} else {
																v609 = 0u32;
																break 'b114;
															}
														}
														(((v40.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v609);
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v584 = fla(cx.fp as u64 + 93952, 8);
												v588 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, v444, 4);
												v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v588, v589), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v593 = fla(cx.fp as u64 + 93956, 8);
												v597 = (((v40.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v597 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v545, v546) = (v428, v429);
												break 'b111;
											}
										}
										v548 = fla(cx.fp as u64 + 93952, 8);
										v549 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v7, 8);
										(v491, v492, v493, v494) = (v426, v510, v545, v546);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v495 = fla(cx.fp as u64 + 95232, 8);
							v496 = fla(cx.fp as u64 + 91392, 8);
							cpy(at((cx.fp as u64 + 91392), iota(0), 8), at((cx.fp as u64 + 95232), iota(0), 8), &v7, 8);
							cpy(at((cx.fp as u64 + 91136), iota(0), 8), at((cx.fp as u64 + 91392), iota(0), 8), &v7, 8);
							v499 = any(&v433);
							if v499 {
								v628 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words1(v436); stj_u32(v433, add_r(splat(v430 as u32), v628), |j| ((0u64.wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v633 = fla(cx.fp as u64 + 91140, 8);
						v634 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v635 = (((cx.fp as u64 + 91140).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
						v636 = v430.wrapping_add(v635);
						v637 = v424.wrapping_add(v87);
						if ((v637 < v233)) {
							(v424, v425, v426, v427, v428, v429, v430) = (v637, v441, v491, v492, v493, v494, v636);
							continue 'l39;
						} else {
							v448 = v636;
							break 'b40;
						}
					}
				} else {
					v448 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v449 = cne_r(v86, splat(0u32 as u32));
				v450 = v449;
				v451 = bic_r(v7, v450);
				v452 = any(&v451);
				if v452 {
					v642 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v643 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v644 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
					v645 = (((cx.fp as u64 + 84508).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					v646 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v647 = (((cx.fp as u64 + 84492).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v643.wrapping_add(((v645.wrapping_add(4u32.wrapping_mul(v647)) as u64))) as u64)) as *mut u32).write_unaligned(v226);
					v653 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v654 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v655 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
					v656 = (((cx.fp as u64 + 84512).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					v657 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v658 = (((cx.fp as u64 + 84492).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v654.wrapping_add(((v656.wrapping_add(4u32.wrapping_mul(v658)) as u64))) as u64)) as *mut u32).write_unaligned(v448);
					v664 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v665 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					(((v665.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v226);
					v668 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v669 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					(((v669.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v448);
					v672 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v673 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v674 = fla(cx.fp as u64 + 84528, 64);
					v675 = ld_u32(((cx.fp as u64 + 84528)) as *const u8, iota(0), 64);
					v676 = (((cx.fp as u64 + 84528).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v673.wrapping_add(((v676.wrapping_add(4u32.wrapping_mul(v226)) as u64))) as u64)) as *mut u32).write_unaligned(v448);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v452 {
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v451, 64);
					v686 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v687 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v689 = (((v687.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v691 = bsl_r(v451, splat(if ((v689 != 0u32)) { u32::MAX } else { 0 }), v449);
					v694 = v691;
					break 'b70;
				} else {
					v694 = v449;
					break 'b70;
				}
			}
			v695 = v694;
			v696 = bic_r(v7, v695);
			v697 = any(&v696);
			if v697 {
				'b100: {
					v699 = fla(cx.fp as u64 + 46848, 104);
					v701 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v702 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v88, v701);
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v696, 64);
					v704 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v705 = (((cx.fp as u64 + 84480).wrapping_add(first(&v696) as u64 * 64)) as *const u64).read_unaligned();
					v707 = (((v705.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v708 = fla(cx.fp as u64 + 50176, 104);
					v710 = splat(if ((v702 == v702)) { u32::MAX } else { 0 });
					v711 = bic_r(v696, v710);
					v712 = (l64(v160)[first(&v696)] as u64);
					v714 = eq64(v160, splat64(v712 as u64));
					v715 = bic_r(v696, v714);
					v716 = orr_r(v711, v715);
					v717 = any(&v716);
					if v717 {
						iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, splat64(v702 as u64), v160, splat(v707 as u32));
						v721 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v696, 104);
						break 'b100;
					} else {
						iba50dfb0f8d4ce68(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v702, v712, v707);
						v725 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v696, 104);
						break 'b100;
					}
				}
				'b115: {
					cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v696, 104);
					i2edeb4ff03fcd54c(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v166, v189, v699, 3u32, v113);
					v730 = v113.wrapping_add(360u64);
					v731 = (((v730 as u64)) as *const u32).read_unaligned();
					v732 = (v731 != 0u32);
					if v732 {
						v740 = splat(if v732 { u32::MAX } else { 0 });
						break 'b115;
					} else {
						v736 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v738 = bsl_r(v696, splat(if ((v736 != 0u32)) { u32::MAX } else { 0 }), splat(if v732 { u32::MAX } else { 0 }));
						v740 = v738;
						break 'b115;
					}
				}
				'b127: {
					v742 = (words1(and_r(v740, splat(1)))[first(&v696)] as i32);
					if ((!((v742 != 0)))) {
						'b130: {
							v746 = fla(cx.fp as u64 + 53504, 472);
							v747 = any(&v715);
							if v747 {
								i06c788103af8d83a(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
								v754 = fla(cx.fp as u64 + 121344, 472);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v696, 472);
								break 'b130;
							} else {
								i6b617629d8e8f082(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v712, v189);
								v758 = fla(cx.fp as u64 + 121344, 472);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v696, 472);
								break 'b130;
							}
						}
						id427c17c48cd0070(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v189, v746, v113);
						break 'b127;
					} else {
						break 'b127;
					}
				}
				'b135: {
					v750 = (((v730 as u64)) as *const u32).read_unaligned();
					v751 = (v750 != 0u32);
					if v751 {
						v769 = splat(if v751 { u32::MAX } else { 0 });
						break 'b135;
					} else {
						v765 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v767 = bsl_r(v696, splat(if ((v765 != 0u32)) { u32::MAX } else { 0 }), splat(if v751 { u32::MAX } else { 0 }));
						v769 = v767;
						break 'b135;
					}
				}
				v771 = (words1(and_r(v769, splat(1)))[first(&v696)] as i32);
				if ((!((v771 != 0)))) {
					'b140: {
						v775 = fla(cx.fp as u64 + 68608, 472);
						v776 = any(&v715);
						if v776 {
							i06c788103af8d83a(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
							v780 = fla(cx.fp as u64 + 121344, 472);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v696, 472);
							break 'b140;
						} else {
							i6b617629d8e8f082(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v712, v189);
							v784 = fla(cx.fp as u64 + 121344, 472);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v696, 472);
							break 'b140;
						}
					}
					i0de3bccd8d6d58ac(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v189, v775, v113);
					return;
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3327d309ab4a40f6(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v5: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v42: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v43: R<1>;
	let mut v83: R<1>;
	v5 = k;
	v14 = (l64(a1)[first(&v5)] as u64);
	v16 = eq64(a1, splat64(v14 as u64));
	v17 = bic_r(v5, v16);
	v18 = any(&v17);
	if v18 {
		v20 = add64(a1, splat64(8u64 as u64));
		v21 = lda_u32(v20, v5);
		v23 = (137u32 & ((!15u32)));
		v24 = v23.wrapping_add(192u32);
		v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat(v24 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v29 = lda_u32(a1, v5);
		v33 = add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		(v37, v38, v39) = (v5, splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v40 = any(&v37);
				if v40 {
					v56 = lda_u32(v20, v37);
					v58 = clt_r(v38, v56);
					v59 = and_r(v37, v58);
					v60 = any(&v59);
					if v60 {
						sta_u32(add64(v33, mul64(cat_w(add_r(splat(3u32 as u32), v38), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59, v39);
						v70 = add_r(add_r(mul_r(v38, splat(v24 as u32)), splat(v23 as u32)), splat(64u32 as u32));
						v71 = lda_u32(a1, v59);
						v73 = add_r(v70, mul_r(splat(3u32 as u32), v71));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v73), 4);
						v79 = bsl_r(v59, add_r(v39, v77), v39);
						if v60 {
							v83 = bsl_r(v59, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39) = (v59, v83, v79);
							continue 'l3;
						} else {
							v42 = v79;
							break 'b8;
						}
					} else {
						v42 = v39;
						break 'b8;
					}
				} else {
					v42 = v39;
					break 'b8;
				}
			}
			v43 = lda_u32(v20, v5);
			sta_u32(add64(v33, mul64(cat_w(add_r(splat(3u32 as u32), v43), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v5, v42);
			sta_u32(add64(v33, splat64(0u64 as u64)), v5, v42);
			sta_u32(add64(v33, splat64(4u64 as u64)), v5, splat(1u32 as u32));
			sta_u32(add64(v33, splat64(8u64 as u64)), v5, splat(1u32 as u32));
			return ;
		}
	} else {
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, v14);
		return ;
	}
}

/// `k0_pass_keep_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3330f49f642a867b(cx: Cx) {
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
	i38dace3ef8c1389e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33855657721e87d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i30b6921c3d82564d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3388e3b4e7fd4526(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i14bad8953c5b75f2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla(cx.fp as u64 + 6400, 80);
			i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla(cx.fp as u64 + 18432, 80);
			cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v8, 80);
			v15 = idb2f0f2c984c9650(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `probe_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i338a55e5292903b3(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v124: bool;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v158: bool;
	let mut v306: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v190: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v171: R<1>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v204: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v248: R<1>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v216: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	'b4: {
		v0 = k;
		v2 = R([vdupq_n_u32(0); 1]);
		v25 = 0u32;
		v26 = (l64(a0)[first(&v0)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = any(&v29);
		if v30 {
			(v37, v38, v39, v40, v41, v42) = (v0, v2, splat(v25 as u32), splat(v25 as u32), splat(v25 as u32), splat(v25 as u32));
			'l3: loop {
				(v44, v45, v46) = (v37, v38, v39);
				'l5: loop {
					'b10: {
						v47 = any(&v44);
						if v47 {
							v53 = lda_u32(add64(a0, splat64(316u64 as u64)), v44);
							v54 = ceq_r(v53, splat(3u32 as u32));
							v55 = v54;
							v56 = and_r(v44, v55);
							v57 = add64(a0, splat64(324u64 as u64));
							v58 = lda_u32(v57, v56);
							v61 = and_r(v54, cne_r(v58, splat(0u32 as u32)));
							v62 = and_r(v44, v61);
							v63 = any(&v62);
							if v63 {
								'b15: {
									v66 = lda_u32(v57, v62);
									v67 = sub_r(v66, splat(1u32 as u32));
									v68 = add64(a0, splat64(184u64 as u64));
									v70 = lda_u32(add64(v68, splat64(44u64 as u64)), v62);
									v71 = add_r(v70, v67);
									v72 = lda_u64(v68, v62);
									v74 = lda_u64(add64(a0, splat64(344u64 as u64)), v62);
									v80 = lda_u32(add64(v72, add64(v74, cat_w(mul_r(splat(4u32 as u32), v67), R([vdupq_n_u32(0); 1])))), v62);
									sta_u32(v57, v62, v80);
									v83 = lda_u32(add64(a0, splat64(300u64 as u64)), v62);
									v84 = i87a0ee76edd6f381(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v62, a0, v68, v71, v83);
									v86 = cne_r(v84, splat((0i64 as i32) as u32));
									v87 = and_r(v62, v86);
									v88 = bic_r(v62, v87);
									v89 = bic_r(v88, v45);
									v90 = any(&v89);
									if v90 {
										v94 = lda_u32(add64(a0, splat64(304u64 as u64)), v89);
										v96 = lda_u32(add64(a0, splat64(308u64 as u64)), v89);
										v97 = idb2f0f2c984c9650(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v89, a0, v94, v96, v68, v71);
										v98 = v97;
										v99 = and_r(v89, v98);
										v100 = bsl_r(v99, v71, v46);
										v101 = orr_r(v45, v99);
										(v104, v105) = (v101, v100);
										break 'b15;
									} else {
										(v104, v105) = (v45, v46);
										break 'b15;
									}
								}
								v106 = bic_r(v62, v104);
								(v44, v45, v46) = (v106, v104, v105);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v49 = bic_r(v37, v45);
						v50 = any(&v49);
						if v50 {
							(v118, v119, v120, v121, v122, v123) = (v49, v40, v41, v42, v45, v46);
							'l16: loop {
								'b24: {
									v124 = any(&v118);
									if v124 {
										v129 = add64(a0, splat64(324u64 as u64));
										v130 = lda_u32(v129, v118);
										v131 = add64(a0, splat64(328u64 as u64));
										v132 = lda_u32(v131, v118);
										v134 = clt_r(v130, v132);
										v135 = and_r(v118, v134);
										v136 = any(&v135);
										if v136 {
											'b29: {
												v139 = add64(a0, splat64(316u64 as u64));
												v140 = lda_u32(v139, v135);
												v142 = ceq_r(v140, splat(1u32 as u32));
												v143 = and_r(v135, v142);
												v144 = bic_r(v135, v142);
												v145 = any(&v143);
												if v145 {
													v149 = lda_u64(add64(a0, splat64(184u64 as u64)), v143);
													v151 = lda_u32(add64(a0, splat64(320u64 as u64)), v143);
													v152 = lda_u32(v129, v143);
													v153 = ie4b2dc1641d93749(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, v149, 0u32, v151, v152);
													v154 = bsl_r(v143, v153, v119);
													v157 = v154;
													break 'b29;
												} else {
													v157 = v119;
													break 'b29;
												}
											}
											'b36: {
												v158 = any(&v144);
												if v158 {
													'b37: {
														v160 = lda_u32(v139, v144);
														v162 = ceq_r(v160, splat(4u32 as u32));
														v163 = and_r(v144, v162);
														v164 = bic_r(v144, v162);
														v165 = any(&v163);
														if v165 {
															v190 = lda_u32(v129, v163);
															v192 = lda_u64(add64(a0, splat64(184u64 as u64)), v163);
															v194 = lda_u32(add64(a0, splat64(336u64 as u64)), v163);
															v199 = lda_u32(add64(v192, cat_w(add_r(v194, mul_r(splat(4u32 as u32), v190)), R([vdupq_n_u32(0); 1]))), v163);
															v200 = bsl_r(v163, v199, v120);
															v203 = v200;
															break 'b37;
														} else {
															v203 = v120;
															break 'b37;
														}
													}
													'b47: {
														v204 = any(&v164);
														if v204 {
															'b49: {
																v206 = lda_u32(v139, v164);
																v208 = ceq_r(v206, splat(5u32 as u32));
																v209 = and_r(v164, v208);
																v210 = bic_r(v164, v208);
																v211 = any(&v209);
																if v211 {
																	v218 = add64(a0, splat64(184u64 as u64));
																	v220 = lda_u32(add64(v218, splat64(44u64 as u64)), v209);
																	v222 = lda_u64(add64(v218, splat64(32u64 as u64)), v209);
																	v224 = lda_u32(add64(a0, splat64(336u64 as u64)), v209);
																	v226 = add64(v222, cat_w(v224, R([vdupq_n_u32(0); 1])));
																	v227 = lda_u32(v129, v209);
																	v228 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v209, v226, v227);
																	v231 = bsl_r(v209, add_r(v220, (lo::<1, 2>(v228))), v121);
																	v234 = v231;
																	break 'b49;
																} else {
																	v234 = v121;
																	break 'b49;
																}
															}
															v235 = lda_u32(v129, v210);
															v236 = bsl_r(v210, v235, v234);
															v237 = bsl_r(v164, v236, v203);
															(v214, v215) = (v237, v236);
															break 'b47;
														} else {
															(v214, v215) = (v203, v121);
															break 'b47;
														}
													}
													v216 = bsl_r(v144, v214, v157);
													(v168, v169, v170) = (v216, v214, v215);
													break 'b36;
												} else {
													(v168, v169, v170) = (v157, v120, v121);
													break 'b36;
												}
											}
											'b44: {
												v171 = lda_u32(v129, v135);
												sta_u32(v129, v135, add_r(v171, splat(1u32 as u32)));
												v174 = add64(a0, splat64(184u64 as u64));
												v176 = lda_u32(add64(v174, splat64(44u64 as u64)), v135);
												v177 = clt_r(v168, v176);
												v178 = v177;
												v179 = bic_r(v135, v178);
												v181 = lda_u32(add64(v174, splat64(48u64 as u64)), v179);
												v184 = orr_r(v177, cge_r(v168, v181));
												v185 = and_r(v135, v184);
												v186 = bic_r(v135, v185);
												v187 = bic_r(v186, v122);
												v188 = any(&v187);
												if v188 {
													'b48: {
														v239 = lda_u32(v139, v187);
														v240 = ceq_r(v239, splat(0u32 as u32));
														v241 = v240;
														v242 = and_r(v187, v241);
														v243 = any(&v242);
														if v243 {
															v251 = lda_u32(add64(a0, splat64(332u64 as u64)), v242);
															v252 = i87a0ee76edd6f381(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v242, a0, v174, v168, v251);
															v254 = bsl_r(v242, cne_r(v252, splat((0i64 as i32) as u32)), v240);
															v257 = v254;
															break 'b48;
														} else {
															v257 = v240;
															break 'b48;
														}
													}
													'b52: {
														v258 = v257;
														v259 = and_r(v187, v258);
														v260 = any(&v259);
														if v260 {
															v262 = lda_u32(v131, v259);
															sta_u32(v129, v259, v262);
															v264 = orr_r(v185, v259);
															v267 = v264;
															break 'b52;
														} else {
															v267 = v185;
															break 'b52;
														}
													}
													v268 = bic_r(v187, v267);
													v269 = bic_r(v268, v122);
													v270 = any(&v269);
													if v270 {
														v273 = lda_u32(add64(a0, splat64(300u64 as u64)), v269);
														v274 = i87a0ee76edd6f381(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v269, a0, v174, v168, v273);
														v276 = cne_r(v274, splat((0i64 as i32) as u32));
														v277 = and_r(v269, v276);
														v278 = orr_r(v267, v277);
														v279 = bic_r(v269, v278);
														v280 = bic_r(v279, v122);
														v281 = any(&v280);
														if v281 {
															v285 = lda_u32(add64(a0, splat64(304u64 as u64)), v280);
															v287 = lda_u32(add64(a0, splat64(308u64 as u64)), v280);
															v288 = idb2f0f2c984c9650(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v280, a0, v285, v287, v174, v168);
															v289 = v288;
															v290 = and_r(v280, v289);
															v291 = bsl_r(v290, v168, v123);
															v292 = orr_r(v122, v290);
															(v246, v247) = (v292, v291);
															break 'b44;
														} else {
															(v246, v247) = (v122, v123);
															break 'b44;
														}
													} else {
														(v246, v247) = (v122, v123);
														break 'b44;
													}
												} else {
													(v246, v247) = (v122, v123);
													break 'b44;
												}
											}
											v248 = bic_r(v135, v246);
											(v118, v119, v120, v121, v122, v123) = (v248, v168, v169, v170, v246, v247);
											continue 'l16;
										} else {
											break 'b24;
										}
									} else {
										break 'b24;
									}
								}
								v126 = bic_r(v49, v122);
								v127 = any(&v126);
								if v127 {
									v295 = add64(a0, splat64(312u64 as u64));
									v296 = lda_u32(v295, v126);
									v298 = ceq_r(v296, splat(4294967295u32 as u32));
									v299 = and_r(v126, v298);
									v300 = bsl_r(v299, splat(4294967295u32 as u32), v123);
									v301 = orr_r(v122, v299);
									v302 = bic_r(v126, v301);
									v303 = any(&v302);
									if v303 {
										v306 = lda_u32(v295, v302);
										i9a79021b0df2c174(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v302, a0, v306);
										(v110, v111, v112, v113, v114) = (v301, v300, v119, v120, v121);
										break 'b17;
									} else {
										(v110, v111, v112, v113, v114) = (v301, v300, v119, v120, v121);
										break 'b17;
									}
								} else {
									(v110, v111, v112, v113, v114) = (v122, v123, v119, v120, v121);
									break 'b17;
								}
							}
						} else {
							(v110, v111, v112, v113, v114) = (v45, v46, v40, v41, v42);
							break 'b17;
						}
					}
					v115 = bic_r(v37, v110);
					v116 = any(&v115);
					if v116 {
						(v37, v38, v39, v40, v41, v42) = (v115, v110, v111, v112, v113, v114);
						continue 'l3;
					} else {
						v35 = v111;
						break 'b4;
					}
				}
			}
		} else {
			v33 = i45338e8c16290aac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v26);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33d28d819bb3710b(cx: Cx) {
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
	idf42205f01f15f55(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i341c1e770446370e(cx: Cx) {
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
	i2d2b62609ec43d90(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i341c574e92efca04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v60: bool;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v132: R<1>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: R<2>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v205: R<2>;
	let mut v209: u64;
	let mut v213: u32;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v245: u64;
	let mut v246: R<1>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v300: u64;
	let mut v303: R<1>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v311: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v317: u32;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v291: R<1>;
	let mut v336: u64;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v456: u32;
	let mut v460: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v376: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v454: R<1>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v422: R<1>;
	let mut v424: R<2>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	v16 = k;
	v46 = 0u32;
	v48 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64 + 7936);
	v76 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64 + 50176);
	{ let f = [(v78 as u64); 16]; core::ptr::copy(f[first(&v16)] as *const u8, (v76 as u64) as *mut u8, 176); }
	{ let f = [(v76 as u64); 16]; core::ptr::copy(f[first(&v16)] as *const u8, (v75 as u64) as *mut u8, 176); }
	v81 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(16u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v16, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v16, v120);
		v122 = bic_r(v16, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v150);
			v152 = v148.wrapping_add(324u64);
			v153 = (((v152 as u64)) as *const u32).read_unaligned();
			v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v103), splat(3u32 as u32))));
			v160 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v122, v157), 1);
			v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v164 = and_r(v122, v163);
			v165 = orr_r(v121, v164);
			v166 = bic_r(v122, v165);
			v167 = any(&v166);
			if v167 {
				'b15: {
					v170 = (((v92 as u64)) as *const u32).read_unaligned();
					v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v173 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
					v174 = (((v152 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
					v182 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), v181, splat(v170 as u32));
					v184 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v185 = v184.wrapping_sub(1u32);
					v186 = fla(cx.fp as u64 + 22784, 48);
					v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v188);
					v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v191);
					v193 = fla(cx.fp as u64 + 24320, 48);
					v195 = splat(if ((v189 == v189)) { u32::MAX } else { 0 });
					v196 = bic_r(v166, v195);
					v198 = splat(if ((v192 == v192)) { u32::MAX } else { 0 });
					v199 = bic_r(v166, v198);
					v200 = orr_r(v196, v199);
					v201 = any(&v200);
					if v201 {
						ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, splat64(v189 as u64), splat64(v192 as u64), 5u32, v172, 2u32);
						v205 = fla(cx.fp as u64 + 36352, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v166, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32);
						v209 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v209 as u64); 16], &v166, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v166, 48);
				v213 = (((v152 as u64)) as *const u32).read_unaligned();
				v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v213 as u32), v103), splat(2u32 as u32))));
				v220 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v217), 1);
				v221 = v220;
				v222 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
				v223 = cne_r(v222, splat(4294967295u32 as u32));
				v224 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170, v172);
				v225 = id4a3fc2a22f186f6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224);
				v226 = and_r(v225, splat(v185 as u32));
				(v228, v229, v230, v231, v232, v233) = (v166, splat(0u32 as u32), v226, splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v48);
				'l16: loop {
					'b21: {
						v234 = any(&v228);
						if v234 {
							v240 = cle_r(v229, splat(v185 as u32));
							v241 = and_r(v228, v240);
							v242 = any(&v241);
							if v242 {
								'b26: {
									v245 = v151.wrapping_add(384u64);
									v246 = mul_r(splat(16u32 as u32), v230);
									v248 = add64(splat64(v245 as u64), cat_w(v246, R([vdupq_n_u32(0); 1])));
									v249 = { let a = at(0u64.wrapping_add((v245 as u64)), v246, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v241); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v250 = bsl_r(v241, v249, v231);
									v252 = ceq_r(v250, splat(0u32 as u32));
									v253 = and_r(v241, v252);
									v254 = any(&v253);
									if v254 {
										v258 = { let a = at(0u64.wrapping_add((v245 as u64)), v246, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v103, splat(1u32 as u32))); let b = bits(&v253); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v259 = bsl_r(v253, v258, v250);
										v262 = v259;
										break 'b26;
									} else {
										v262 = v250;
										break 'b26;
									}
								}
								'b32: {
									v264 = ceq_r(v262, splat(0u32 as u32));
									v265 = and_r(v241, v264);
									v266 = bsl_r(v265, splat(if true { u32::MAX } else { 0 }), v232);
									v267 = orr_r(v233, v265);
									v268 = bic_r(v241, v267);
									v269 = bic_r(v268, v165);
									v270 = any(&v269);
									if v270 {
										v273 = i5bf798f66e7b08db(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v269, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224, sub_r(v262, splat(1u32 as u32)), v170, v172);
										v274 = v273;
										v275 = and_r(v269, v274);
										v276 = orr_r(v267, v275);
										v277 = bic_r(v269, v276);
										v278 = bic_r(v277, v165);
										v281 = bsl_r(v278, and_r(add_r(v230, splat(1u32 as u32)), splat(v185 as u32)), v230);
										(v284, v285) = (v276, v281);
										break 'b32;
									} else {
										(v284, v285) = (v267, v230);
										break 'b32;
									}
								}
								v286 = bic_r(v241, v284);
								v287 = bic_r(v286, v165);
								v288 = any(&v287);
								if v288 {
									v291 = bsl_r(v287, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233) = (v287, v291, v285, v250, v266, v284);
									continue 'l16;
								} else {
									(v236, v237) = (v285, v266);
									break 'b21;
								}
							} else {
								(v236, v237) = (v230, v232);
								break 'b21;
							}
						} else {
							(v236, v237) = (v230, v232);
							break 'b21;
						}
					}
					if v167 {
						'b31: {
							v294 = v223;
							v295 = and_r(v166, v294);
							v296 = bic_r(v166, v294);
							v297 = any(&v295);
							if v297 {
								v300 = v151.wrapping_add(384u64);
								v303 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v236), splat(1u32 as u32)));
								v305 = add64(splat64(v300 as u64), cat_w(v303, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v300 as u64)), v303, 1); let xs = words1(v221); let ys = [0; 16]; let b = bits(&v295); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v310 = v237;
								break 'b31;
							} else {
								v310 = splat(if v60 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b39: {
							v311 = any(&v296);
							if v311 {
								'b40: {
									v313 = and_r(v224, splat(2147483647u32 as u32));
									v315 = add_r(splat(v172.wrapping_mul(8u32) as u32), v313);
									v317 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v320 = add_r(add_r(splat(v317 as u32), mul_r(splat(128u32 as u32), v315)), splat(8u32 as u32));
									v323 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v296, v320), 1);
									v324 = cne_r(v323, splat(0u32 as u32));
									v325 = v324;
									v326 = and_r(v296, v325);
									v327 = any(&v326);
									if v327 {
										v336 = v151.wrapping_add(384u64);
										v339 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v236), splat(2u32 as u32)));
										v341 = add64(splat64(v336 as u64), cat_w(v339, R([vdupq_n_u32(0); 1])));
										v342 = ie5424634020831ec(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v326, splat64(v75 as u64), splat64(v136 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103);
										{ let a = at(0u64.wrapping_add((v336 as u64)), v339, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v342)))); let ys = [0; 16]; let b = bits(&v326); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v349 = ceq_r(v237, R([vdupq_n_u32(0); 1]));
								v350 = and_r(v296, v349);
								v351 = bic_r(v296, v349);
								v352 = bsl_r(v350, splat(if false { u32::MAX } else { 0 }), v310);
								v353 = any(&v351);
								if v353 {
									'b49: {
										v355 = and_r(v351, v325);
										v356 = fla(cx.fp as u64 + 22816, 48);
										v357 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v360 = and_r(v324, cne_r(v357, splat(0u32 as u32)));
										v361 = and_r(v351, v360);
										v362 = bic_r(v351, v360);
										v363 = any(&v361);
										if v363 {
											'b50: {
												v366 = fla(cx.fp as u64 + 27904, 128);
												v367 = ibd94dc08f047ef42(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v361, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v366);
												v368 = iadc5b6f0d699f74f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v361, splat64(v75 as u64), splat64(v145 as u64), v186, v313, v366, v367);
												v369 = cne_r(v173, splat(4294967295u32 as u32));
												v370 = v369;
												v371 = and_r(v361, v370);
												v372 = any(&v371);
												if v372 {
													v378 = i6445761c6da8446d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v371, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v173);
													v380 = bsl_r(v371, cne_r(v378, splat(4294967295u32 as u32)), v369);
													v383 = v380;
													break 'b50;
												} else {
													v383 = v369;
													break 'b50;
												}
											}
											v385 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v386 = and_r(v361, v385);
											v387 = bic_r(v361, v385);
											v388 = ceq_r(v368, splat(0u32 as u32));
											v390 = bsl_r(v386, and_r(v388, v383), v352);
											v391 = any(&v387);
											if v391 {
												v393 = v388;
												v394 = and_r(v387, v393);
												v395 = bic_r(v387, v393);
												v397 = bsl_r(v394, ceq_r(v383, R([vdupq_n_u32(0); 1])), v390);
												v398 = any(&v395);
												if v398 {
													'b62: {
														v402 = ceq_r(and_r(v368, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v403 = v402;
														v404 = and_r(v395, v403);
														v405 = any(&v404);
														if v405 {
															v408 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v75 as u64); 16], &v404, 176);
															v410 = fla(cx.fp as u64 + 38912, 48);
															cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v404, 48);
															v412 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v413 = fla(cx.fp as u64 + 38936, 48);
															v414 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v419 = lda_u32(add64(v412, mul64(cat_w(add_r(v414, v313), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v404);
															v420 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v404, v408, v419);
															v422 = sub_r(and_r(v368, splat(268435455u32 as u32)), splat(1u32 as u32));
															v424 = lda_u64(add64(v420, splat64(600u64 as u64)), v404);
															v430 = lda_u32(add64(v420, add64(v424, cat_w(mul_r(splat(4u32 as u32), v422), R([vdupq_n_u32(0); 1])))), v404);
															v432 = bsl_r(v404, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v430.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v402);
															v435 = v432;
															break 'b62;
														} else {
															v435 = v402;
															break 'b62;
														}
													}
													v436 = bsl_r(v395, v435, v397);
													v375 = v436;
													break 'b49;
												} else {
													v375 = v397;
													break 'b49;
												}
											} else {
												v375 = v390;
												break 'b49;
											}
										} else {
											v375 = v352;
											break 'b49;
										}
									}
									v376 = any(&v362);
									if v376 {
										'b59: {
											v438 = ceq_r(v173, splat(4294967295u32 as u32));
											v439 = v438;
											v440 = bic_r(v362, v439);
											v441 = any(&v440);
											if v441 {
												v444 = i6445761c6da8446d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v440, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v173);
												v445 = cne_r(v444, splat(4294967295u32 as u32));
												v446 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v447 = and_r(v445, splat(1));
												v450 = bsl_r(v440, ceq_r(v447, and_r(v446, splat(1))), v438);
												v453 = v450;
												break 'b59;
											} else {
												v453 = v438;
												break 'b59;
											}
										}
										v454 = bsl_r(v362, v453, v375);
										v330 = v454;
										break 'b39;
									} else {
										v330 = v375;
										break 'b39;
									}
								} else {
									v330 = v352;
									break 'b39;
								}
							} else {
								v330 = v310;
								break 'b39;
							}
						}
						v332 = ceq_r(v330, R([vdupq_n_u32(0); 1]));
						v333 = and_r(v166, v332);
						v334 = any(&v333);
						if v334 {
							v456 = (((v152 as u64)) as *const u32).read_unaligned();
							v460 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v456 as u32), v103), splat(3u32 as u32))));
							{ let i = words1(v460); stj_u32(v333, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	}
}

/// `consolidate_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3436d86aa8c70e67(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i442f6ca3bef885bd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

