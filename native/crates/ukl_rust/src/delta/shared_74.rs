//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe fn iecbcddca0ff7b630(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = if8131b52555c6f5e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_walk`, called.
pub(super) unsafe fn ied0b9be5f0b73e69(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v57: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: u64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v178: i64;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v276: i64;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v314: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v374: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v347: i64;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: R<4>;
	let mut v409: i64;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v600: i64;
	let mut v601: R<4>;
	let mut v602: i64;
	let mut v604: i64;
	let mut v605: R<4>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v613: bool;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v460: bool;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v473: i64;
	let mut v474: R<4>;
	let mut v475: i64;
	let mut v477: i64;
	let mut v478: R<4>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v583: i64;
	let mut v584: R<4>;
	let mut v585: i64;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v643: i64;
	let mut v644: R<4>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v519: i64;
	let mut v520: R<4>;
	let mut v521: i64;
	let mut v523: i64;
	let mut v524: R<4>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v532: bool;
	let mut v661: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v544: u32;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v562: i64;
	let mut v563: R<4>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v580: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v53 = i548ce8d8241b6813(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if v53 {
			v55 = i6d2bda586598a1f8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i56fd61b9d6aaf369(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v11);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v94, a0, v79);
								v103 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i8aa7ea35888eb386(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v112, a0, a2, v79);
									v117 = bsl_r(v112, v116, v79);
									(v78, v79, v80, v81) = (v112, v117, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v121 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v122 = orr_r(v67, v89);
							(v125, v126) = (v122, v121);
							break 'b19;
						} else {
							(v125, v126) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v127 = bic_r(v86, v125);
					v128 = any(&v127);
					if v128 {
						'b24: {
							v130 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v127, a0, v85, 29u32);
							v132 = cne_r(v130, splat(4294967295u32 as u32));
							v133 = and_r(v127, v132);
							v134 = any(&v133);
							if v134 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(v85)[last(&v133)] as u32));
								v138 = bsl_r(v133, splat(6u32 as u32), v126);
								v139 = orr_r(v125, v133);
								(v142, v143) = (v139, v138);
								break 'b24;
							} else {
								(v142, v143) = (v125, v126);
								break 'b24;
							}
						}
						v144 = bic_r(v127, v142);
						v145 = any(&v144);
						if v145 {
							'b29: {
								v147 = i267278803e6458b2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v144, a0, a2, 28u32);
								v149 = cne_r(v147, splat(4294967295u32 as u32));
								v150 = and_r(v144, v149);
								v151 = any(&v150);
								if v151 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v155 = bsl_r(v150, splat(7u32 as u32), v143);
									v156 = orr_r(v142, v150);
									(v159, v160) = (v156, v155);
									break 'b29;
								} else {
									(v159, v160) = (v142, v143);
									break 'b29;
								}
							}
							v161 = bic_r(v144, v159);
							v162 = any(&v161);
							if v162 {
								v164 = (cx.fp as u64).wrapping_add(1792);
								v165 = ie8426316093c9222(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v161, a0, v85, v164, a3);
								v167 = cne_r(v165, splat(4294967295u32 as u32));
								v168 = and_r(v161, v167);
								v169 = bsl_r(v168, v165, v160);
								v170 = orr_r(v159, v168);
								v171 = bic_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b36: {
										v175 = a0.wrapping_add(176u64);
										v176 = (((v175 as u64)) as *const i64).read_unaligned();
										v177 = (a2 as i64);
										v178 = (((v164 as u64)) as *const i64).read_unaligned();
										id9267f57bbb9cfde(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a1, 0u32, splat64(v176 as u64), splat64(v177 as u64), splat64(v178 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v180 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a0, v85, 30u32);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v171, v182);
										v184 = any(&v183);
										if v184 {
											v187 = i8cd8f6d4ca32da05(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v183, a0, a1, a2, (-1i64 as i32), v180, a3);
											v189 = cne_r(v187, splat(4294967295u32 as u32));
											v190 = and_r(v183, v189);
											v191 = bsl_r(v190, v187, v169);
											v192 = orr_r(v170, v190);
											(v195, v196) = (v192, v191);
											break 'b36;
										} else {
											(v195, v196) = (v170, v169);
											break 'b36;
										}
									}
									v197 = bic_r(v171, v195);
									v198 = any(&v197);
									if v198 {
										v200 = i267278803e6458b2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v197, a0, a2, 27u32);
										v202 = ceq_r(v200, splat(4294967295u32 as u32));
										v203 = and_r(v197, v202);
										v204 = bsl_r(v203, splat(4294967295u32 as u32), v196);
										v205 = orr_r(v195, v203);
										v206 = bic_r(v197, v205);
										v207 = any(&v206);
										if v207 {
											'b43: {
												v210 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v206, a0, v200);
												v213 = cne_r(and_r(v210, splat(65535u32 as u32)), splat(23u32 as u32));
												v214 = and_r(v206, v213);
												v215 = any(&v214);
												if v215 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(v200)[last(&v214)] as u32));
													v219 = bsl_r(v214, splat(8u32 as u32), v204);
													v220 = orr_r(v205, v214);
													(v223, v224) = (v220, v219);
													break 'b43;
												} else {
													(v223, v224) = (v205, v204);
													break 'b43;
												}
											}
											v225 = bic_r(v206, v223);
											v226 = any(&v225);
											if v226 {
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = (((v71 as u64)) as *const u64).read_unaligned();
												v230 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v225, v228, v73, v229, v200);
												(v233, v234, v235, v236, v237) = (v225, v230, v223, splat((0i64 as i32) as u32), v224);
												'l46: loop {
													'b51: {
														v238 = any(&v233);
														if v238 {
															v246 = cne_r(v234, splat(4294967295u32 as u32));
															v247 = and_r(v233, v246);
															v248 = any(&v247);
															if v248 {
																'b56: {
																	v251 = i39171da231cefe6e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v247, a0, v234);
																	v253 = ceq_r(v251, R([vdupq_n_u32(0); 2]));
																	v254 = and_r(v247, v253);
																	v255 = bic_r(v247, v254);
																	v256 = bic_r(v255, v235);
																	v257 = any(&v256);
																	if v257 {
																		'b57: {
																			v260 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v256, a0, v234);
																			v261 = and_r(v260, splat(65535u32 as u32));
																			v263 = ceq_r(v261, splat(25u32 as u32));
																			v264 = and_r(v256, v263);
																			v265 = bic_r(v256, v263);
																			v266 = any(&v264);
																			if v266 {
																				v276 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v277 = ib555a942d56982b8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v264, a0, a1, a2, v236, v276, v234, a3);
																				v279 = cne_r(v277, splat(4294967295u32 as u32));
																				v280 = and_r(v264, v279);
																				v281 = bsl_r(v280, v277, v237);
																				v282 = orr_r(v235, v280);
																				(v285, v286) = (v281, v282);
																				break 'b57;
																			} else {
																				(v285, v286) = (v237, v235);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v287 = any(&v265);
																			if v287 {
																				'b67: {
																					v290 = ceq_r(v261, splat(26u32 as u32));
																					v291 = and_r(v265, v290);
																					v292 = bic_r(v265, v290);
																					v293 = any(&v291);
																					if v293 {
																						'b68: {
																							v305 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v291, a0, v234, 33u32);
																							v307 = ceq_r(v305, splat(4294967295u32 as u32));
																							v308 = and_r(v291, v307);
																							v309 = any(&v308);
																							if v309 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v308)] as u32));
																								v317 = bsl_r(v308, splat(9u32 as u32), v285);
																								v318 = orr_r(v286, v308);
																								(v321, v322) = (v318, v317);
																								break 'b68;
																							} else {
																								(v321, v322) = (v286, v285);
																								break 'b68;
																							}
																						}
																						v323 = bic_r(v291, v254);
																						v324 = bic_r(v323, v321);
																						v325 = any(&v324);
																						if v325 {
																							'b80: {
																								v327 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v324, a0, v305);
																								v330 = cne_r(and_r(v327, splat(65535u32 as u32)), splat(25u32 as u32));
																								v331 = and_r(v324, v330);
																								v332 = any(&v331);
																								if v332 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v305)[last(&v331)] as u32));
																									v336 = bsl_r(v331, splat(10u32 as u32), v322);
																									v337 = orr_r(v321, v331);
																									(v340, v341) = (v337, v336);
																									break 'b80;
																								} else {
																									(v340, v341) = (v321, v322);
																									break 'b80;
																								}
																							}
																							v342 = bic_r(v324, v254);
																							v343 = bic_r(v342, v340);
																							v344 = any(&v343);
																							if v344 {
																								v347 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v348 = ib555a942d56982b8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v343, a0, a1, a2, v236, v347, v305, a3);
																								v350 = cne_r(v348, splat(4294967295u32 as u32));
																								v351 = and_r(v343, v350);
																								v352 = bsl_r(v351, v348, v341);
																								v353 = orr_r(v340, v351);
																								(v312, v313) = (v352, v353);
																								break 'b67;
																							} else {
																								(v312, v313) = (v341, v340);
																								break 'b67;
																							}
																						} else {
																							(v312, v313) = (v322, v321);
																							break 'b67;
																						}
																					} else {
																						(v312, v313) = (v285, v286);
																						break 'b67;
																					}
																				}
																				v314 = any(&v292);
																				if v314 {
																					'b79: {
																						v357 = ceq_r(v261, splat(27u32 as u32));
																						v358 = and_r(v292, v357);
																						v359 = bic_r(v292, v357);
																						v360 = any(&v358);
																						if v360 {
																							'b81: {
																								v363 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v358, a0, v234, 35u32);
																								v365 = ceq_r(v363, splat(4294967295u32 as u32));
																								v366 = and_r(v358, v365);
																								v367 = any(&v366);
																								if v367 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v366)] as u32));
																									v377 = bsl_r(v366, splat(11u32 as u32), v312);
																									v378 = orr_r(v313, v366);
																									(v381, v382) = (v378, v377);
																									break 'b81;
																								} else {
																									(v381, v382) = (v313, v312);
																									break 'b81;
																								}
																							}
																							v383 = bic_r(v358, v254);
																							v384 = bic_r(v383, v381);
																							v385 = any(&v384);
																							if v385 {
																								'b90: {
																									v387 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v384, a0, v234, 36u32);
																									v389 = ceq_r(v387, splat(4294967295u32 as u32));
																									v390 = bic_r(v384, v389);
																									v391 = any(&v390);
																									if v391 {
																										v394 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v390, a0, v387);
																										v396 = bsl_r(v390, and_r(v394, splat(65535u32 as u32)), splat(0u32 as u32));
																										v399 = v396;
																										break 'b90;
																									} else {
																										v399 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v400 = ceq_r(v399, splat(31u32 as u32));
																									v402 = orr_r(v400, ceq_r(v399, splat(32u32 as u32)));
																									v403 = v402;
																									v404 = and_r(v384, v403);
																									v405 = any(&v404);
																									if v405 {
																										v407 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v404, a0, v363);
																										v409 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v411 = bsl_r(v404, eq64(v407, splat64(v409 as u64)), v402);
																										v414 = v411;
																										break 'b93;
																									} else {
																										v414 = v402;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v415 = v414;
																									v416 = and_r(v384, v415);
																									v417 = any(&v416);
																									if v417 {
																										'b99: {
																											v419 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v416, a0, v234, 34u32);
																											v421 = ceq_r(v419, splat(4294967295u32 as u32));
																											v422 = and_r(v416, v421);
																											v423 = any(&v422);
																											if v423 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v422)] as u32));
																												v435 = bsl_r(v422, splat(12u32 as u32), v382);
																												v436 = orr_r(v381, v422);
																												(v439, v440) = (v436, v435);
																												break 'b99;
																											} else {
																												(v439, v440) = (v381, v382);
																												break 'b99;
																											}
																										}
																										v441 = bic_r(v416, v254);
																										v442 = bic_r(v441, v439);
																										v443 = any(&v442);
																										if v443 {
																											'b111: {
																												v445 = v400;
																												v446 = and_r(v442, v445);
																												v447 = bic_r(v442, v445);
																												v448 = any(&v446);
																												if v448 {
																													'b114: {
																														v451 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v446, a0, v387, 39u32);
																														v453 = ceq_r(v451, splat(4294967295u32 as u32));
																														v454 = and_r(v446, v453);
																														v455 = any(&v454);
																														if v455 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v454)] as u32));
																															v463 = bsl_r(v454, splat(16u32 as u32), v440);
																															v464 = orr_r(v439, v454);
																															(v467, v468) = (v464, v463);
																															break 'b114;
																														} else {
																															(v467, v468) = (v439, v440);
																															break 'b114;
																														}
																													}
																													v469 = bic_r(v446, v254);
																													v470 = bic_r(v469, v467);
																													v471 = any(&v470);
																													if v471 {
																														v473 = (((v175 as u64)) as *const i64).read_unaligned();
																														v474 = sx64(v236);
																														v475 = ((-1i64 as i32) as i64);
																														v477 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v478 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v451);
																														ia2316f296939f2f9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a1, 1u32, v473, v177, v474, v475, v477, v478);
																														v480 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v387, 30u32);
																														v482 = cne_r(v480, splat(4294967295u32 as u32));
																														v483 = and_r(v470, v482);
																														v484 = any(&v483);
																														if v484 {
																															v487 = ibb430979a07e3b1a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v483, a0, a1, a2, v236, v480, a3);
																															v489 = cne_r(v487, splat(4294967295u32 as u32));
																															v490 = and_r(v483, v489);
																															v491 = bsl_r(v490, v487, v468);
																															v492 = orr_r(v467, v490);
																															(v458, v459) = (v491, v492);
																															break 'b111;
																														} else {
																															(v458, v459) = (v468, v467);
																															break 'b111;
																														}
																													} else {
																														(v458, v459) = (v468, v467);
																														break 'b111;
																													}
																												} else {
																													(v458, v459) = (v440, v439);
																													break 'b111;
																												}
																											}
																											'b123: {
																												v460 = any(&v447);
																												if v460 {
																													'b127: {
																														v495 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v447, a0, v387, 35u32);
																														v497 = ceq_r(v495, splat(4294967295u32 as u32));
																														v498 = and_r(v447, v497);
																														v499 = any(&v498);
																														if v499 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v498)] as u32));
																															v509 = bsl_r(v498, splat(17u32 as u32), v458);
																															v510 = orr_r(v459, v498);
																															(v513, v514) = (v510, v509);
																															break 'b127;
																														} else {
																															(v513, v514) = (v459, v458);
																															break 'b127;
																														}
																													}
																													v515 = bic_r(v447, v254);
																													v516 = bic_r(v515, v513);
																													v517 = any(&v516);
																													if v517 {
																														v519 = (((v175 as u64)) as *const i64).read_unaligned();
																														v520 = sx64(v236);
																														v521 = ((-1i64 as i32) as i64);
																														v523 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v524 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a0, v495);
																														ia2316f296939f2f9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a1, 1u32, v519, v177, v520, v521, v523, v524);
																														(v528, v529, v530, v531) = (v516, splat(0u32 as u32), v514, v513);
																														'l135: loop {
																															v532 = any(&v528);
																															if v532 {
																																v535 = clt_r(v529, splat(2u32 as u32));
																																v536 = and_r(v528, v535);
																																v537 = any(&v536);
																																if v537 {
																																	'b144: {
																																		v541 = ceq_r(v529, splat(0u32 as u32));
																																		v542 = bic_r(v536, v541);
																																		v544 = (words2(bsl_r(v542, splat(36u32 as u32), splat(34u32 as u32)))[first(&v536) & 7] as u32);
																																		v545 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v536, a0, v387, v544);
																																		v547 = ceq_r(v545, splat(4294967295u32 as u32));
																																		v548 = and_r(v536, v547);
																																		v549 = any(&v548);
																																		if v549 {
																																			(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v548)] as u32));
																																			v553 = bsl_r(v548, splat(18u32 as u32), v530);
																																			v554 = orr_r(v531, v548);
																																			(v557, v558) = (v554, v553);
																																			break 'b144;
																																		} else {
																																			(v557, v558) = (v531, v530);
																																			break 'b144;
																																		}
																																	}
																																	'b147: {
																																		v559 = bic_r(v536, v557);
																																		v560 = any(&v559);
																																		if v560 {
																																			v562 = (((v175 as u64)) as *const i64).read_unaligned();
																																			v563 = cat_w(v529, R([vdupq_n_u32(0); 2]));
																																			ic6b7d10986fec2be(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a1, 2u32, v562, v177, v520, v521, v563, cat_w(v545, R([vdupq_n_u32(0); 2])));
																																			v566 = i5157047f752da76b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a0, a1, v545, a3);
																																			v568 = cne_r(v566, splat(4294967295u32 as u32));
																																			v569 = and_r(v559, v568);
																																			v570 = bsl_r(v569, v566, v558);
																																			v571 = orr_r(v557, v569);
																																			(v574, v575) = (v571, v570);
																																			break 'b147;
																																		} else {
																																			(v574, v575) = (v557, v558);
																																			break 'b147;
																																		}
																																	}
																																	v576 = bic_r(v536, v574);
																																	v577 = any(&v576);
																																	if v577 {
																																		v580 = bsl_r(v576, add_r(v529, splat(1u32 as u32)), v529);
																																		(v528, v529, v530, v531) = (v576, v580, v575, v574);
																																		continue 'l135;
																																	} else {
																																		(v502, v503) = (v574, v575);
																																		break 'b123;
																																	}
																																} else {
																																	(v502, v503) = (v531, v530);
																																	break 'b123;
																																}
																															} else {
																																(v502, v503) = (v531, v530);
																																break 'b123;
																															}
																														}
																													} else {
																														(v502, v503) = (v513, v514);
																														break 'b123;
																													}
																												} else {
																													(v502, v503) = (v459, v458);
																													break 'b123;
																												}
																											}
																											v504 = bic_r(v442, v254);
																											v505 = bic_r(v504, v502);
																											v506 = any(&v505);
																											if v506 {
																												v583 = (((v175 as u64)) as *const i64).read_unaligned();
																												v584 = sx64(v236);
																												v585 = ((-1i64 as i32) as i64);
																												ia2316f296939f2f9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a1, 2u32, v583, v177, v584, v585, v585, cat_w(v419, R([vdupq_n_u32(0); 2])));
																												v588 = i5157047f752da76b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a0, a1, v419, a3);
																												v590 = cne_r(v588, splat(4294967295u32 as u32));
																												v591 = and_r(v505, v590);
																												v592 = bsl_r(v591, v588, v503);
																												v593 = orr_r(v502, v591);
																												v594 = bic_r(v505, v593);
																												v596 = bsl_r(v594, add_r(v236, splat((1i64 as i32) as u32)), v236);
																												v597 = orr_r(v254, v594);
																												(v426, v427, v428, v429) = (v597, v593, v596, v592);
																												break 'b98;
																											} else {
																												(v426, v427, v428, v429) = (v254, v502, v236, v503);
																												break 'b98;
																											}
																										} else {
																											(v426, v427, v428, v429) = (v254, v439, v236, v440);
																											break 'b98;
																										}
																									} else {
																										(v426, v427, v428, v429) = (v254, v381, v236, v382);
																										break 'b98;
																									}
																								}
																								v430 = bic_r(v384, v426);
																								v431 = bic_r(v430, v427);
																								v432 = any(&v431);
																								if v432 {
																									v600 = (((v175 as u64)) as *const i64).read_unaligned();
																									v601 = sx64(v428);
																									v602 = ((-1i64 as i32) as i64);
																									v604 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v605 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a0, v363);
																									ia2316f296939f2f9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a1, 1u32, v600, v177, v601, v602, v604, v605);
																									(v609, v610, v611, v612) = (v431, splat(0u32 as u32), v429, v427);
																									'l104: loop {
																										v613 = any(&v609);
																										if v613 {
																											v616 = clt_r(v610, splat(2u32 as u32));
																											v617 = and_r(v609, v616);
																											v618 = any(&v617);
																											if v618 {
																												'b124: {
																													v622 = ceq_r(v610, splat(0u32 as u32));
																													v623 = bic_r(v617, v622);
																													v625 = (words2(bsl_r(v623, splat(36u32 as u32), splat(34u32 as u32)))[first(&v617) & 7] as u32);
																													v626 = i7b6e6df0c13bd588(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v617, a0, v234, v625);
																													v628 = ceq_r(v626, splat(4294967295u32 as u32));
																													v629 = and_r(v617, v628);
																													v630 = any(&v629);
																													if v630 {
																														(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v629)] as u32));
																														v634 = bsl_r(v629, splat(12u32 as u32), v611);
																														v635 = orr_r(v612, v629);
																														(v638, v639) = (v635, v634);
																														break 'b124;
																													} else {
																														(v638, v639) = (v612, v611);
																														break 'b124;
																													}
																												}
																												'b134: {
																													v640 = bic_r(v617, v638);
																													v641 = any(&v640);
																													if v641 {
																														v643 = (((v175 as u64)) as *const i64).read_unaligned();
																														v644 = cat_w(v610, R([vdupq_n_u32(0); 2]));
																														ic6b7d10986fec2be(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a1, 2u32, v643, v177, v601, v602, v644, cat_w(v626, R([vdupq_n_u32(0); 2])));
																														v647 = i5157047f752da76b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a0, a1, v626, a3);
																														v649 = cne_r(v647, splat(4294967295u32 as u32));
																														v650 = and_r(v640, v649);
																														v651 = bsl_r(v650, v647, v639);
																														v652 = orr_r(v638, v650);
																														(v655, v656) = (v652, v651);
																														break 'b134;
																													} else {
																														(v655, v656) = (v638, v639);
																														break 'b134;
																													}
																												}
																												v657 = bic_r(v617, v655);
																												v658 = any(&v657);
																												if v658 {
																													v661 = bsl_r(v657, add_r(v610, splat(1u32 as u32)), v610);
																													(v609, v610, v611, v612) = (v657, v661, v656, v655);
																													continue 'l104;
																												} else {
																													(v370, v371, v372, v373) = (v426, v656, v655, v428);
																													break 'b79;
																												}
																											} else {
																												(v370, v371, v372, v373) = (v426, v611, v612, v428);
																												break 'b79;
																											}
																										} else {
																											(v370, v371, v372, v373) = (v426, v611, v612, v428);
																											break 'b79;
																										}
																									}
																								} else {
																									(v370, v371, v372, v373) = (v426, v429, v427, v428);
																									break 'b79;
																								}
																							} else {
																								(v370, v371, v372, v373) = (v254, v382, v381, v236);
																								break 'b79;
																							}
																						} else {
																							(v370, v371, v372, v373) = (v254, v312, v313, v236);
																							break 'b79;
																						}
																					}
																					v374 = any(&v359);
																					if v374 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v359)] as u32));
																						v665 = bsl_r(v359, splat(13u32 as u32), v371);
																						v666 = orr_r(v372, v359);
																						(v296, v297, v298, v299) = (v370, v666, v373, v665);
																						break 'b64;
																					} else {
																						(v296, v297, v298, v299) = (v370, v372, v373, v371);
																						break 'b64;
																					}
																				} else {
																					(v296, v297, v298, v299) = (v254, v313, v236, v312);
																					break 'b64;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v254, v286, v236, v285);
																				break 'b64;
																			}
																		}
																		v300 = bic_r(v256, v296);
																		v301 = bic_r(v300, v297);
																		v303 = bsl_r(v301, add_r(v298, splat((1i64 as i32) as u32)), v298);
																		(v269, v270, v271) = (v297, v303, v299);
																		break 'b56;
																	} else {
																		(v269, v270, v271) = (v235, v236, v237);
																		break 'b56;
																	}
																}
																v272 = bic_r(v247, v269);
																v273 = any(&v272);
																if v273 {
																	v669 = ia17ea73a029a856b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v272, a0, v200, v234);
																	v670 = bsl_r(v272, v669, v234);
																	(v233, v234, v235, v236, v237) = (v272, v670, v269, v270, v271);
																	continue 'l46;
																} else {
																	(v240, v241) = (v269, v271);
																	break 'b51;
																}
															} else {
																(v240, v241) = (v235, v237);
																break 'b51;
															}
														} else {
															(v240, v241) = (v235, v237);
															break 'b51;
														}
													}
													v242 = bic_r(v225, v240);
													v243 = bsl_r(v242, splat(4294967295u32 as u32), v241);
													v61 = v243;
													break 'b3;
												}
											} else {
												v61 = v224;
												break 'b3;
											}
										} else {
											v61 = v204;
											break 'b3;
										}
									} else {
										v61 = v196;
										break 'b3;
									}
								} else {
									v61 = v169;
									break 'b3;
								}
							} else {
								v61 = v160;
								break 'b3;
							}
						} else {
							v61 = v143;
							break 'b3;
						}
					} else {
						v61 = v126;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `state_serves`, called.
pub(super) unsafe fn ied20b6cf3d884edf(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		if ((a3 == 0u32)) {
			v15 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			(v17, v18, v19, v20) = (v2, splat(a1 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v21 = any(&v17);
					if v21 {
						v27 = cne_r(v18, splat(4294967295u32 as u32));
						v28 = and_r(v17, v27);
						v29 = any(&v28);
						if v29 {
							v32 = fla((cx.fp as u64).wrapping_add(6656), 80);
							v33 = fla((cx.fp as u64).wrapping_add(9216), 80);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, a0, v18);
							v35 = fla((cx.fp as u64).wrapping_add(20992), 80);
							cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v28, 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v28, 80);
							v38 = i48b7f7ae5cb0298b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, v32, splat64(a2 as u64), splat(a3 as u32));
							v40 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
							v41 = and_r(v28, v40);
							v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v19);
							v43 = orr_r(v20, v41);
							v44 = bic_r(v28, v43);
							v45 = fla((cx.fp as u64).wrapping_add(6708), 80);
							v46 = ld_u32(((cx.fp as u64).wrapping_add(6708)) as *const u8, iota(0), 80);
							v47 = bsl_r(v44, v46, v18);
							(v17, v18, v19, v20) = (v44, v47, v42, v43);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v23 = bic_r(v2, v20);
				v24 = bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v19);
				v15 = v24;
				break 'b3;
			}
		}
	}
	return v15;
}

/// `wave_seed_seed_items`'s chunk of every lane.
pub(super) unsafe fn ied90df6f8cbb9eb6(cx: Cx) {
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
	i662642198431b34c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_diff`, called.
pub(super) unsafe fn iedb66c7ca983a311(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v36: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	'b3: {
		v2 = k;
		v8 = 0i32;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((v11 != 0u64)) {
			v15 = (((v11.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
			v16 = mul_r(splat(4u32 as u32), a1);
			v21 = ld_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v2, v16), 1);
			v36 = v21;
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7680), 80);
			v24 = fla((cx.fp as u64).wrapping_add(7168), 4);
			v25 = fla((cx.fp as u64).wrapping_add(7424), 1);
			v26 = fla((cx.fp as u64).wrapping_add(10240), 80);
			ic7bd6a0b383620dd(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v2, splat64(a0 as u64), a1, v24, v25);
			v28 = fla((cx.fp as u64).wrapping_add(29696), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29696), &v2, 80);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v2, 80);
			v31 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
			v32 = v31;
			v33 = bic_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v38 = fla((cx.fp as u64).wrapping_add(7744), 80);
					v39 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7744)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v40 = v39;
					v41 = and_r(v33, v40);
					v42 = bic_r(v33, v40);
					v43 = any(&v41);
					if v43 {
						v46 = ld_u64(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 80);
						v47 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
						v48 = fla((cx.fp as u64).wrapping_add(7724), 80);
						v49 = ld_u32(((cx.fp as u64).wrapping_add(7724)) as *const u8, iota(0), 80);
						v50 = sub_r(v47, v49);
						v52 = lda_u64(add64(v46, splat64(600u64 as u64)), v41);
						v58 = lda_u32(add64(v46, add64(v52, cat_w(mul_r(splat(4u32 as u32), v50), R([vdupq_n_u32(0); 2])))), v41);
						v61 = v58;
						break 'b8;
					} else {
						v61 = splat(v8 as u32);
						break 'b8;
					}
				}
				v63 = bsl_r(v33, bsl_r(v42, splat((1i64 as i32) as u32), v61), splat((-1i64 as i32) as u32));
				v36 = v63;
				break 'b3;
			} else {
				v36 = splat((-1i64 as i32) as u32);
				break 'b3;
			}
		}
	}
	return v36;
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn iee809d185b44aca0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `merge_pscan`'s chunk of every lane.
pub(super) unsafe fn iee839e404e3b2b66(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ib174f54207d6cef4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_filter_scan`'s chunk of every lane.
pub(super) unsafe fn ieec3e12eab3f4a3b(cx: Cx) {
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
	i7c456a271fe3e228(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_head_col`, called.
pub(super) unsafe fn ieec7b64a152fe294(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v19: i64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v83: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v96: R<4>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v24 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v25 = a6.wrapping_add(324u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v30 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v26 as u32), a7), splat(0u32 as u32))));
		v33 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v30), 1);
		v35 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v37 = add_r(splat(v35 as u32), mul_r(splat(4u32 as u32), v33));
		v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = add_r(v40, splat(20u32 as u32));
		v44 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v41), 1);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = and_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			v50 = fla((cx.fp as u64).wrapping_add(9472), 288);
			i322871dc8637b567(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v47, a0, a1, a4, a6, a7, a5);
			v52 = fla((cx.fp as u64).wrapping_add(48640), 288);
			cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(48640), &v47, 288);
			v58 = i47258e557e2d96e8(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v47, v50, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v61, v62) = (v47, v58);
			break 'b3;
		} else {
			(v61, v62) = (v14, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v2, v61);
		v64 = any(&v63);
		if v64 {
			v66 = (((v25 as u64)) as *const u32).read_unaligned();
			v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v66 as u32), a7), splat(1u32 as u32))));
			v73 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v63, v70), 1);
			v74 = fla((cx.fp as u64).wrapping_add(18944), 176);
			v75 = fla((cx.fp as u64).wrapping_add(24576), 176);
			i91c0ea4b911f07e5(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v63, a0, a2, v73, a3, v24);
			v77 = fla((cx.fp as u64).wrapping_add(48640), 176);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(48640), &v63, 176);
			cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(24576), &v63, 176);
			v83 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v73), splat(0u32 as u32))));
			v86 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v63, v83), 1);
			v87 = v86;
			v92 = icff3c734d16609c6(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v63, splat64(a1 as u64), v74, v87, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v93 = bsl_w(v63, v92, v62);
			v96 = v93;
			break 'b6;
		} else {
			v96 = v62;
			break 'b6;
		}
	}
	return v96;
}

/// `layer_of`, called.
pub(super) unsafe fn ieedc0d83da0fb700(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v30 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words2(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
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
			{ let i = words2(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = i6520cbf02770c0e5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words2(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words2(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words2(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words2(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words2(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words2(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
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
		{ let i = words2(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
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
		{ let i = words2(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = ifbd28d874d0349d0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words2(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words2(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words2(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_scan`'s chunk of every lane.
pub(super) unsafe fn ief2aa0f0a9dcb74d(cx: Cx) {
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
	ifec60b61b04f8fa9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `intern_made_hash_items`'s chunk of every lane.
pub(super) unsafe fn ief30658f0a14472c(cx: Cx) {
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
	i1deb693b91f917b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranks`'s chunk of every lane.
pub(super) unsafe fn ief84cfbb8df23e2d(cx: Cx) {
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
	i0c2e2d764cf3c230(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_of`, called.
pub(super) unsafe fn ief8ce1b284e38e4f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<2>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v73: u32;
	let mut v84: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: bool;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v97: u64;
	let mut v129: u32;
	v6 = k;
	v18 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v18 as u64) as *mut u8, 176);
	v20 = (cx.fp as u64).wrapping_add(6584);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v22);
	(((v20 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(432u64));
	if a3 {
		'b7: {
			v27 = (cx.fp as u64).wrapping_add(6576);
			v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v29);
			(((v27 as u64)) as *mut u64).write_unaligned(v30);
			v32 = (cx.fp as u64).wrapping_add(6592);
			v33 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v32 as u64)) as *mut u64).write_unaligned(v33.wrapping_add(344u64));
			v36 = (cx.fp as u64).wrapping_add(6608);
			v37 = (((a2 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(v37);
			v39 = (cx.fp as u64).wrapping_add(6612);
			v40 = (((v27 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v40.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v73 = v42;
				break 'b7;
			} else {
				v73 = v44;
				break 'b7;
			}
		}
		(((v39 as u64)) as *mut u32).write_unaligned(v73);
		v75 = (cx.fp as u64).wrapping_add(6600);
		(((v75 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v77 = (cx.fp as u64).wrapping_add(6604);
		(((v77 as u64)) as *mut u32).write_unaligned(0u32);
		v79 = (cx.fp as u64).wrapping_add(19968);
		core::ptr::copy((v18 as u64) as *const u8, (v79 as u64) as *mut u8, 216);
		return ;
	} else {
		'b8: {
			v47 = (cx.fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (cx.fp as u64).wrapping_add(6576);
			(((v49 as u64)) as *mut u64).write_unaligned(0u64);
			v51 = (cx.fp as u64).wrapping_add(6600);
			v52 = (((v47 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v52);
			v54 = (cx.fp as u64).wrapping_add(6604);
			v55 = (cx.fp as u64).wrapping_add(13316);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			(((v54 as u64)) as *mut u32).write_unaligned(v56);
			v58 = (cx.fp as u64).wrapping_add(6608);
			v59 = (cx.fp as u64).wrapping_add(13320);
			v60 = (((v59 as u64)) as *const u32).read_unaligned();
			(((v58 as u64)) as *mut u32).write_unaligned(v60);
			v62 = (cx.fp as u64).wrapping_add(6592);
			v63 = (((v47 as u64)) as *const u32).read_unaligned();
			v64 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v63);
			v65 = (((v47 as u64)) as *const u32).read_unaligned();
			v66 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v65);
			v68 = (((v66.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v68 == 810440018u32)) {
				v84 = 344u32;
				break 'b8;
			} else {
				v84 = 432u32;
				break 'b8;
			}
		}
		(((v62 as u64)) as *mut u64).write_unaligned(v64.wrapping_add(((v84 as u64))));
		v88 = (cx.fp as u64).wrapping_add(6612);
		(((v88 as u64)) as *mut u32).write_unaligned(0u32);
		v90 = (((v47 as u64)) as *const u32).read_unaligned();
		(v92, v93, v94) = (v6, 0u32, v90);
		'l9: loop {
			'b14: {
				v95 = any(&v92);
				if v95 {
					v100 = (((v55 as u64)) as *const u32).read_unaligned();
					v102 = splat(if ((v93 < v100)) { u32::MAX } else { 0 });
					v103 = and_r(v92, v102);
					v104 = any(&v103);
					if v104 {
						v107 = (cx.fp as u64).wrapping_add(14592);
						v108 = (cx.fp as u64).wrapping_add(17152);
						ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v103, a0, splat(v94 as u32));
						v110 = fla((cx.fp as u64).wrapping_add(35840), 80);
						{ let f = at((cx.fp as u64).wrapping_add(35840), iota(0), 80); core::ptr::copy(f[first(&v103) & 7] as *const u8, (v108 as u64) as *mut u8, 80); }
						core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 80);
						v113 = (cx.fp as u64).wrapping_add(14640);
						v114 = (((v113 as u64)) as *const u32).read_unaligned();
						v115 = (cx.fp as u64).wrapping_add(14636);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = v114.wrapping_sub(v116);
						v118 = i29b7045ec04d71fe(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v103, v107);
						v119 = v117.wrapping_add(v118);
						v120 = (((v88 as u64)) as *const u32).read_unaligned();
						(((v88 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(v119));
						v123 = (cx.fp as u64).wrapping_add(14644);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v125 = if any(&v103) { v124 } else { v94 };
						if v104 {
							v129 = if any(&v103) { v93.wrapping_add(1u32) } else { v93 };
							(v92, v93, v94) = (v103, v129, v125);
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
			v97 = (cx.fp as u64).wrapping_add(19968);
			core::ptr::copy((v18 as u64) as *const u8, (v97 as u64) as *mut u8, 216);
			return ;
		}
	}
}

/// `wv_step`, called.
pub(super) unsafe fn iefa72b96f797351a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = v17.wrapping_add(48u32);
	(v24, v25, v26) = (v2, splat(0u32 as u32), splat(v22 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, a2);
				v34 = and_r(v31, clt_r(v25, splat(v21 as u32)));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `ix_entry`, called.
pub(super) unsafe fn iefa9d542df137fc0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `wv_head_key`, called.
pub(super) unsafe fn iefe851a1ceecc6a3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: R<4>;
	let mut v33: u32;
	let mut v34: R<4>;
	let mut v39: R<2>;
	v0 = k;
	v18 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, splat(0u32 as u32));
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(v21, v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, mul64(cat_w(v21, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
				v33 = (words2(v21)[first(&v26) & 7] as u32);
				v34 = ib59b0ba00457585b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, v33);
				sta_u64(v32, v26, v34);
				if v27 {
					v39 = bsl_r(v26, add_r(v21, splat(1u32 as u32)), v21);
					(v20, v21) = (v26, v39);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `consolidate_encplan_inner`, called.
pub(super) unsafe fn if0146984107f3959(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v107 = cne_r(v75, splat(0u32 as u32));
			v108 = and_r(v94, v107);
			v109 = orr_r(v93, v108);
			v110 = bic_r(v94, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (cx.fp as u64).wrapping_add(19968);
				v115 = (cx.fp as u64).wrapping_add(26880);
				ief8ce1b284e38e4f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v61, v64, true);
				v117 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v117 as u64) as *const u8, (v115 as u64) as *mut u8, 216);
				core::ptr::copy((v115 as u64) as *const u8, (v114 as u64) as *mut u8, 216);
				v120 = (cx.fp as u64).wrapping_add(33792);
				v121 = v61.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v122);
				v124 = (cx.fp as u64).wrapping_add(20180);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				v126 = (cx.fp as u64).wrapping_add(35840);
				id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v123, v125);
				v128 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v128 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
				core::ptr::copy((v126 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v131 = (((v121 as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v131);
				v133 = (cx.fp as u64).wrapping_add(38144);
				v135 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v135);
				v137 = (cx.fp as u64).wrapping_add(56832);
				core::ptr::copy((v120 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
				v139 = (((v137 as u64)) as *const u64).read_unaligned();
				v141 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = (cx.fp as u64).wrapping_add(41472);
				i1d4b3a5617a6b065(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v136, v114, v141);
				v144 = (cx.fp as u64).wrapping_add(82944);
				core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 104);
				core::ptr::copy((v142 as u64) as *const u8, (v133 as u64) as *mut u8, 104);
				v147 = (cx.fp as u64).wrapping_add(44800);
				i2dd2d0a27d4593e9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v114, v120, v132, v133);
				v149 = (cx.fp as u64).wrapping_add(89088);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 360);
				i876dcf6ced44b4f9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v147, v132, v72);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_place`'s chunk of every lane.
pub(super) unsafe fn if05e8f1c05fb1f6a(cx: Cx) {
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
	if8d773fdbdc18e09(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

