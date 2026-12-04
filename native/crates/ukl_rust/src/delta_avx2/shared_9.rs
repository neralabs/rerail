//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10c3fe55207c5acb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v77: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v79: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a2)[first(&v3)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a3)[first(&v3)] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v34 = fla(cx.fp as u64 + 6400, 368);
				v36 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
				v37 = fla(cx.fp as u64 + 18176, 368);
				v38 = any(&v21);
				if v38 {
					if97bc7d175cd950d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v36);
					v45 = fla(cx.fp as u64 + 61440, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v3, 368);
					break 'b6;
				} else {
					i60fb6b4023cf9329(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18, a1, 0u32, v36);
					v49 = fla(cx.fp as u64 + 61440, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v3, 368);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v3, 368);
			v53 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v34);
			(v55, v56, v57, v58) = (v3, v53, v8, splat(if v17 { u32::MAX } else { 0 }));
			'l7: loop {
				'b12: {
					v59 = any(&v55);
					if v59 {
						v67 = cne_r(v56, splat(4294967295u32 as u32));
						v68 = and_r(v55, v67);
						v69 = any(&v68);
						if v69 {
							(v74, v75, v76) = (v68, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l13: loop {
								'b18: {
									v77 = any(&v74);
									if v77 {
										v90 = and_r(clt_r(v75, splat(4u32 as u32)), v76);
										v91 = and_r(v74, v90);
										v92 = any(&v91);
										if v92 {
											v95 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v91, a0, a1, v56, v75);
											v99 = lda_u64(add64(a2, mul64(cat_w(v75, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v91);
											v101 = bsl_r(v91, eq64(v95, v99), v76);
											v102 = bic_r(v91, v57);
											v103 = any(&v102);
											if v103 {
												v107 = bsl_r(v102, add_r(v75, splat(1u32 as u32)), v75);
												(v74, v75, v76) = (v102, v107, v101);
												continue 'l13;
											} else {
												v79 = v101;
												break 'b18;
											}
										} else {
											v79 = v76;
											break 'b18;
										}
									} else {
										v79 = v76;
										break 'b18;
									}
								}
								'b23: {
									v80 = bic_r(v68, v57);
									v82 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
									v83 = and_r(v80, v82);
									v84 = bic_r(v80, v83);
									v85 = bic_r(v84, v57);
									v86 = any(&v85);
									if v86 {
										v110 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, a0, a1, v56, splat(4u32 as u32));
										sta_u32(a3, v85, (lo::<1, 2>(v110)));
										v113 = add64(a3, splat64(4u64 as u64));
										v114 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, a0, a1, v56, splat(5u32 as u32));
										sta_u32(v113, v85, (lo::<1, 2>(v114)));
										v117 = add64(a3, splat64(8u64 as u64));
										v118 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, a0, a1, v56, splat(6u32 as u32));
										sta_u32(v117, v85, (lo::<1, 2>(v118)));
										v121 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v58);
										v122 = orr_r(v57, v85);
										(v125, v126) = (v122, v121);
										break 'b23;
									} else {
										(v125, v126) = (v57, v58);
										break 'b23;
									}
								}
								v127 = bic_r(v68, v125);
								v128 = any(&v127);
								if v128 {
									v130 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v127, v34);
									v131 = bsl_r(v127, v130, v56);
									(v55, v56, v57, v58) = (v127, v131, v125, v126);
									continue 'l7;
								} else {
									(v61, v62) = (v125, v126);
									break 'b12;
								}
							}
						} else {
							(v61, v62) = (v57, v58);
							break 'b12;
						}
					} else {
						(v61, v62) = (v57, v58);
						break 'b12;
					}
				}
				v63 = bic_r(v3, v61);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v62);
				v42 = v64;
				break 'b5;
			}
		} else {
			v40 = i9dcf271774e251d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, v22, v27);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i113496d42a40fa1d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v56: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v224: R<2>;
	let mut v228: u64;
	let mut v233: R<1>;
	let mut v235: u32;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v258: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v287: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v312: bool;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v467: u32;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v356: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v379: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v333: R<1>;
	let mut v336: R<2>;
	let mut v387: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v500: u32;
	let mut v501: u64;
	let mut v502: R<2>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v521: R<1>;
	let mut v527: R<1>;
	let mut v533: R<1>;
	let mut v539: R<1>;
	let mut v541: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v559: R<2>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v411: u32;
	let mut v412: R<2>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v389: R<1>;
	let mut v391: u32;
	let mut v393: R<2>;
	let mut v398: R<2>;
	let mut v399: i32;
	let mut v403: R<1>;
	let mut v428: bool;
	let mut v424: R<1>;
	let mut v568: R<1>;
	let mut v570: R<2>;
	let mut v575: R<1>;
	let mut v581: R<1>;
	let mut v598: R<1>;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v419: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v586: u32;
	let mut v587: u64;
	let mut v588: R<2>;
	let mut v590: R<1>;
	let mut v608: bool;
	let mut v448: u32;
	let mut v449: R<2>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v430: R<1>;
	let mut v433: R<2>;
	let mut v596: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v456: R<1>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v627: R<1>;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v642: R<1>;
	let mut v644: R<2>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v656: u32;
	let mut v657: u64;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v682: u32;
	let mut v683: u64;
	let mut v684: u32;
	let mut v685: u64;
	let mut v687: u32;
	v13 = k;
	v56 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64 + 7936);
	v77 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64 + 49664);
	{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v76 as u64) as *mut u8, 176); }
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = i564a118471375f25(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
				v175 = i3a78df95534f121f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b17: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), v198, splat(v171 as u32));
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = fla(cx.fp as u64 + 23552, 48);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = fla(cx.fp as u64 + 25088, 48);
						v214 = splat(if ((v208 == v208)) { u32::MAX } else { 0 });
						v215 = bic_r(v187, v214);
						v217 = splat(if ((v211 == v211)) { u32::MAX } else { 0 });
						v218 = bic_r(v187, v217);
						v219 = orr_r(v215, v218);
						v220 = any(&v219);
						if v220 {
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, splat64(v208 as u64), splat64(v211 as u64), 5u32, v173, 2u32);
							v224 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v187, 48);
							break 'b17;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
							v228 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v228 as u64); 8], &v187, 48);
							break 'b17;
						}
					}
					'b22: {
						cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v187, 48);
						v233 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v235 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v238 = add_r(add_r(splat(v235 as u32), mul_r(splat(128u32 as u32), v233)), splat(8u32 as u32));
						v241 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v238), 1);
						v242 = cne_r(v241, splat(0u32 as u32));
						v243 = ibaf8291a6c1f4d9e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
						v245 = cne_r(v243, splat(4294967295u32 as u32));
						v246 = and_r(v187, v245);
						v247 = any(&v246);
						if v247 {
							v249 = ie1cc82d63d6e4a31(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v246, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v171, v173);
							v251 = ceq_r(v249, splat(4294967295u32 as u32));
							v252 = and_r(v246, v251);
							v253 = orr_r(v186, v252);
							v254 = bic_r(v246, v253);
							v255 = any(&v254);
							if v255 {
								'b28: {
									v262 = mul_r(splat(4u32 as u32), v249);
									v265 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(2u32 as u32))));
									v268 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v265), 1);
									v269 = cat_w(v268, R([vdupq_n_u32(0); 1]));
									v272 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(1u32 as u32))));
									v275 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v272), 1);
									v278 = add64(v269, sx64(v275));
									v279 = cne_r(v200, splat(268435455u32 as u32));
									v282 = and_r(v279, cne_r(v200, splat(268435454u32 as u32)));
									v283 = and_r(v254, v282);
									v284 = any(&v283);
									if v284 {
										v287 = add_r(splat(5u32 as u32), v175);
										v291 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v283, v287), 4);
										v292 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v283, v76, v291);
										(v310, v311) = (v283, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v312 = any(&v310);
												if v312 {
													v320 = clt_r(v311, v204);
													v321 = and_r(v310, v320);
													v322 = any(&v321);
													if v322 {
														v325 = (words1(v311)[first(&v321)] as u32);
														v326 = i4372b048686add20(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v325);
														ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, v292, v200, v311, v326);
														v328 = bic_r(v321, v253);
														v329 = any(&v328);
														if v329 {
															v333 = bsl_r(v328, add_r(v311, splat(1u32 as u32)), v311);
															(v310, v311) = (v328, v333);
															continue 'l27;
														} else {
															break 'b39;
														}
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
											'b51: {
												v314 = bic_r(v283, v253);
												v315 = v242;
												v316 = and_r(v314, v315);
												v317 = any(&v316);
												if v317 {
													v336 = i0c9c36f31ce3577e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, splat64(v76 as u64), splat64(v137 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, v292, v200, v204, v336);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v341 = eq64(v269, splat64((0i64 as i64) as u64));
											v342 = bic_r(v314, v341);
											v344 = bsl_r(v342, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v346 = lda_u64(add64(v292, splat64(600u64 as u64)), v314);
											v351 = add64(v292, add64(v346, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
											v352 = v344;
											sta_u32(v351, v314, v352);
											i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v314, v292, v200, v352);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v297 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(3u32 as u32))));
								v300 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v297), 1);
								v301 = eq64(v269, v278);
								v304 = orr_r(v301, ceq_r(v300, splat(268435455u32 as u32)));
								v305 = and_r(v254, v304);
								v306 = orr_r(v253, v305);
								v307 = bic_r(v254, v306);
								v308 = any(&v307);
								if v308 {
									'b48: {
										v356 = ibaf8291a6c1f4d9e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v307, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
										v360 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v356), splat(4u32 as u32))));
										v363 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v307, v360), 1);
										v365 = add_r(splat(5u32 as u32), and_r(v363, splat(7)));
										v369 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v307, v365), 4);
										v370 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v369);
										v372 = lt64s(splat64((0i64 as i64) as u64), v269);
										v373 = and_r(v307, v372);
										v374 = any(&v373);
										if v374 {
											(v385, v386) = (v373, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v387 = any(&v385);
													if v387 {
														v406 = clt_r(v386, v204);
														v407 = and_r(v385, v406);
														v408 = any(&v407);
														if v408 {
															v411 = (words1(v386)[first(&v407)] as u32);
															v412 = i4372b048686add20(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v407, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v411);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v407, v370, v300, v386, v412);
															v414 = bic_r(v407, v306);
															v415 = any(&v414);
															if v415 {
																v419 = bsl_r(v414, add_r(v386, splat(1u32 as u32)), v386);
																(v385, v386) = (v414, v419);
																continue 'l47;
															} else {
																break 'b61;
															}
														} else {
															break 'b61;
														}
													} else {
														break 'b61;
													}
												}
												v389 = bic_r(v373, v306);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v389, v370, v300, v204, v269);
												v391 = ((-1i64 as i32) as u32);
												v393 = lda_u64(add64(v370, splat64(600u64 as u64)), v389);
												v398 = add64(v370, add64(v393, cat_w(mul_r(splat(4u32 as u32), v300), R([vdupq_n_u32(0); 1]))));
												v399 = (v391 as i32);
												sta_u32(v398, v389, splat(v399 as u32));
												i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v389, v370, v300, splat(v399 as u32));
												v403 = bsl_r(v389, add_r(v300, splat(1u32 as u32)), v300);
												v379 = v403;
												break 'b48;
											}
										} else {
											v379 = v300;
											break 'b48;
										}
									}
									'b63: {
										v381 = lt64s(splat64((0i64 as i64) as u64), v278);
										v382 = and_r(v307, v381);
										v383 = any(&v382);
										if v383 {
											(v426, v427) = (v382, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v428 = any(&v426);
													if v428 {
														v443 = clt_r(v427, v204);
														v444 = and_r(v426, v443);
														v445 = any(&v444);
														if v445 {
															v448 = (words1(v427)[first(&v444)] as u32);
															v449 = i4372b048686add20(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v444, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v448);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v444, v370, v379, v427, v449);
															v451 = bic_r(v444, v306);
															v452 = any(&v451);
															if v452 {
																v456 = bsl_r(v451, add_r(v427, splat(1u32 as u32)), v427);
																(v426, v427) = (v451, v456);
																continue 'l62;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
												v430 = bic_r(v382, v306);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v430, v370, v379, v204, v278);
												v433 = lda_u64(add64(v370, splat64(600u64 as u64)), v430);
												sta_u32(add64(v370, add64(v433, cat_w(mul_r(splat(4u32 as u32), v379), R([vdupq_n_u32(0); 1])))), v430, splat((1i64 as i32) as u32));
												i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v430, v370, v379, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v424 = orr_r(v306, v307);
									v258 = v424;
									break 'b22;
								} else {
									v258 = v306;
									break 'b22;
								}
							} else {
								v258 = v253;
								break 'b22;
							}
						} else {
							v258 = v186;
							break 'b22;
						}
					}
					v259 = bic_r(v187, v258);
					v260 = any(&v259);
					if v260 {
						v460 = ceq_r(v200, splat(268435455u32 as u32));
						v461 = and_r(v259, v460);
						v462 = orr_r(v258, v461);
						v463 = bic_r(v259, v462);
						v464 = any(&v463);
						if v464 {
							'b42: {
								v467 = (((v153 as u64)) as *const u32).read_unaligned();
								v471 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v467 as u32), v104), splat(2u32 as u32))));
								v474 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v463, v471), 1);
								v476 = v474;
								v477 = i01cf2ddc27594109(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v463, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
								v478 = i972732dd4d8b687d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v463, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v199, v477, v171, v173);
								v479 = v242;
								v480 = and_r(v463, v479);
								v481 = fla(cx.fp as u64 + 23584, 48);
								v482 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v484 = and_r(v242, cne_r(v482, splat(0u32 as u32)));
								v485 = v484;
								v486 = and_r(v463, v485);
								v487 = any(&v486);
								if v487 {
									v490 = fla(cx.fp as u64 + 27648, 128);
									v491 = i47c0d2aea6f105ce(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v486, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v490);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v494 = v476;
								v496 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v494.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v497 = and_r(v463, v496);
								v498 = any(&v497);
								if v498 {
									'b64: {
										v500 = (((v206 as u64)) as *const u32).read_unaligned();
										v501 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v497, v76, v500);
										v502 = fla(cx.fp as u64 + 32768, 176);
										cpy(at((cx.fp as u64 + 32768), iota(0), 176), [(v76 as u64); 8], &v497, 176);
										v504 = mul_r(splat(8u32 as u32), v174);
										v507 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(2u32 as u32))));
										v509 = add64(splat64(v146 as u64), cat_w(v507, R([vdupq_n_u32(0); 1])));
										v510 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v497, v507), 1);
										v511 = i208777c4101dedc7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v497, v502, splat64(v152 as u64), v478, v204, v510);
										v512 = mul_r(splat(8u32 as u32), v200);
										v515 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(0u32 as u32))));
										{ let i = words1(v515); stj_u32(v497, v174, |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v521 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(1u32 as u32))));
										{ let i = words1(v521); stj_u32(v497, v511, |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v527 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(2u32 as u32))));
										{ let i = words1(v527); stj_u32(v497, splat(0u32 as u32), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v533 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(3u32 as u32))));
										{ let i = words1(v533); stj_u32(v497, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v539 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(4u32 as u32))));
										v541 = add64(splat64(v501 as u64), cat_w(v539, R([vdupq_n_u32(0); 1])));
										v542 = and_r(v497, v485);
										v543 = bic_r(v497, v485);
										v544 = any(&v542);
										if v544 {
											v551 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v542, v507), 1);
											v554 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(1u32 as u32))));
											v557 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v542, v554), 1);
											v559 = iab75c14131cc0640(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v542, v76, v551, v511, sub_r(v557, splat(1u32 as u32)));
											v560 = lo::<1, 2>(v559);
											v563 = v560;
											break 'b64;
										} else {
											v563 = splat(v56 as u32);
											break 'b64;
										}
									}
									'b77: {
										{ let i = words1(v539); stj_u32(v497, bsl_r(v543, splat(0u32 as u32), v563), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v568 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(5u32 as u32))));
										v570 = add64(splat64(v501 as u64), cat_w(v568, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v568); stj_u32(v497, bsl_r(v543, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v575 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(6u32 as u32))));
										{ let i = words1(v575); stj_u32(v497, splat(0u32 as u32), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v581 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(7u32 as u32))));
										{ let i = words1(v581); stj_u32(v497, splat(0u32 as u32), |j| ((0u64.wrapping_add((v501 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v544 {
											v586 = (((v209 as u64)) as *const u32).read_unaligned();
											v587 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v542, v76, v586);
											v588 = fla(cx.fp as u64 + 27648, 128);
											v590 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i1b28531ee8f27f7a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v542, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v587 as u64), v175, v588, v204, splat(if false { u32::MAX } else { 0 }), orr_r(v590, add_r(v200, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v596 = orr_r(v462, v497);
									v547 = v596;
									break 'b58;
								} else {
									v547 = v462;
									break 'b58;
								}
							}
							v548 = bic_r(v463, v547);
							v549 = any(&v548);
							if v549 {
								v598 = add_r(splat(5u32 as u32), v175);
								v602 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v548, v598), 4);
								v603 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v548, v76, v602);
								(v606, v607) = (v548, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v608 = any(&v606);
										if v608 {
											v614 = clt_r(v607, v204);
											v615 = and_r(v606, v614);
											v616 = any(&v615);
											if v616 {
												v619 = (words1(v607)[first(&v615)] as u32);
												v620 = i4372b048686add20(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v615, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v619);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v615, v603, v200, v607, v620);
												v622 = bic_r(v615, v547);
												v623 = any(&v622);
												if v623 {
													v627 = bsl_r(v622, add_r(v607, splat(1u32 as u32)), v607);
													(v606, v607) = (v622, v627);
													continue 'l73;
												} else {
													break 'b84;
												}
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									}
									'b89: {
										v610 = and_r(v548, v479);
										v611 = any(&v610);
										if v611 {
											v633 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v478), splat(2u32 as u32))));
											v636 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v610, v633), 1);
											ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v610, v603, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v636), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v642 = v494;
										v644 = lda_u64(add64(v603, splat64(600u64 as u64)), v548);
										v649 = add64(v603, add64(v644, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
										v650 = v642;
										sta_u32(v649, v548, v650);
										i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v548, v603, v200, v650);
										v653 = and_r(v548, v485);
										v654 = any(&v653);
										if v654 {
											v656 = (((v209 as u64)) as *const u32).read_unaligned();
											v657 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v653, v76, v656);
											v658 = fla(cx.fp as u64 + 27648, 128);
											v659 = fla(cx.fp as u64 + 32768, 176);
											cpy(at((cx.fp as u64 + 32768), iota(0), 176), [(v76 as u64); 8], &v653, 176);
											v664 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
											v667 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v653, v664), 1);
											v668 = i208777c4101dedc7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v653, v659, splat64(v152 as u64), v478, v204, v667);
											v669 = cne_r(v668, splat(4294967295u32 as u32));
											v670 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i1b28531ee8f27f7a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v653, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v657 as u64), v175, v658, v204, v669, orr_r(v670, add_r(v200, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v678 = and_r(v484, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v494.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v679 = and_r(v548, v678);
									v680 = any(&v679);
									if v680 {
										v682 = (((v209 as u64)) as *const u32).read_unaligned();
										v683 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, v76, v682);
										v684 = (((v206 as u64)) as *const u32).read_unaligned();
										v685 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, v76, v684);
										v687 = (((v685.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										if616296da448ce73(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v683 as u64), splat(v687 as u32), v175, v603, v200);
										return ;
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

/// `delta_runs_cap`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i113f35e850f39ef3(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = i795fafd046252051(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i114e214e0b160e7f(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v122: R<1>;
	v1 = k;
	v24 = (l64(a0)[first(&v1)] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(36u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla(cx.fp as u64 + 3328, 36);
					zro(at((cx.fp as u64 + 3328), iota(0), 36), &v42, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v50 = fla(cx.fp as u64 + 3332, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3332)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v52 = fla(cx.fp as u64 + 3336, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v54 = fla(cx.fp as u64 + 3340, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3340)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v56 = fla(cx.fp as u64 + 3344, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3344)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v58 = fla(cx.fp as u64 + 3348, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3348)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v60 = fla(cx.fp as u64 + 3352, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3352)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v62 = fla(cx.fp as u64 + 3356, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3356)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v64 = fla(cx.fp as u64 + 3360, 36);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3360)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v67 = ld_u32(((cx.fp as u64 + 3328).wrapping_add((v36 as u64))) as *const u8, iota(0), 36);
					v68 = add64(a0, splat64(72u64 as u64));
					v70 = add64(v68, splat64(v35.wrapping_mul(8u64) as u64));
					v71 = lda_u64(v70, v42);
					v72 = lda_u32(v37, v42);
					ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v71, v72, splat(0u32 as u32), a2);
					v74 = lda_u64(v70, v42);
					v75 = lda_u32(v37, v42);
					ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v74, v75, splat(1u32 as u32), a3);
					v78 = cgt_r(v67, splat(2u32 as u32));
					v79 = and_r(v42, v78);
					v80 = any(&v79);
					if v80 {
						v88 = lda_u64(v70, v79);
						v89 = lda_u32(v37, v79);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v79, v88, v89, splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v94 = cgt_r(v67, splat(3u32 as u32));
					v95 = and_r(v42, v94);
					v96 = any(&v95);
					if v96 {
						v98 = lda_u64(v70, v95);
						v99 = lda_u32(v37, v95);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v95, v98, v99, splat(3u32 as u32), a5);
						v101 = lda_u64(v70, v95);
						v102 = lda_u32(v37, v95);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v95, v101, v102, splat(4u32 as u32), a6);
						v104 = lda_u64(v70, v95);
						v105 = lda_u32(v37, v95);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v95, v104, v105, splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v109 = lda_u64(v70, v42);
				v110 = lda_u32(v37, v42);
				v112 = lda_u32(add64(a0, splat64(148u64 as u64)), v42);
				v114 = lda_u64(add64(v109, splat64(600u64 as u64)), v42);
				sta_u32(add64(v109, add64(v114, cat_w(mul_r(splat(4u32 as u32), v110), R([vdupq_n_u32(0); 1])))), v42, v112);
				i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v42, v109, v110, v112);
				v122 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v122, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v83 = add64(a0, splat64(v36 as u64));
		v84 = lda_u32(v83, v1);
		sta_u32(v83, v1, add_r(v84, splat(1u32 as u32)));
		return ;
	} else {
		ifb5c612a05bcddeb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1166554a50078359(cx: Cx) {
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
	i9634038e8ce0a4de(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i116b40f1a9e0e9c8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v18: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v95: u32;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = 0u32;
		v27 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a9), 1);
		v28 = ceq_r(v27, splat(6u32 as u32));
		v31 = orr_r(v28, ceq_r(v27, splat(8u32 as u32)));
		v32 = and_r(v2, v31);
		v33 = any(&v32);
		if v33 {
			v35 = i90bb4dd6dc3ef564(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v32, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v38, v39) = (v32, v35);
			break 'b3;
		} else {
			(v38, v39) = (v14, splat(v18 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v2, v38);
		v41 = any(&v40);
		if v41 {
			'b11: {
				v43 = a7.wrapping_add(324u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v44 as u32), a8), splat(0u32 as u32))));
				v51 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v40, v48), 1);
				v52 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v40, a1, v51);
				v54 = ceq_r(v52, splat(0u32 as u32));
				v55 = and_r(v40, v54);
				v56 = any(&v55);
				if v56 {
					v61 = ceq_r(v27, splat(3u32 as u32));
					v64 = orr_r(v61, ceq_r(v27, splat(4u32 as u32)));
					v65 = and_r(v55, v64);
					v66 = bsl_r(v65, splat(1u32 as u32), v39);
					v67 = orr_r(v38, v65);
					v68 = bic_r(v55, v67);
					v69 = any(&v68);
					if v69 {
						'b16: {
							v77 = cne_r(v27, splat(1u32 as u32));
							v80 = and_r(v77, cne_r(v27, splat(2u32 as u32)));
							v81 = and_r(v68, v80);
							v82 = any(&v81);
							if v82 {
								v85 = i90bb4dd6dc3ef564(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v81, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v86 = bsl_r(v81, v85, v66);
								v87 = orr_r(v67, v81);
								(v90, v91) = (v87, v86);
								break 'b16;
							} else {
								(v90, v91) = (v67, v66);
								break 'b16;
							}
						}
						v92 = bic_r(v68, v90);
						v93 = any(&v92);
						if v93 {
							v95 = (((v43 as u64)) as *const u32).read_unaligned();
							v99 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v95 as u32), a8), splat(1u32 as u32))));
							v102 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v92, v99), 1);
							v103 = fla(cx.fp as u64 + 9984, 168);
							v104 = fla(cx.fp as u64 + 15360, 168);
							i57b911f0981acc7d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v92, a0, a2, v102, a3);
							v106 = fla(cx.fp as u64 + 40448, 168);
							cpy(at((cx.fp as u64 + 15360), iota(0), 168), at((cx.fp as u64 + 40448), iota(0), 168), &v92, 168);
							cpy(at((cx.fp as u64 + 9984), iota(0), 168), at((cx.fp as u64 + 15360), iota(0), 168), &v92, 168);
							v112 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v102), splat(0u32 as u32))));
							v115 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v92, v112), 1);
							v117 = i92a4c3c455726ac4(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v92, splat64(a1 as u64), v103, v115, splat64(a7 as u64), a8, a9);
							v118 = bsl_r(v92, v117, v91);
							v119 = orr_r(v90, v92);
							(v72, v73) = (v119, v118);
							break 'b11;
						} else {
							(v72, v73) = (v90, v91);
							break 'b11;
						}
					} else {
						(v72, v73) = (v67, v66);
						break 'b11;
					}
				} else {
					(v72, v73) = (v38, v39);
					break 'b11;
				}
			}
			v74 = bic_r(v40, v72);
			v75 = any(&v74);
			if v75 {
				'b21: {
					v123 = ceq_r(v27, splat(1u32 as u32));
					v124 = and_r(v74, v123);
					v125 = any(&v124);
					if v125 {
						v128 = fla(cx.fp as u64 + 9728, 280);
						i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v124, a0, a1, a4, a7, a8, a6);
						v130 = fla(cx.fp as u64 + 46080, 280);
						cpy(at((cx.fp as u64 + 9728), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v124, 280);
						v132 = ie074910ca225f7c3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v124, v128, a9);
						v133 = bsl_r(v124, v132, v73);
						v134 = orr_r(v72, v124);
						(v137, v138) = (v134, v133);
						break 'b21;
					} else {
						(v137, v138) = (v72, v73);
						break 'b21;
					}
				}
				v139 = bic_r(v74, v137);
				v140 = any(&v139);
				if v140 {
					'b26: {
						v143 = ceq_r(v27, splat(2u32 as u32));
						v144 = and_r(v139, v143);
						v145 = any(&v144);
						if v145 {
							v148 = fla(cx.fp as u64 + 18688, 4);
							{ let i = words1(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v150 = fla(cx.fp as u64 + 18944, 4);
							{ let i = words1(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64 + 18944)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v152 = fla(cx.fp as u64 + 19200, 280);
							i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v144, a0, a1, a4, a7, a8, a6);
							v154 = fla(cx.fp as u64 + 46080, 280);
							cpy(at((cx.fp as u64 + 19200), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v144, 280);
							v156 = i640bd0a4c8d2b34e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v144, v152, a9, v148, v150);
							v157 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 18688)) as *const u32).add(8 * r))));
							v158 = bsl_r(v144, v157, v138);
							v159 = orr_r(v137, v144);
							(v162, v163) = (v159, v158);
							break 'b26;
						} else {
							(v162, v163) = (v137, v138);
							break 'b26;
						}
					}
					v164 = bic_r(v139, v162);
					v165 = any(&v164);
					if v165 {
						v167 = ceq_r(v27, splat(3u32 as u32));
						v170 = orr_r(v167, ceq_r(v27, splat(4u32 as u32)));
						v171 = and_r(v164, v170);
						v172 = bsl_r(v171, splat(1u32 as u32), v163);
						v173 = orr_r(v162, v171);
						v174 = bic_r(v164, v173);
						v175 = any(&v174);
						if v175 {
							v178 = i90bb4dd6dc3ef564(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v174, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v179 = bsl_r(v174, v178, v172);
							v59 = v179;
							break 'b8;
						} else {
							v59 = v172;
							break 'b8;
						}
					} else {
						v59 = v163;
						break 'b8;
					}
				} else {
					v59 = v138;
					break 'b8;
				}
			} else {
				v59 = v73;
				break 'b8;
			}
		} else {
			v59 = v39;
			break 'b8;
		}
	}
	return v59;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i116f7d495338ea19(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ie0f4c0ab686ccb0d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ib26268552c3e093d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `text_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i118611c9de4a25eb(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	'b4: {
		v0 = k;
		v5 = 0u32;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = fla(cx.fp as u64 + 768, 4);
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v14, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v21, v22, v23) = (v0, splat(v5 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v26 = fla(cx.fp as u64 + 1024, 4);
					v27 = i1e6568adbd46ef59(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v21, a0, v12, v26);
					v28 = bsl_r(v21, v27, v22);
					v29 = cne_r(v27, splat(0u32 as u32));
					v32 = and_r(v29, cne_r(v28, splat(4294967295u32 as u32)));
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v38 = bsl_r(v33, add_r(v23, v28), v23);
						(v21, v22, v23) = (v33, v28, v38);
						continue 'l3;
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i6c6101939aba2735(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i120b49af7678f137(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: bool;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 46592, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46592), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v37);
	v39 = ie03457f0e0bd2210(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v10, v16, a5);
	v40 = fla(cx.fp as u64 + 7616, 216);
	v41 = ld_u64(((cx.fp as u64 + 7616)) as *const u8, iota(0), 216);
	v43 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v43);
	v46 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = v38.wrapping_add(432u64);
	v48 = (((cx.fp as u64 + 7616).wrapping_add(first(&v3) as u64 * 216)) as *const u64).read_unaligned();
	v49 = i966cff667aeceeac(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v48, v44, v46, v47);
	return v39;
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12eebd1f670b9aec(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1303dbb8634869ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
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
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i131407c22659f3bd(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i276d68b534486f17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13534b90398b1d89(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u32;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v44: bool;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = (l64(a0)[first(&v3)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = (a4 as u32);
				v27 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v31 = cne_r(and_r(ne64(v27, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v32 = and_r(v3, v31);
				v33 = bic_r(v3, v31);
				v34 = any(&v32);
				if v34 {
					'b10: {
						v40 = bsl_r(v32, splat(a1 as u32), splat(0u32 as u32));
						if v34 {
							(v46, v47, v48, v49, v50, v51) = (v32, v40, splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v55 = lda_u32(add64(a0, cat_w(add_r(v47, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
									v59 = lda_u64(add64(a0, cat_w(add_r(v47, splat(144u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
									v60 = bsl_w(v46, v59, v48);
									v62 = and_r(clt_r(a2, v55), splat(1));
									v69 = cne_r(and_r(and_r(v62, and_r(ne64(v60, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v70 = and_r(v46, v69);
									v71 = bic_r(v46, v69);
									v72 = any(&v70);
									if v72 {
										v82 = lda_u32(add64(a0, cat_w(add_r(v47, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v85 = cne_r(and_r(v82, splat(64u32 as u32)), splat(0u32 as u32));
										v86 = bic_r(v70, v85);
										v87 = bsl_r(v86, v47, splat(v23 as u32));
										v89 = add_r(v87, (lo::<1, 2>(v60)));
										v93 = lda_u64(add64(a0, cat_w(add_r(v47, splat(152u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v97 = lda_u32(add64(a0, cat_w(add_r(v47, splat(160u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v99 = and_r(ne64(v93, splat64(0u64 as u64)), splat(1));
										v103 = and_r(and_r(v99, and_r(clt_r(a2, v97), splat(1))), splat(0xff));
										v105 = add_r(v47, (lo::<1, 2>(v93)));
										v108 = cne_r(v103, splat((0i64 as i32) as u32));
										v109 = bic_r(v70, v108);
										v111 = bsl_r(v70, bsl_r(v109, v89, v105), v47);
										v114 = v111;
										break 'b17;
									} else {
										v114 = v47;
										break 'b17;
									}
								}
								v115 = bsl_r(v71, v114, v49);
								v116 = bsl_r(v71, v55, v50);
								v117 = orr_r(v51, v71);
								v118 = bic_r(v46, v117);
								v119 = any(&v118);
								if v119 {
									(v46, v47, v48, v49, v50, v51) = (v118, v114, v60, v115, v116, v117);
									continue 'l9;
								} else {
									(v74, v75) = (v116, v115);
									break 'b10;
								}
							}
						} else {
							(v74, v75) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v34 {
						v123 = sub_r(a2, v74);
						v125 = i6535045211cbf738(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, add_r(v75, splat(40u32 as u32)), v123, a3);
						v126 = bsl_w(v32, v125, splat64(0u64 as u64));
						v43 = v126;
						break 'b8;
					} else {
						v43 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v43 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v44 = any(&v33);
			if v44 {
				v132 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v33);
				v133 = sub_r(a2, v132);
				v135 = i6535045211cbf738(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, splat(a1.wrapping_add(40u32) as u32), v133, a3);
				v136 = bsl_w(v33, v135, v43);
				v38 = v136;
				break 'b5;
			} else {
				v38 = v43;
				break 'b5;
			}
		} else {
			v36 = i4529b1537d7974c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, a1, a2, a3, a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1380f523b7c36d3a(cx: Cx) {
	let mut v10: R<1>;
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
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: u64;
	let mut v130: u32;
	let mut v131: bool;
	let mut v145: R<1>;
	let mut v142: u32;
	let mut v143: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v146: bool;
	let mut v154: R<1>;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v184: bool;
	let mut v162: u32;
	let mut v156: i32;
	let mut v158: R<1>;
	let mut v188: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: R<2>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v205: u32;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v222: u32;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v223: R<2>;
	let mut v225: u32;
	let mut v227: u32;
	let mut v228: R<2>;
	let mut v230: u64;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v260: bool;
	let mut v249: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v262: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: u64;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v311: u32;
	let mut v318: u32;
	let mut v313: u32;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v331: bool;
	let mut v308: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v333: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v334: u32;
	let mut v352: R<1>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v57 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v81 >= v86)) {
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
	v91 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v92 = iota(cx.lid0);
	v93 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v94 = (cx.fp as u64 + 16896);
	v95 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v97 = (cx.fp as u64 + 59392);
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v16, v14, v91);
	if ((v100 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v104 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v16, v14, v100);
			v108 = v12.wrapping_add((((v100.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v111 = v13.wrapping_add(((v100.wrapping_mul(v59) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = v15.wrapping_add(v117);
			v119 = v16.wrapping_add(v117);
			v120 = v91.wrapping_sub(v104);
			v121 = ceq_r(v92, splat(0u32 as u32));
			v122 = v121;
			v123 = any(&v122);
			if v123 {
				'b17: {
					v125 = v43.wrapping_add(0u64);
					v130 = (((v118.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = (v120 >= v130);
					if v131 {
						v145 = splat(if v131 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v142 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v143 = (v142 != 0u32);
							if v143 {
								v154 = splat(if v143 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v150 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v152 = bsl_r(v122, splat(if ((v150 != 0u32)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
								v154 = v152;
								break 'b24;
							}
						}
						v156 = (words1(and_r(v154, splat(1)))[first(&v122)] as i32);
						v158 = bsl_r(v122, splat(if ((v156 != 0)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
						v145 = v158;
						break 'b17;
					}
				}
				'b27: {
					v146 = (words1(v145)[first(&v122)] != 0);
					if v146 {
						v162 = 1u32;
						break 'b27;
					} else {
						v162 = 0u32;
						break 'b27;
					}
				}
				(((v125 as u64)) as *mut u32).write_unaligned(v162);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v136 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v137 = (v136 != 0u32);
		if v137 {
			return;
		} else {
			v167 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v167);
			v169 = (cx.fp as u64 + 42496);
			{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v169 as u64) as *mut u8, 176); }
			v171 = (((v111 as u64)) as *const u64).read_unaligned();
			v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v10, v169, ((v171 as u32)));
			v175 = (((v108.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v175);
			v178 = (((v173.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v184 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v119, 2u32, ((420u32.wrapping_add(4u32.wrapping_mul((((v178 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v184)) {
				return;
			} else {
				'b30: {
					v188 = (v120 == 0u32);
					if v188 {
						v192 = v121;
						break 'b30;
					} else {
						v192 = splat(if v188 { u32::MAX } else { 0 });
						break 'b30;
					}
				}
				'b35: {
					v193 = v192;
					v194 = any(&v193);
					if v194 {
						v196 = fla(cx.fp as u64 + 30208, 16);
						v198 = (((v108.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v94, v198);
						v200 = fla(cx.fp as u64 + 42752, 16);
						zro(at((cx.fp as u64 + 42752), iota(0), 16), &v193, 16);
						{ let i = words1(iota(0)); stj_u64(v193, splat64(v199 as u64), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v203 = fla(cx.fp as u64 + 42760, 16);
						v205 = (((v199.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words1(iota(0)); stj_u32(v193, splat(v205 as u32), |j| (((cx.fp as u64 + 42760)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v207 = fla(cx.fp as u64 + 43520, 16);
						cpy(at((cx.fp as u64 + 43520), iota(0), 16), at((cx.fp as u64 + 42752), iota(0), 16), &v193, 16);
						v209 = fla(cx.fp as u64 + 30720, 16);
						cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 43520), iota(0), 16), &v193, 16);
						cpy(at((cx.fp as u64 + 30208), iota(0), 16), at((cx.fp as u64 + 30720), iota(0), 16), &v193, 16);
						if v194 {
							v222 = 0u32;
							'l36: loop {
								v223 = fla(cx.fp as u64 + 31488, 24);
								v225 = (((v176.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v227 = v225.wrapping_sub(6u32).wrapping_add(v222);
								v228 = fla(cx.fp as u64 + 32256, 24);
								id1fd6a380084c613(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v176, v227);
								v230 = (cx.fp as u64 + 45056);
								cpy(at((cx.fp as u64 + 32256), iota(0), 24), [(v230 as u64); 8], &v193, 24);
								cpy(at((cx.fp as u64 + 31488), iota(0), 24), at((cx.fp as u64 + 32256), iota(0), 24), &v193, 24);
								v233 = i77437864074e2a83(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v223);
								v234 = id62e037623f57ef3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v196, v223, v233);
								v240 = v168.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v222.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0))) as u64)));
								v242 = ceq_r(v234, splat(4294967295u32 as u32));
								v243 = bic_r(v193, v242);
								(((v240 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v243, v234, splat(0u32 as u32)))[last(&v193)] as u32));
								if v194 {
									v249 = v222.wrapping_add(1u32);
									if v194 {
										if ((v249 < 6u32)) {
											v222 = v249;
											continue 'l36;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				v214 = fla(cx.fp as u64 + 30208, 168);
				v215 = fla(cx.fp as u64 + 35584, 168);
				i080f571df81951bf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v173, v176, v120);
				v217 = fla(cx.fp as u64 + 54272, 168);
				cpy(at((cx.fp as u64 + 35584), iota(0), 168), at((cx.fp as u64 + 54272), iota(0), 168), &v10, 168);
				cpy(at((cx.fp as u64 + 30208), iota(0), 168), at((cx.fp as u64 + 35584), iota(0), 168), &v10, 168);
				v220 = idda1526ffeb8d6a0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v173, v120);
				(v257, v258, v259) = (v10, v92, splat(0u32 as u32));
				'l37: loop {
					'b46: {
						v260 = any(&v257);
						if v260 {
							v269 = clt_r(v258, splat(v220 as u32));
							v270 = and_r(v257, v269);
							v271 = any(&v270);
							if v271 {
								'b53: {
									v274 = cne_r(v258, splat(0u32 as u32));
									v275 = v274;
									v276 = and_r(v270, v275);
									v277 = any(&v276);
									if v277 {
										v280 = add64(v214, splat64(8u64 as u64));
										v281 = ld_u64(((cx.fp as u64 + 30208).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v282 = (((cx.fp as u64 + 30208).wrapping_add(8u64).wrapping_add(first(&v276) as u64 * 168)) as *const u64).read_unaligned();
										v283 = add64(v214, splat64(32u64 as u64));
										v284 = ld_u64(((cx.fp as u64 + 30208).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v285 = (((cx.fp as u64 + 30208).wrapping_add(8u64).wrapping_add(first(&v276) as u64 * 168)) as *const u64).read_unaligned();
										v286 = i0d1c81eb96489b4e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v276, splat64(v282 as u64), v283, splat64(v285 as u64), v258);
										v288 = bsl_r(v276, ceq_r(v286, splat(0u32 as u32)), v274);
										v291 = v288;
										break 'b53;
									} else {
										v291 = v274;
										break 'b53;
									}
								}
								'b62: {
									v292 = v291;
									v293 = and_r(v270, v292);
									v294 = any(&v293);
									if v294 {
										v296 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v293, v214, v258);
										v297 = bsl_r(v293, v296, v291);
										v300 = v297;
										break 'b62;
									} else {
										v300 = v291;
										break 'b62;
									}
								}
								v301 = v300;
								v302 = bic_r(v270, v301);
								v305 = bsl_r(v270, add_r(v259, bsl_r(v302, splat(0u32 as u32), splat(1u32 as u32))), v259);
								if v271 {
									v308 = bsl_r(v270, add_r(v258, splat(v93 as u32)), v258);
									(v257, v258, v259) = (v270, v308, v305);
									continue 'l37;
								} else {
									v262 = v305;
									break 'b46;
								}
							} else {
								v262 = v259;
								break 'b46;
							}
						} else {
							v262 = v259;
							break 'b46;
						}
					}
					'b54: {
						v263 = and_r(v92, splat(7));
						v264 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-3))));
						v265 = v93.checked_div(8u32).unwrap_or(0);
						if ((v265 <= 1u32)) {
							v311 = { let v = words1(v262); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v318 = v311;
							break 'b54;
						} else {
							'b61: {
								v313 = { let v = words1(v262); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v315 = ceq_r(v263, splat(0u32 as u32));
								v316 = any(&v315);
								if v316 {
									{ let i = words1(v264); stj_u32(v315, splat(v313 as u32), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b61;
								} else {
									break 'b61;
								}
							}
							(v328, v329, v330) = (v10, v263, splat(0u32 as u32));
							'l63: loop {
								'b70: {
									v331 = any(&v328);
									if v331 {
										v338 = clt_r(v329, splat(v265 as u32));
										v339 = and_r(v328, v338);
										v340 = any(&v339);
										if v340 {
											v346 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v339, v329), 4);
											v348 = bsl_r(v339, add_r(v330, v346), v330);
											if v340 {
												v352 = bsl_r(v339, add_r(v329, splat(8u32 as u32)), v329);
												(v328, v329, v330) = (v339, v352, v348);
												continue 'l63;
											} else {
												v333 = v348;
												break 'b70;
											}
										} else {
											v333 = v330;
											break 'b70;
										}
									} else {
										v333 = v330;
										break 'b70;
									}
								}
								v334 = { let v = words1(v333); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v318 = v334;
								break 'b54;
							}
						}
					}
					if v123 {
						(((v168.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v120)) as u64))) as u64)) as *mut u32).write_unaligned(v318);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `rel_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13d8791caa1dfa60(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v95: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v114: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v122: R<1>;
	let mut v142: R<1>;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(v51, v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v62 = add_r(v35, mul_r(splat(16u32 as u32), v51));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v76 = bsl_r(v71, add_r(v51, splat(1u32 as u32)), v51);
								(v50, v51) = (v71, v76);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v79 = 0u32;
							'l20: loop {
								v80 = add_r(v37, splat(v79 as u32));
								{ let i = words1(v80); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v95 = v79.wrapping_add(8u32);
									if v44 {
										if ((v95 < v36)) {
											v79 = v95;
											continue 'l20;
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
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v104 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v106 = ceq_r(v104, splat(4294967295u32 as u32));
						v107 = and_r(v43, v106);
						v108 = orr_r(v42, v107);
						v109 = bic_r(v43, v108);
						v110 = any(&v109);
						if v110 {
							(v118, v119) = (v109, splat(0u32 as u32));
							'l30: loop {
								'b37: {
									v120 = any(&v118);
									if v120 {
										v127 = clt_r(v119, v28);
										v128 = and_r(v118, v127);
										v129 = any(&v128);
										if v129 {
											v133 = add_r(v104, mul_r(splat(8u32 as u32), v119));
											{ let i = words1(v133); stj_u64(v128, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v137 = bic_r(v128, v108);
											v138 = any(&v137);
											if v138 {
												v142 = bsl_r(v137, add_r(v119, splat(1u32 as u32)), v119);
												(v118, v119) = (v137, v142);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v122 = add_r(a3, splat(216u32 as u32));
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v109, a0, v122, v104, mul_r(splat(8u32 as u32), v24), 1u32);
								v113 = v109;
								break 'b27;
							}
						} else {
							v113 = v109;
							break 'b27;
						}
					} else {
						v113 = v43;
						break 'b27;
					}
				}
				v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v114;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `ch_first2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14252f43852a78b4(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 368);
					v22 = fla(cx.fp as u64 + 18176, 368);
					if v12 {
						ifcdee67b45af4554(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
						v25 = fla(cx.fp as u64 + 61440, 368);
						cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
						break 'b8;
					} else {
						i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v8, a1, 0u32, a2, 1u32, a3);
						v29 = fla(cx.fp as u64 + 61440, 368);
						cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
				v33 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v21);
				v18 = v33;
				break 'b5;
			}
		} else {
			v16 = ic2bf6fdc45a9bf92(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i142f39d5df24e423(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v77: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v181: R<1>;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u32;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v207: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v164: R<1>;
	v7 = k;
	v28 = (((a1 as u64)) as *const u64).read_unaligned();
	v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v31 = (cx.fp as u64 + 3584);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v31 as u64) as *mut u8, 480); }
	v33 = (cx.fp as u64 + 3804);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	v35 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(splat(v34 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v36 = (((v33 as u64)) as *const u32).read_unaligned();
	v37 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v38 = (((v31 as u64)) as *const u32).read_unaligned();
	v40 = cge_r(v35, splat(v38 as u32));
	v41 = and_r(v7, v40);
	v42 = bic_r(v7, v41);
	v43 = any(&v42);
	if v43 {
		'b7: {
			v45 = i6c5cb54ebb77cc1d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v42, a0, v31, v35);
			v47 = add_r(a3, mul_r(splat(4u32 as u32), a4));
			v50 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v42, v47), 1);
			v51 = (cx.fp as u64 + 3588);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v54 = cge_r(v35, splat(v52 as u32));
			v55 = and_r(v42, v54);
			v56 = any(&v55);
			if v56 {
				'b8: {
					v59 = (((v33 as u64)) as *const u32).read_unaligned();
					v60 = bsl_r(v55, { let w0 = words1(v50); let w1 = words1(splat(v59 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v61 = add_r(v45, splat(40u32 as u32));
					v64 = cat_w(and_r(v61, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v67 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v61), 1);
					v71 = lo::<1, 2>(add64(v64, mul64(sx64(v67), splat64((4i64 as i64) as u64))));
					v73 = add_r(v71, mul_r(splat(4u32 as u32), v37));
					v75 = add64(splat64(a0 as u64), cat_w(v73, R([vdupq_n_u32(0); 1])));
					v76 = (cx.fp as u64 + 3808);
					v77 = (((v76 as u64)) as *const u32).read_unaligned();
					{ let i = words1(v73); stj_u32(v55, add_r(splat(v77 as u32), v60), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v80 = add_r(v45, splat(72u32 as u32));
					v81 = add_r(v80, splat(4u32 as u32));
					v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
					v86 = cne_r(v84, splat(0u32 as u32));
					v87 = and_r(v55, v86);
					v88 = any(&v87);
					if v88 {
						v97 = cat_w(and_r(v80, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v100 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v87, v80), 1);
						v106 = add64(splat64(a0 as u64), cat_w((lo::<1, 2>(add64(v97, mul64(sx64(v100), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v108 = add64(v106, cat_w(v37, R([vdupq_n_u32(0); 1])));
						v109 = v31.wrapping_add(232u64);
						v110 = v31.wrapping_add(56u64);
						v111 = cat_w(v35, R([vdupq_n_u32(0); 1]));
						v113 = add64(splat64(v110 as u64), mul64(v111, splat64(32u64 as u64)));
						v114 = v31.wrapping_add(16u64);
						v117 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v87, v35), 4);
						v118 = i8416a49827db2207(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v87, splat64(v109 as u64), v60, v113, v117);
						sta_u8(v108, v87, and_r(v118, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v123 = add_r(v45, splat(56u32 as u32));
					v124 = add_r(v123, splat(4u32 as u32));
					v127 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v124), 1);
					v128 = cne_r(v127, splat(0u32 as u32));
					v129 = v128;
					v130 = and_r(v55, v129);
					v134 = and_r(v128, ceq_r(and_r(v37, splat(63)), splat(0u32 as u32)));
					v135 = and_r(v55, v134);
					v136 = any(&v135);
					if v136 {
						v140 = cat_w(and_r(v123, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v143 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v123), 1);
						v147 = lo::<1, 2>(add64(v140, mul64(sx64(v143), splat64((8i64 as i64) as u64))));
						v150 = add_r(v147, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-6))))));
						v152 = add64(splat64(a0 as u64), cat_w(v150, R([vdupq_n_u32(0); 1])));
						v153 = v31.wrapping_add(232u64);
						v154 = v31.wrapping_add(56u64);
						v159 = ld_u32((0u64.wrapping_add((v154 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v135, v35), 32);
						v160 = ib6d9e84d2bb02715(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v135, v153, v60, v159);
						{ let i = words1(v150); stj_u64(v135, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v164 = orr_r(v41, v55);
				v91 = v164;
				break 'b7;
			} else {
				v91 = v41;
				break 'b7;
			}
		}
		v92 = bic_r(v42, v91);
		v93 = any(&v92);
		if v93 {
			v166 = fla(cx.fp as u64 + 21760, 480);
			cpy(at((cx.fp as u64 + 21760), iota(0), 480), [(v31 as u64); 8], &v92, 480);
			v168 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v92, splat64(a0 as u64), v166, v35);
			v169 = add_r(v168, splat(4u32 as u32));
			v172 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v92, v169), 1);
			v174 = cne_r(v172, splat(0u32 as u32));
			v175 = and_r(v92, v174);
			v176 = orr_r(v91, v175);
			v177 = bic_r(v92, v176);
			v178 = any(&v177);
			if v178 {
				v181 = add_r(v45, splat(40u32 as u32));
				v182 = (!3u32);
				v184 = cat_w(and_r(v181, splat(v182 as u32)), R([vdupq_n_u32(0); 1]));
				v187 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v177, v181), 1);
				v191 = lo::<1, 2>(add64(v184, mul64(sx64(v187), splat64((4i64 as i64) as u64))));
				v192 = mul_r(splat(4u32 as u32), v37);
				v193 = add_r(v191, v192);
				v195 = add64(splat64(a0 as u64), cat_w(v193, R([vdupq_n_u32(0); 1])));
				v196 = (cx.fp as u64 + 3808);
				v197 = (((v196 as u64)) as *const u32).read_unaligned();
				v198 = (((v33 as u64)) as *const u32).read_unaligned();
				{ let i = words1(v193); stj_u32(v177, add_r(splat(v197 as u32), bsl_r(v177, { let w0 = words1(v50); let w1 = words1(splat(v198 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v202 = add_r(v45, splat(48u32 as u32));
				v204 = cat_w(and_r(v202, splat(v182 as u32)), R([vdupq_n_u32(0); 1]));
				v207 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v177, v202), 1);
				v212 = add_r((lo::<1, 2>(add64(v204, mul64(sx64(v207), splat64((4i64 as i64) as u64))))), v192);
				v214 = add64(splat64(a0 as u64), cat_w(v212, R([vdupq_n_u32(0); 1])));
				v216 = add_r(splat(v30 as u32), mul_r(splat(8u32 as u32), v50));
				v219 = ld_u64((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v177, v216), 1);
				v221 = lo::<1, 2>(shr64(v219, (32u64 as u32) % 64));
				{ let i = words1(v212); stj_u32(v177, and_r(v221, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `semi_change_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1452f28466fc027b(cx: Cx) {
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
	i209ee53e525c4092(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14b0f1b8764a64ee(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	'b5: {
		v0 = k;
		v4 = (l64(a0)[first(&v0)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = (l64(a2)[first(&v0)] as u64);
		v10 = eq64(a2, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = orr_r(v7, v11);
		v13 = any(&v12);
		if v13 {
			v15 = fla(cx.fp as u64 + 3072, 4);
			v16 = fla(cx.fp as u64 + 3328, 4);
			v17 = i456b4ef908a9156d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, a0, a1, v15, v16);
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = lda_u64(a0, v19);
				v27 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 3072)) as *const u32).add(8 * r))));
				v28 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 3328)) as *const u32).add(8 * r))));
				v29 = ia85f46acbeb33220(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v19, v26, v27, v28, a2);
				v30 = bsl_r(v19, v29, v17);
				v24 = v30;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = i5dddd7ddc304ae1d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v4, a1, v8);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

