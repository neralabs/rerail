//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_ranks_items_inner`, called.
pub(super) unsafe fn ie9cc096e587d17b0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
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
								v150 = id4df6ee07ebbfdfa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `member_kills_n`, called.
pub(super) unsafe fn ie9cddeb60a0e0146(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i219cdbd088e2bff7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = icc6477d0af03c93d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `wv_xwalk`, called.
pub(super) unsafe fn iea0d9792a67c2df7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v28: i32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v332: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v366: R<2>;
	let mut v367: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v376: bool;
	let mut v438: R<4>;
	let mut v440: R<4>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v465: R<2>;
	let mut v466: R<4>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v476: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v391: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v399: R<2>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: u64;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v205: R<4>;
	let mut v209: R<4>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v522: R<4>;
	let mut v526: R<4>;
	let mut v589: R<4>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v411: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v221: bool;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v537: bool;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v435: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v607: bool;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v245: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v564: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v612: R<2>;
	let mut v613: bool;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v628: R<2>;
	let mut v677: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: bool;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v692: bool;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v699: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v652: R<2>;
	let mut v707: R<4>;
	let mut v708: u64;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v716: R<4>;
	let mut v720: R<4>;
	let mut v728: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v742: bool;
	let mut v734: R<2>;
	let mut v735: bool;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v674: R<2>;
	let mut v754: R<4>;
	let mut v755: R<4>;
	let mut v756: u64;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v872: bool;
	let mut v764: R<4>;
	let mut v768: R<4>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v772: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: bool;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v779: bool;
	let mut v893: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v784: R<2>;
	let mut v785: R<4>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v906: R<2>;
	let mut v802: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: bool;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v911: R<2>;
	let mut v913: R<2>;
	let mut v916: R<2>;
	let mut v813: R<4>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v817: R<2>;
	let mut v820: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: bool;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v921: R<2>;
	let mut v923: R<2>;
	let mut v926: R<2>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v830: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: bool;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v835: R<2>;
	let mut v837: R<2>;
	let mut v840: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: bool;
	let mut v948: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v862: R<2>;
	'b5: {
		v3 = k;
		v12 = 0u32;
		v28 = 0i32;
		v32 = (l64(a0)[first(&v3)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3)] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v51 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v95 = ie953ac538a852a99(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v71, v96, v97, v51);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = ie857cef84cd4a410(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v12 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v120);
							v147 = and_r(v136, ceq_r(v144, splat(4294967295u32 as u32)));
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b31: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v156, a0, v144);
										v164 = v161;
										break 'b31;
									} else {
										v164 = splat(v12 as u32);
										break 'b31;
									}
								}
								'b43: {
									v165 = bsl_r(v157, splat(0u32 as u32), v164);
									v166 = lda_u64(v43, v151);
									v167 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v166, v97, v51);
									v168 = lda_u64(v45, v151);
									v170 = lda_u32(add64(v168, v64), v151);
									v173 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v174 = v173;
									v175 = and_r(v151, v174);
									v176 = any(&v175);
									if v176 {
										v178 = lda_u64(v80, v175);
										v179 = lda_u64(v80, v175);
										v180 = lda_u32(v83, v175);
										v182 = lda_u32(add64(v179, splat64(324u64 as u64)), v175);
										v189 = lda_u32(add64(v178, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v182, v180), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v175);
										v192 = bsl_r(v175, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v189.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v173);
										v195 = v192;
										break 'b43;
									} else {
										v195 = v173;
										break 'b43;
									}
								}
								'b56: {
									v196 = fla(cx.fp as u64 + 12288, 368);
									v197 = fla(cx.fp as u64 + 24064, 368);
									v198 = (l64(a0)[first(&v151)] as u64);
									v200 = eq64(a0, splat64(v198 as u64));
									v201 = bic_r(v151, v200);
									v202 = any(&v201);
									if v202 {
										ifeaabd2696311032(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, a0, a1, v51, v95);
										v205 = fla(cx.fp as u64 + 71680, 368);
										cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v151, 368);
										break 'b56;
									} else {
										if591bf01b5c3752d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v198, a1, v51, v95);
										v209 = fla(cx.fp as u64 + 71680, 368);
										cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v151, 368);
										break 'b56;
									}
								}
								cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v151, 368);
								ied16c6fc4a84c810(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, a0, v196, v51, v167);
								v214 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v196);
								(v216, v217, v218, v219, v220) = (v151, v214, v150, splat(0u32 as u32), v149);
								'l62: loop {
									'b77: {
										v221 = any(&v216);
										if v221 {
											v230 = cne_r(v217, splat(4294967295u32 as u32));
											v231 = and_r(v216, v230);
											v232 = any(&v231);
											if v232 {
												'b94: {
													v235 = and_r(v231, v155);
													v236 = any(&v235);
													if v236 {
														'b102: {
															v239 = cge_r(v217, v165);
															v240 = v239;
															v241 = bic_r(v235, v240);
															v242 = any(&v241);
															if v242 {
																v252 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v241, a0, v144, v217);
																v254 = bsl_r(v241, ceq_r(v252, R([vdupq_n_u32(0); 2])), v239);
																v257 = v254;
																break 'b102;
															} else {
																v257 = v239;
																break 'b102;
															}
														}
														v258 = bsl_r(v235, v257, v136);
														v245 = v258;
														break 'b94;
													} else {
														v245 = v136;
														break 'b94;
													}
												}
												'b113: {
													v246 = v245;
													v247 = and_r(v231, v246);
													v248 = bic_r(v231, v247);
													v249 = bic_r(v248, v218);
													v250 = any(&v249);
													if v250 {
														v260 = i7e0963757f7050f1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v249, a0, a1, v51, v95, v217);
														v262 = ceq_r(v260, R([vdupq_n_u32(0); 2]));
														v263 = and_r(v249, v262);
														v264 = orr_r(v247, v263);
														v265 = bic_r(v249, v264);
														v266 = bic_r(v265, v218);
														v267 = any(&v266);
														if v267 {
															'b129: {
																v276 = cne_r(v167, splat(4294967295u32 as u32));
																v277 = v276;
																v278 = and_r(v266, v277);
																v279 = any(&v278);
																if v279 {
																	v282 = lda_u64(v43, v278);
																	v283 = ic77f00944d4862ce(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v278, a0, v282, v97, v51, v167, v95, v217, v195);
																	v285 = bsl_r(v278, ceq_r(v283, R([vdupq_n_u32(0); 2])), v276);
																	v288 = v285;
																	break 'b129;
																} else {
																	v288 = v276;
																	break 'b129;
																}
															}
															v289 = v288;
															v290 = and_r(v266, v289);
															v291 = orr_r(v264, v290);
															v292 = bic_r(v266, v291);
															v293 = bic_r(v292, v218);
															v294 = any(&v293);
															if v294 {
																v296 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v293, a0, a1, v217, splat((1i64 as i32) as u32), a3, a4, v219);
																v297 = bsl_r(v293, v296, v219);
																if a2 {
																	v300 = bsl_r(v293, v296, v220);
																	v301 = orr_r(v218, v293);
																	(v270, v271, v272) = (v301, v297, v300);
																	break 'b113;
																} else {
																	(v270, v271, v272) = (v218, v297, v220);
																	break 'b113;
																}
															} else {
																(v270, v271, v272) = (v218, v219, v220);
																break 'b113;
															}
														} else {
															(v270, v271, v272) = (v218, v219, v220);
															break 'b113;
														}
													} else {
														(v270, v271, v272) = (v218, v219, v220);
														break 'b113;
													}
												}
												v273 = bic_r(v231, v270);
												v274 = any(&v273);
												if v274 {
													v304 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v273, v196);
													v305 = bsl_r(v273, v304, v217);
													(v216, v217, v218, v219, v220) = (v273, v305, v270, v271, v272);
													continue 'l62;
												} else {
													(v223, v224, v225) = (v270, v271, v272);
													break 'b77;
												}
											} else {
												(v223, v224, v225) = (v218, v219, v220);
												break 'b77;
											}
										} else {
											(v223, v224, v225) = (v218, v219, v220);
											break 'b77;
										}
									}
									v226 = bic_r(v151, v223);
									v227 = any(&v226);
									if v227 {
										'b105: {
											v309 = cne_r(v167, splat(4294967295u32 as u32));
											v310 = and_r(v226, v309);
											v311 = bic_r(v226, v309);
											v312 = any(&v310);
											if v312 {
												v315 = ie857cef84cd4a410(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v310, a0, a1, v167, a2, a3, a4, v224);
												v318 = v315;
												break 'b105;
											} else {
												v318 = splat(v12 as u32);
												break 'b105;
											}
										}
										v320 = bsl_r(v226, bsl_r(v311, v224, v318), v225);
										v321 = orr_r(v223, v226);
										(v105, v106, v107) = (v321, v320, v224);
										break 'b10;
									} else {
										(v105, v106, v107) = (v223, v225, v224);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v323 = lda_u64(v43, v108);
						v324 = add64(a0, splat64(208u64 as u64));
						v325 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v108, v323, v324, v51);
						v327 = cne_r(v325, splat(4294967295u32 as u32));
						v328 = and_r(v108, v327);
						v329 = any(&v328);
						if v329 {
							v332 = fla(cx.fp as u64 + 36864, 48);
							cpy(at((cx.fp as u64 + 36864), iota(0), 48), l64(v324), &v328, 48);
							v334 = fla(cx.fp as u64 + 36872, 48);
							v335 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
							v340 = lda_u32(add64(v335, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v325)), R([vdupq_n_u32(0); 2]))), v328);
							v341 = i09fcc11a5b441ed2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v328, v324, v325);
							v343 = cge_r(v340, v341);
							v344 = and_r(v328, v343);
							v345 = bsl_r(v344, splat(0u32 as u32), v106);
							v346 = orr_r(v105, v344);
							v347 = bic_r(v328, v346);
							v348 = any(&v347);
							if v348 {
								v357 = fla(cx.fp as u64 + 42496, 48);
								cpy(at((cx.fp as u64 + 42496), iota(0), 48), l64(v324), &v347, 48);
								v359 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
								v360 = fla(cx.fp as u64 + 42520, 48);
								v361 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
								v366 = lda_u32(add64(v359, mul64(cat_w(add_r(v361, v325), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v347);
								v367 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v347, a0, v366);
								(v370, v371, v372, v373, v374, v375) = (v347, v340, v346, splat(v28 as u32), v107, v345);
								'l28: loop {
									'b40: {
										v376 = any(&v370);
										if v376 {
											v386 = clt_r(v371, v341);
											v387 = and_r(v370, v386);
											v388 = any(&v387);
											if v388 {
												'b51: {
													v391 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v387, a0);
													v393 = ne64(v391, splat64(0u64 as u64));
													v394 = and_r(v387, v393);
													v395 = any(&v394);
													if v395 {
														{ let a = l64(add64(v391, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v394); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b51;
													} else {
														break 'b51;
													}
												}
												'b65: {
													v402 = i140027fdb6449570(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v387, a0, a1, v367, v371);
													v404 = ceq_r(v402, R([vdupq_n_u32(0); 2]));
													v405 = and_r(v387, v404);
													v406 = bic_r(v387, v405);
													v407 = bic_r(v406, v372);
													v408 = any(&v407);
													if v408 {
														v411 = lda_u64(add64(v367, splat64(600u64 as u64)), v407);
														v417 = lda_u32(add64(v367, add64(v411, cat_w(mul_r(splat(4u32 as u32), v371), R([vdupq_n_u32(0); 2])))), v407);
														v418 = bsl_r(v407, v417, v373);
														v419 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v407, a0, a1, v371, v418, a3, a4, v374);
														v420 = bsl_r(v407, v419, v374);
														if a2 {
															v430 = bsl_r(v407, v419, v375);
															v431 = orr_r(v372, v407);
															(v423, v424, v425, v426) = (v431, v418, v420, v430);
															break 'b65;
														} else {
															(v423, v424, v425, v426) = (v372, v418, v420, v375);
															break 'b65;
														}
													} else {
														(v423, v424, v425, v426) = (v372, v373, v374, v375);
														break 'b65;
													}
												}
												v427 = bic_r(v387, v423);
												v428 = any(&v427);
												if v428 {
													v435 = bsl_r(v427, add_r(v371, splat(1u32 as u32)), v371);
													(v370, v371, v372, v373, v374, v375) = (v427, v435, v423, v424, v425, v426);
													continue 'l28;
												} else {
													(v378, v379, v380) = (v423, v425, v426);
													break 'b40;
												}
											} else {
												(v378, v379, v380) = (v372, v374, v375);
												break 'b40;
											}
										} else {
											(v378, v379, v380) = (v372, v374, v375);
											break 'b40;
										}
									}
									v381 = bic_r(v347, v378);
									v382 = bsl_r(v381, v379, v380);
									v383 = orr_r(v378, v381);
									(v351, v352, v353) = (v383, v382, v379);
									break 'b25;
								}
							} else {
								(v351, v352, v353) = (v346, v345, v107);
								break 'b25;
							}
						} else {
							(v351, v352, v353) = (v105, v106, v107);
							break 'b25;
						}
					}
					v354 = bic_r(v108, v351);
					v355 = any(&v354);
					if v355 {
						v438 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), l64(v324), &v354, 48);
						v440 = fla(cx.fp as u64 + 36896, 48);
						v441 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
						v442 = cle_r(v441, splat(1u32 as u32));
						v443 = v442;
						v444 = bic_r(v354, v443);
						v445 = fla(cx.fp as u64 + 36900, 48);
						v446 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
						v450 = ceq_r(orr_r(v442, ceq_r(v446, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v451 = and_r(v354, v450);
						v452 = bsl_r(v451, splat(0u32 as u32), v352);
						v453 = orr_r(v351, v451);
						v454 = bic_r(v354, v453);
						v455 = any(&v454);
						if v455 {
							'b48: {
								v458 = lda_u64(v43, v454);
								v459 = mul_r(splat(8u32 as u32), v51);
								v465 = lda_u32(add64(v458, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v459, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v454);
								v466 = lda_u64(v43, v454);
								v472 = lda_u32(add64(v466, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v459, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v454);
								v473 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0, v465);
								v474 = lda_u64(v45, v454);
								v476 = lda_u32(add64(v474, v64), v454);
								v480 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v476.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v481 = bic_r(v454, v480);
								v483 = bsl_r(v481, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v484 = if429e4d9153f9b46(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0);
								v485 = v483;
								v486 = i5967fccdd1435f2c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v324, v485, v484);
								v487 = sub_r(R([vdupq_n_u32(0); 2]), v485);
								v488 = i5967fccdd1435f2c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v324, v487, v484);
								v490 = ceq_r(v472, splat(4294967295u32 as u32));
								v491 = and_r(v454, v490);
								v492 = any(&v491);
								if v492 {
									v495 = ceq_r(v465, splat(4294967295u32 as u32));
									v498 = orr_r(v495, ceq_r(v488, R([vdupq_n_u32(0); 2])));
									v499 = and_r(v491, v498);
									v500 = bsl_r(v499, splat(0u32 as u32), v452);
									v501 = orr_r(v453, v499);
									v502 = bic_r(v491, v501);
									v503 = any(&v502);
									if v503 {
										'b59: {
											v512 = fla(cx.fp as u64 + 12544, 368);
											v513 = fla(cx.fp as u64 + 24320, 368);
											v514 = (l64(a0)[first(&v502)] as u64);
											v516 = eq64(a0, splat64(v514 as u64));
											v517 = bic_r(v502, v516);
											v518 = any(&v517);
											if v518 {
												i16def05f881e01d2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, a0, v465);
												v522 = fla(cx.fp as u64 + 54784, 368);
												cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v502, 368);
												break 'b59;
											} else {
												i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, v514, v465);
												v526 = fla(cx.fp as u64 + 54784, 368);
												cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v502, 368);
												break 'b59;
											}
										}
										cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v502, 368);
										v530 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, v512);
										(v532, v533, v534, v535, v536) = (v502, v530, v501, v353, v500);
										'l66: loop {
											'b80: {
												v537 = any(&v532);
												if v537 {
													v547 = cne_r(v533, splat(4294967295u32 as u32));
													v548 = and_r(v532, v547);
													v549 = any(&v548);
													if v549 {
														'b97: {
															v552 = i7e0963757f7050f1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v548, a0, a1, v51, v465, v533);
															v553 = ceq_r(v552, R([vdupq_n_u32(0); 2]));
															v554 = v553;
															v555 = bic_r(v548, v554);
															v556 = any(&v555);
															if v556 {
																v559 = i3839afa5399b81d9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v555, a0, a1, v51, v533, (-1i64 as i32));
																v561 = bsl_r(v555, ceq_r(v559, R([vdupq_n_u32(0); 2])), v553);
																v564 = v561;
																break 'b97;
															} else {
																v564 = v553;
																break 'b97;
															}
														}
														'b116: {
															v565 = v564;
															v566 = and_r(v548, v565);
															v567 = bic_r(v548, v566);
															v568 = bic_r(v567, v534);
															v569 = any(&v568);
															if v569 {
																v571 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v568, a0, a1, v533, v487, a3, a4, v535);
																v572 = bsl_r(v568, v571, v535);
																if a2 {
																	v581 = bsl_r(v568, v571, v536);
																	v582 = orr_r(v534, v568);
																	(v575, v576, v577) = (v582, v572, v581);
																	break 'b116;
																} else {
																	(v575, v576, v577) = (v534, v572, v536);
																	break 'b116;
																}
															} else {
																(v575, v576, v577) = (v534, v535, v536);
																break 'b116;
															}
														}
														v578 = bic_r(v548, v575);
														v579 = any(&v578);
														if v579 {
															v585 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v578, v512);
															v586 = bsl_r(v578, v585, v533);
															(v532, v533, v534, v535, v536) = (v578, v586, v575, v576, v577);
															continue 'l66;
														} else {
															(v539, v540, v541) = (v575, v576, v577);
															break 'b80;
														}
													} else {
														(v539, v540, v541) = (v534, v535, v536);
														break 'b80;
													}
												} else {
													(v539, v540, v541) = (v534, v535, v536);
													break 'b80;
												}
											}
											v542 = bic_r(v502, v539);
											v543 = bsl_r(v542, v540, v541);
											v544 = orr_r(v539, v542);
											(v506, v507, v508) = (v544, v540, v543);
											break 'b48;
										}
									} else {
										(v506, v507, v508) = (v501, v353, v500);
										break 'b48;
									}
								} else {
									(v506, v507, v508) = (v453, v353, v452);
									break 'b48;
								}
							}
							v509 = bic_r(v454, v506);
							v510 = any(&v509);
							if v510 {
								'b67: {
									v589 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v509, a0);
									v590 = v486;
									v591 = and_r(v509, v590);
									v592 = bic_r(v509, v590);
									v593 = any(&v591);
									if v593 {
										v596 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v591, a0, v472);
										v599 = v596;
										break 'b67;
									} else {
										v599 = splat(v12 as u32);
										break 'b67;
									}
								}
								v600 = bsl_r(v592, v473, v599);
								(v602, v603, v604, v605, v606) = (v509, v473, v506, v507, v508);
								'l74: loop {
									'b91: {
										v607 = any(&v602);
										if v607 {
											v616 = clt_r(v603, v600);
											v617 = and_r(v602, v616);
											v618 = any(&v617);
											if v618 {
												'b108: {
													v622 = ne64(v589, splat64(0u64 as u64));
													v623 = and_r(v617, v622);
													v624 = any(&v623);
													if v624 {
														{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v623); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b126: {
													v631 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v617, a0, v472, v603);
													v632 = ceq_r(v631, R([vdupq_n_u32(0); 2]));
													v633 = v632;
													v634 = bic_r(v617, v633);
													v635 = any(&v634);
													if v635 {
														v637 = i7e0963757f7050f1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v634, a0, a1, v51, v472, v603);
														v639 = bsl_r(v634, ceq_r(v637, R([vdupq_n_u32(0); 2])), v632);
														v642 = v639;
														break 'b126;
													} else {
														v642 = v632;
														break 'b126;
													}
												}
												'b137: {
													v643 = v642;
													v644 = bic_r(v617, v643);
													v645 = any(&v644);
													if v645 {
														v647 = i3839afa5399b81d9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v644, a0, a1, v51, v603, (1i64 as i32));
														v649 = bsl_r(v644, ceq_r(v647, R([vdupq_n_u32(0); 2])), v642);
														v652 = v649;
														break 'b137;
													} else {
														v652 = v642;
														break 'b137;
													}
												}
												'b151: {
													v653 = v652;
													v654 = and_r(v617, v653);
													v655 = bic_r(v617, v654);
													v656 = bic_r(v655, v604);
													v657 = any(&v656);
													if v657 {
														v659 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v656, a0, a1, v603, v485, a3, a4, v605);
														v660 = bsl_r(v656, v659, v605);
														if a2 {
															v669 = bsl_r(v656, v659, v606);
															v670 = orr_r(v604, v656);
															(v663, v664, v665) = (v670, v660, v669);
															break 'b151;
														} else {
															(v663, v664, v665) = (v604, v660, v606);
															break 'b151;
														}
													} else {
														(v663, v664, v665) = (v604, v605, v606);
														break 'b151;
													}
												}
												v666 = bic_r(v617, v663);
												v667 = any(&v666);
												if v667 {
													v674 = bsl_r(v666, add_r(v603, splat(1u32 as u32)), v603);
													(v602, v603, v604, v605, v606) = (v666, v674, v663, v664, v665);
													continue 'l74;
												} else {
													(v609, v610, v611) = (v663, v664, v665);
													break 'b91;
												}
											} else {
												(v609, v610, v611) = (v604, v605, v606);
												break 'b91;
											}
										} else {
											(v609, v610, v611) = (v604, v605, v606);
											break 'b91;
										}
									}
									v612 = bic_r(v509, v609);
									v613 = any(&v612);
									if v613 {
										v677 = ceq_r(v465, splat(4294967295u32 as u32));
										v680 = orr_r(v677, ceq_r(v488, R([vdupq_n_u32(0); 2])));
										v681 = and_r(v612, v680);
										v682 = bsl_r(v681, v610, v611);
										v683 = orr_r(v609, v681);
										v684 = bic_r(v612, v683);
										v685 = any(&v684);
										if v685 {
											(v690, v691) = (v684, v472);
											'l119: loop {
												'b134: {
													v692 = any(&v690);
													if v692 {
														v699 = cne_r(v691, splat(4294967295u32 as u32));
														v702 = and_r(v699, cne_r(v691, v465));
														v703 = and_r(v690, v702);
														v704 = any(&v703);
														if v704 {
															'b146: {
																v707 = fla(cx.fp as u64 + 13056, 80);
																v708 = (l64(a0)[first(&v703)] as u64);
																v710 = eq64(a0, splat64(v708 as u64));
																v711 = bic_r(v703, v710);
																v712 = any(&v711);
																if v712 {
																	iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, a0, v691);
																	v716 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v703, 80);
																	break 'b146;
																} else {
																	ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, v708, v691);
																	v720 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v703, 80);
																	break 'b146;
																}
															}
															v724 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v725 = bsl_r(v703, v724, v691);
															v726 = bic_r(v703, v683);
															(v690, v691) = (v726, v725);
															continue 'l119;
														} else {
															break 'b134;
														}
													} else {
														break 'b134;
													}
												}
												'b148: {
													v695 = ceq_r(v691, v465);
													v696 = and_r(v684, v695);
													v697 = any(&v696);
													if v697 {
														v728 = bsl_r(v696, v472, v691);
														(v737, v738, v739, v740, v741) = (v696, v728, v683, v610, v682);
														'l147: loop {
															'b160: {
																v742 = any(&v737);
																if v742 {
																	v749 = cne_r(v738, v465);
																	v750 = and_r(v737, v749);
																	v751 = any(&v750);
																	if v751 {
																		'b166: {
																			v754 = fla(cx.fp as u64 + 13056, 80);
																			v755 = fla(cx.fp as u64 + 15616, 80);
																			v756 = (l64(a0)[first(&v750)] as u64);
																			v758 = eq64(a0, splat64(v756 as u64));
																			v759 = bic_r(v750, v758);
																			v760 = any(&v759);
																			if v760 {
																				iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, a0, v738);
																				v764 = fla(cx.fp as u64 + 45568, 80);
																				cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v750, 80);
																				break 'b166;
																			} else {
																				ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, v756, v738);
																				v768 = fla(cx.fp as u64 + 45568, 80);
																				cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v750, 80);
																				break 'b166;
																			}
																		}
																		cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v750, 80);
																		v772 = ie9cddeb60a0e0146(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, v754);
																		(v774, v775, v776, v777, v778) = (v750, splat(0u32 as u32), v739, v740, v741);
																		'l170: loop {
																			'b178: {
																				v779 = any(&v774);
																				if v779 {
																					v790 = clt_r(v775, v772);
																					v791 = and_r(v774, v790);
																					v792 = any(&v791);
																					if v792 {
																						'b184: {
																							v796 = ne64(v589, splat64(0u64 as u64));
																							v797 = and_r(v791, v796);
																							v798 = any(&v797);
																							if v798 {
																								{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v797); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v805 = i6528bee2b7c37c04(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v791, a0, v754, v775);
																							v806 = ceq_r(v805, splat(4294967295u32 as u32));
																							v808 = orr_r(v806, cge_r(v805, v473));
																							v809 = v808;
																							v810 = bic_r(v791, v809);
																							v811 = any(&v810);
																							if v811 {
																								v813 = fla(cx.fp as u64 + 13108, 80);
																								v814 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																								v815 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v810, a0, v814, v805);
																								v817 = bsl_r(v810, ceq_r(v815, R([vdupq_n_u32(0); 2])), v808);
																								v820 = v817;
																								break 'b190;
																							} else {
																								v820 = v808;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v821 = v820;
																							v822 = bic_r(v791, v821);
																							v823 = any(&v822);
																							if v823 {
																								v825 = i7e0963757f7050f1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v822, a0, a1, v51, v465, v805);
																								v827 = bsl_r(v822, ceq_r(v825, R([vdupq_n_u32(0); 2])), v820);
																								v830 = v827;
																								break 'b196;
																							} else {
																								v830 = v820;
																								break 'b196;
																							}
																						}
																						'b204: {
																							v831 = v830;
																							v832 = bic_r(v791, v831);
																							v833 = any(&v832);
																							if v833 {
																								v835 = i3839afa5399b81d9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v832, a0, a1, v51, v805, (-1i64 as i32));
																								v837 = bsl_r(v832, ceq_r(v835, R([vdupq_n_u32(0); 2])), v830);
																								v840 = v837;
																								break 'b204;
																							} else {
																								v840 = v830;
																								break 'b204;
																							}
																						}
																						'b211: {
																							v841 = v840;
																							v842 = and_r(v791, v841);
																							v843 = bic_r(v791, v842);
																							v844 = bic_r(v843, v776);
																							v845 = any(&v844);
																							if v845 {
																								v847 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v844, a0, a1, v805, v487, a3, a4, v777);
																								v848 = bsl_r(v844, v847, v777);
																								if a2 {
																									v857 = bsl_r(v844, v847, v778);
																									v858 = orr_r(v776, v844);
																									(v851, v852, v853) = (v858, v848, v857);
																									break 'b211;
																								} else {
																									(v851, v852, v853) = (v776, v848, v778);
																									break 'b211;
																								}
																							} else {
																								(v851, v852, v853) = (v776, v777, v778);
																								break 'b211;
																							}
																						}
																						v854 = bic_r(v791, v851);
																						v855 = any(&v854);
																						if v855 {
																							v862 = bsl_r(v854, add_r(v775, splat(1u32 as u32)), v775);
																							(v774, v775, v776, v777, v778) = (v854, v862, v851, v852, v853);
																							continue 'l170;
																						} else {
																							(v781, v782, v783) = (v851, v852, v853);
																							break 'b178;
																						}
																					} else {
																						(v781, v782, v783) = (v776, v777, v778);
																						break 'b178;
																					}
																				} else {
																					(v781, v782, v783) = (v776, v777, v778);
																					break 'b178;
																				}
																			}
																			v784 = bic_r(v750, v781);
																			v785 = fla(cx.fp as u64 + 13108, 80);
																			v786 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																			v787 = bsl_r(v784, v786, v738);
																			(v737, v738, v739, v740, v741) = (v784, v787, v781, v782, v783);
																			continue 'l147;
																		}
																	} else {
																		break 'b160;
																	}
																} else {
																	break 'b160;
																}
															}
															v744 = bic_r(v696, v739);
															v745 = bsl_r(v744, v740, v741);
															v746 = orr_r(v739, v744);
															(v731, v732, v733) = (v746, v740, v745);
															break 'b148;
														}
													} else {
														(v731, v732, v733) = (v683, v610, v682);
														break 'b148;
													}
												}
												v734 = bic_r(v684, v731);
												v735 = any(&v734);
												if v735 {
													(v867, v868, v869, v870, v871) = (v734, splat(0u32 as u32), v731, v732, v733);
													'l161: loop {
														'b169: {
															v872 = any(&v867);
															if v872 {
																v881 = clt_r(v868, v473);
																v882 = and_r(v867, v881);
																v883 = any(&v882);
																if v883 {
																	'b175: {
																		v887 = ne64(v589, splat64(0u64 as u64));
																		v888 = and_r(v882, v887);
																		v889 = any(&v888);
																		if v889 {
																			{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v888); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b175;
																		} else {
																			break 'b175;
																		}
																	}
																	'b183: {
																		v896 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v882, a0, v465, v868);
																		v897 = ceq_r(v896, R([vdupq_n_u32(0); 2]));
																		v898 = v897;
																		v899 = bic_r(v882, v898);
																		v900 = any(&v899);
																		if v900 {
																			v902 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v899, a0, v472, v868);
																			v903 = bsl_r(v899, v902, v897);
																			v906 = v903;
																			break 'b183;
																		} else {
																			v906 = v897;
																			break 'b183;
																		}
																	}
																	'b189: {
																		v907 = v906;
																		v908 = bic_r(v882, v907);
																		v909 = any(&v908);
																		if v909 {
																			v911 = i7e0963757f7050f1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v908, a0, a1, v51, v465, v868);
																			v913 = bsl_r(v908, ceq_r(v911, R([vdupq_n_u32(0); 2])), v906);
																			v916 = v913;
																			break 'b189;
																		} else {
																			v916 = v906;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v917 = v916;
																		v918 = bic_r(v882, v917);
																		v919 = any(&v918);
																		if v919 {
																			v921 = i3839afa5399b81d9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v918, a0, a1, v51, v868, (-1i64 as i32));
																			v923 = bsl_r(v918, ceq_r(v921, R([vdupq_n_u32(0); 2])), v916);
																			v926 = v923;
																			break 'b195;
																		} else {
																			v926 = v916;
																			break 'b195;
																		}
																	}
																	'b203: {
																		v927 = v926;
																		v928 = and_r(v882, v927);
																		v929 = bic_r(v882, v928);
																		v930 = bic_r(v929, v869);
																		v931 = any(&v930);
																		if v931 {
																			v933 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v930, a0, a1, v868, v487, a3, a4, v870);
																			v934 = bsl_r(v930, v933, v870);
																			if a2 {
																				v943 = bsl_r(v930, v933, v871);
																				v944 = orr_r(v869, v930);
																				(v937, v938, v939) = (v944, v934, v943);
																				break 'b203;
																			} else {
																				(v937, v938, v939) = (v869, v934, v871);
																				break 'b203;
																			}
																		} else {
																			(v937, v938, v939) = (v869, v870, v871);
																			break 'b203;
																		}
																	}
																	v940 = bic_r(v882, v937);
																	v941 = any(&v940);
																	if v941 {
																		v948 = bsl_r(v940, add_r(v868, splat(1u32 as u32)), v868);
																		(v867, v868, v869, v870, v871) = (v940, v948, v937, v938, v939);
																		continue 'l161;
																	} else {
																		(v874, v875, v876) = (v937, v938, v939);
																		break 'b169;
																	}
																} else {
																	(v874, v875, v876) = (v869, v870, v871);
																	break 'b169;
																}
															} else {
																(v874, v875, v876) = (v869, v870, v871);
																break 'b169;
															}
														}
														v877 = bic_r(v734, v874);
														v878 = bsl_r(v877, v875, v876);
														v60 = v878;
														break 'b5;
													}
												} else {
													v60 = v733;
													break 'b5;
												}
											}
										} else {
											v60 = v682;
											break 'b5;
										}
									} else {
										v60 = v611;
										break 'b5;
									}
								}
							} else {
								v60 = v508;
								break 'b5;
							}
						} else {
							v60 = v452;
							break 'b5;
						}
					} else {
						v60 = v352;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = i5c300372f7c3cb64(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `consolidate_segments_items_inner`, called.
pub(super) unsafe fn iea1b40c82ce8cbd1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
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
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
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
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i18c7ca05088ed380(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		id75ce741561b0578(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_stats_items_n`, called.
pub(super) unsafe fn iea305b1957fa6e1d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 216);
		v9 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, a1, a2, true);
		v11 = fla(cx.fp as u64 + 55296, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v14 = fla(cx.fp as u64 + 21248, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7636, 216);
		v19 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v20 = fla(cx.fp as u64 + 23296, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 38400, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 38400, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 35328, 64);
		cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v39 = ld_u64(((cx.fp as u64 + 35328)) as *const u8, iota(0), 64);
		v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
		v43 = cne_r(v41, splat(0u32 as u32));
		v44 = bic_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			'b9: {
				v47 = fla(cx.fp as u64 + 25600, 288);
				v48 = (l64(v8)[first(&v44)] as u64);
				v50 = eq64(v8, splat64(v48 as u64));
				v51 = bic_r(v44, v50);
				v53 = splat(if ((v36 == v36)) { u32::MAX } else { 0 });
				v54 = bic_r(v44, v53);
				v55 = orr_r(v51, v54);
				v56 = any(&v55);
				if v56 {
					i73f047181c8b16e8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v44, v8, splat64(v36 as u64));
					v62 = fla(cx.fp as u64 + 60416, 288);
					cpy(at((cx.fp as u64 + 25600), iota(0), 288), at((cx.fp as u64 + 60416), iota(0), 288), &v44, 288);
					break 'b9;
				} else {
					i24d625fa75795bec(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v44, v48, v36);
					v66 = fla(cx.fp as u64 + 60416, 288);
					cpy(at((cx.fp as u64 + 25600), iota(0), 288), at((cx.fp as u64 + 60416), iota(0), 288), &v44, 288);
					break 'b9;
				}
			}
			v69 = fla(cx.fp as u64 + 35328, 288);
			cpy(at((cx.fp as u64 + 35328), iota(0), 288), at((cx.fp as u64 + 25600), iota(0), 288), &v44, 288);
			v71 = fla(cx.fp as u64 + 35340, 288);
			v72 = ld_u32(((cx.fp as u64 + 35340)) as *const u8, iota(0), 288);
			v73 = fla(cx.fp as u64 + 35352, 288);
			v74 = ld_u32(((cx.fp as u64 + 35352)) as *const u8, iota(0), 288);
			v75 = mul_r(v72, v74);
			v76 = fla(cx.fp as u64 + 35344, 288);
			v77 = ld_u32(((cx.fp as u64 + 35344)) as *const u8, iota(0), 288);
			v78 = fla(cx.fp as u64 + 35356, 288);
			v79 = ld_u32(((cx.fp as u64 + 35356)) as *const u8, iota(0), 288);
			v81 = add_r(v75, mul_r(v77, v79));
			v82 = fla(cx.fp as u64 + 35348, 288);
			v83 = ld_u32(((cx.fp as u64 + 35348)) as *const u8, iota(0), 288);
			v84 = fla(cx.fp as u64 + 35360, 288);
			v85 = ld_u32(((cx.fp as u64 + 35360)) as *const u8, iota(0), 288);
			v88 = bsl_r(v44, add_r(v81, mul_r(v83, v85)), splat(0u32 as u32));
			v59 = v88;
			break 'b8;
		} else {
			v59 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v59;
}

/// `plan_order_patterns_inner`, called.
pub(super) unsafe fn iea328c7f613460d7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v18: R<2>;
	let mut v48: u32;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v93: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u32;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v189: R<2>;
	let mut v195: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v197: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v220: R<2>;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v259: bool;
	let mut v241: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v261: R<2>;
	let mut v269: R<2>;
	let mut v275: R<2>;
	let mut v281: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v306: R<2>;
	let mut v313: bool;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v315: R<2>;
	let mut v404: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v349: u32;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v400: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: u64;
	let mut v362: R<4>;
	let mut v364: R<2>;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v386: R<2>;
	let mut v377: u32;
	v18 = k;
	v48 = 0u32;
	v64 = (l64(a3)[first(&v18)] as u64);
	v66 = eq64(a3, splat64(v64 as u64));
	v67 = bic_r(v18, v66);
	v68 = any(&v67);
	if v68 {
		v70 = (cx.fp as u64 + 7936);
		v71 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v73 = (cx.fp as u64 + 42496);
		{ let f = [(v73 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v71 as u64) as *mut u8, 176); }
		{ let f = [(v71 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v70 as u64) as *mut u8, 176); }
		v76 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, a27);
		v78 = ceq_r(v76, splat(4294967295u32 as u32));
		v79 = and_r(v18, v78);
		v80 = bic_r(v18, v79);
		v81 = any(&v80);
		if v81 {
			'b7: {
				v85 = (words2(v76)[first(&v80)] as u32);
				v86 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v80, a5, a3, v85);
				v88 = lda_u32(add64(a3, splat64(12u64 as u64)), v80);
				v93 = bsl_w(v80, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v76, v88), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v99 = mul64(cat_w(mul_r(v76, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v101 = bsl_w(v80, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v80, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v86), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v80);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v80);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v80, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v80, v132);
			v134 = orr_r(v79, v133);
			v135 = bic_r(v80, v134);
			v136 = any(&v135);
			if v136 {
				v139 = lda_u32(add64(v93, splat64(44u64 as u64)), v135);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v70, v139);
				v142 = lda_u32(add64(v93, splat64(52u64 as u64)), v135);
				v143 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v70, v142);
				v145 = lda_u32(add64(v93, splat64(48u64 as u64)), v135);
				v146 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v70, v145);
				v148 = lda_u32(add64(v140, splat64(484u64 as u64)), v135);
				v150 = lda_u32(add64(v140, splat64(480u64 as u64)), v135);
				(v153, v154) = (v135, splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v155 = any(&v153);
						if v155 {
							v170 = clt_r(v154, v150);
							v171 = and_r(v153, v170);
							v172 = any(&v171);
							if v172 {
								v176 = add_r(v148, mul_r(splat(8u32 as u32), v154));
								sta_u32(add64(v140, cat_w(v176, R([vdupq_n_u32(0); 2]))), v171, splat(0u32 as u32));
								sta_u32(add64(v140, cat_w(add_r(v176, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v171, splat(0u32 as u32));
								v184 = bic_r(v171, v134);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v154, splat(1u32 as u32)), v154);
									(v153, v154) = (v184, v189);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
					v157 = add64(v140, splat64(476u64 as u64));
					v159 = lda_u32(add64(v140, splat64(448u64 as u64)), v135);
					v160 = (l64(v140)[first(&v135)] as u64);
					v161 = (words2(v159)[first(&v135)] as u32);
					v162 = ib171b242c20e8e4a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v160, v161);
					sta_u32(v157, v135, splat(v162 as u32));
					v164 = add64(v140, splat64(496u64 as u64));
					v165 = lda_u32(v164, v135);
					v166 = add64(v140, splat64(452u64 as u64));
					v167 = lda_u32(v166, v135);
					(v192, v193, v194) = (v135, splat(0u32 as u32), v165);
					'l18: loop {
						'b23: {
							v195 = any(&v192);
							if v195 {
								v200 = clt_r(v193, v167);
								v201 = and_r(v192, v200);
								v202 = any(&v201);
								if v202 {
									'b28: {
										v210 = lda_u32(add64(v143, cat_w(add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v193)), splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v201);
										v212 = ceq_r(v210, splat(0u32 as u32));
										v213 = and_r(v201, v212);
										v214 = bic_r(v201, v213);
										v215 = bic_r(v214, v134);
										v216 = any(&v215);
										if v216 {
											v220 = lda_u32(add64(v140, splat64(488u64 as u64)), v215);
											v225 = lda_u32(add64(v140, cat_w(add_r(v220, mul_r(splat(4u32 as u32), v193)), R([vdupq_n_u32(0); 2]))), v215);
											v229 = lda_u32(add64(v140, cat_w(add_r(v225, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v215);
											v231 = cgt_r(v229, v194);
											v232 = and_r(v215, v231);
											v233 = bsl_r(v232, v229, v194);
											v236 = v233;
											break 'b28;
										} else {
											v236 = v194;
											break 'b28;
										}
									}
									v237 = bic_r(v201, v134);
									v238 = any(&v237);
									if v238 {
										v241 = bsl_r(v237, add_r(v193, splat(1u32 as u32)), v193);
										(v192, v193, v194) = (v237, v241, v236);
										continue 'l18;
									} else {
										v197 = v236;
										break 'b23;
									}
								} else {
									v197 = v194;
									break 'b23;
								}
							} else {
								v197 = v194;
								break 'b23;
							}
						}
						if v136 {
							sta_u32(v164, v135, v197);
							v245 = lda_u32(v166, v135);
							v247 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v245));
							v248 = lda_u32(v166, v135);
							v250 = add_r(v247, mul_r(splat(4u32 as u32), v248));
							v252 = lda_u32(add64(v146, splat64(320u64 as u64)), v135);
							(v255, v256, v257, v258) = (v135, splat(0u32 as u32), splat(v48 as u32), splat(0u32 as u32));
							'l29: loop {
								'b36: {
									v259 = any(&v255);
									if v259 {
										v264 = clt_r(v256, v252);
										v265 = and_r(v255, v264);
										v266 = any(&v265);
										if v266 {
											'b42: {
												v269 = mul_r(splat(8u32 as u32), v256);
												v275 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v269, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v265);
												v281 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v269, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v265);
												v287 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v269, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v265);
												v289 = cne_r(v281, splat(4294967295u32 as u32));
												v290 = and_r(v265, v289);
												v291 = bic_r(v265, v289);
												v293 = bsl_r(v291, v287, bsl_r(v290, v281, v257));
												v294 = ceq_r(v275, splat(0u32 as u32));
												v297 = orr_r(v294, ceq_r(v293, splat(4294967295u32 as u32)));
												v298 = and_r(v265, v297);
												v299 = bic_r(v265, v298);
												v300 = bic_r(v299, v134);
												v301 = any(&v300);
												if v301 {
													(v310, v311, v312) = (v300, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
													'l41: loop {
														'b49: {
															v313 = any(&v310);
															if v313 {
																v317 = clt_r(v311, v150);
																v320 = and_r(v317, ceq_r(v312, R([vdupq_n_u32(0); 2])));
																v321 = and_r(v310, v320);
																v322 = any(&v321);
																if v322 {
																	'b56: {
																		v326 = add_r(v148, mul_r(splat(8u32 as u32), v311));
																		v329 = lda_u32(add64(v140, cat_w(v326, R([vdupq_n_u32(0); 2]))), v321);
																		v331 = cne_r(v329, v275);
																		v332 = and_r(v321, v331);
																		v333 = bic_r(v321, v332);
																		v334 = bic_r(v333, v134);
																		v335 = any(&v334);
																		if v335 {
																			'b60: {
																				v341 = lda_u32(add64(v140, cat_w(add_r(v326, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v334);
																				v342 = R(core::array::from_fn(|r| vshlq_u32(v341.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
																				if v335 {
																					(v349, v350, v351) = (0u32, splat(0u32 as u32), splat64(0u64 as u64));
																					'l59: loop {
																						v355 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v342.0[r], vdupq_n_s32(-(((v349 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																						v356 = and_r(v334, v355);
																						v357 = (v349 as u64);
																						v362 = bsl_w(v356, orr_r(v351, shlv64(splat64(v357 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v350), R([vdupq_n_u32(0); 2]))), splat(63)))), v351);
																						v364 = bsl_r(v356, add_r(v350, splat(1u32 as u32)), v350);
																						if v335 {
																							v377 = v349.wrapping_add(1u32);
																							if v335 {
																								if ((v377 < 16u32)) {
																									(v349, v350, v351) = (v377, v364, v362);
																									continue 'l59;
																								} else {
																									(v366, v367) = (v362, v364);
																									break 'b60;
																								}
																							} else {
																								(v366, v367) = (v362, v364);
																								break 'b60;
																							}
																						} else {
																							(v366, v367) = (v362, v364);
																							break 'b60;
																						}
																					}
																				} else {
																					(v366, v367) = (splat64(0u64 as u64), splat(0u32 as u32));
																					break 'b60;
																				}
																			}
																			v368 = (words2(v293)[first(&v334)] as u32);
																			v369 = (l64(v366)[first(&v334)] as u64);
																			v370 = (words2(v367)[first(&v334)] as u32);
																			v371 = i431e4a3d8b933a21(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v334, v70, v368, v369, v370);
																			v373 = bsl_r(v334, ceq_r(v371, R([vdupq_n_u32(0); 2])), v312);
																			v345 = v373;
																			break 'b56;
																		} else {
																			v345 = v312;
																			break 'b56;
																		}
																	}
																	v346 = bic_r(v321, v134);
																	v347 = any(&v346);
																	if v347 {
																		v386 = bsl_r(v346, add_r(v311, splat(1u32 as u32)), v311);
																		(v310, v311, v312) = (v346, v386, v345);
																		continue 'l41;
																	} else {
																		v315 = v345;
																		break 'b49;
																	}
																} else {
																	v315 = v312;
																	break 'b49;
																}
															} else {
																v315 = v312;
																break 'b49;
															}
														}
														if v301 {
															v389 = v315;
															v390 = and_r(v300, v389);
															v391 = any(&v390);
															if v391 {
																sta_u32(add64(v143, cat_w(add_r(v250, mul_r(splat(4u32 as u32), v258)), R([vdupq_n_u32(0); 2]))), v390, v275);
																v400 = bsl_r(v390, add_r(v258, splat(1u32 as u32)), v258);
																v306 = v400;
																break 'b42;
															} else {
																v306 = v258;
																break 'b42;
															}
														} else {
															v306 = v258;
															break 'b42;
														}
													}
												} else {
													v306 = v258;
													break 'b42;
												}
											}
											v307 = bic_r(v265, v134);
											v308 = any(&v307);
											if v308 {
												v404 = bsl_r(v307, add_r(v256, splat(1u32 as u32)), v256);
												(v255, v256, v257, v258) = (v307, v404, v293, v306);
												continue 'l29;
											} else {
												v261 = v306;
												break 'b36;
											}
										} else {
											v261 = v258;
											break 'b36;
										}
									} else {
										v261 = v258;
										break 'b36;
									}
								}
								if v136 {
									sta_u32(add64(v143, splat64(324u64 as u64)), v135, v261);
									return ;
								} else {
									return ;
								}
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
		i6fd96412ca62dabf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, a0, a1, a2, v64, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `enc_cost`, called.
pub(super) unsafe fn iea6277fa7dac87cf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: bool) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	'b5: {
		v3 = k;
		v10 = (l64(a0)[first(&v3)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v3, v12);
		v14 = (l64(a1)[first(&v3)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = lda_u32(a0, v3);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = bic_r(v3, v23);
				v26 = lda_u64(add64(a0, splat64(48u64 as u64)), v24);
				v28 = lda_u64(add64(a0, splat64(56u64 as u64)), v24);
				v32 = add64(bsl_w(v24, mul64(splat64(8u64 as u64), add64(v26, v28)), splat64(0u64 as u64)), splat64(128u64 as u64));
				if a2 {
					v38 = lda_u32(a1, v3);
					v40 = ceq_r(v38, splat(0u32 as u32));
					v41 = bic_r(v3, v40);
					v43 = lda_u64(add64(a1, splat64(48u64 as u64)), v41);
					v45 = lda_u64(add64(a1, splat64(56u64 as u64)), v41);
					v49 = add64(bsl_w(v41, mul64(splat64(8u64 as u64), add64(v43, v45)), splat64(0u64 as u64)), splat64(128u64 as u64));
					v52 = v49;
					break 'b6;
				} else {
					v52 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v53 = add64(v32, v52);
			v36 = v53;
			break 'b5;
		} else {
			v34 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v10, v14, a2);
			v36 = splat64(v34 as u64);
			break 'b5;
		}
	}
	return v36;
}

/// `consolidate_places_items_inner`, called.
pub(super) unsafe fn iea677ce445e4f3d7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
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
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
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
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i5e3e60bed4717039(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3f370342642fdd31(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_head_scan_items`'s chunk of every lane.
pub(super) unsafe fn iea73a9f76b7e743e(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i4f3e7b10c9a28a0a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

