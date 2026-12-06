//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_map_write_items_inner`, called.
pub(super) unsafe fn ief6c32688ab6d372(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v66 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn ief7eb7a43a492a56(cx: Cx) {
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
	i00df87ff329735b0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe fn iefafb9ac2910f579(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: i64;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v135: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v232: R<4>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v261: R<2>;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v305: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v443: R<2>;
	let mut v444: u32;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v334: u32;
	let mut v338: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v388: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v1343: R<2>;
	let mut v1344: bool;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v1394: R<2>;
	let mut v1396: R<2>;
	let mut v1397: R<2>;
	let mut v1400: R<2>;
	let mut v1401: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v1402: R<2>;
	let mut v1403: bool;
	let mut v505: R<2>;
	let mut v503: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v1448: R<2>;
	let mut v1449: u32;
	let mut v1450: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v1453: bool;
	let mut v512: bool;
	let mut v740: R<4>;
	let mut v741: R<4>;
	let mut v742: R<2>;
	let mut v743: R<4>;
	let mut v745: R<2>;
	let mut v746: R<4>;
	let mut v747: R<2>;
	let mut v748: R<4>;
	let mut v749: R<2>;
	let mut v750: R<4>;
	let mut v751: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: bool;
	let mut v1455: R<2>;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v514: R<2>;
	let mut v757: R<4>;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v1468: R<2>;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1472: R<2>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1475: bool;
	let mut v1458: R<2>;
	let mut v1459: bool;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v593: R<2>;
	let mut v594: u32;
	let mut v595: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v1478: R<4>;
	let mut v1479: R<4>;
	let mut v1480: R<2>;
	let mut v1481: R<2>;
	let mut v1483: R<2>;
	let mut v1485: R<2>;
	let mut v1486: R<2>;
	let mut v1487: R<2>;
	let mut v1488: bool;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1493: R<2>;
	let mut v1576: R<2>;
	let mut v1578: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v547: R<2>;
	let mut v596: bool;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v1497: R<4>;
	let mut v1498: R<2>;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1503: R<2>;
	let mut v1504: R<2>;
	let mut v1505: R<2>;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1515: R<2>;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v1518: R<2>;
	let mut v1494: R<2>;
	let mut v1495: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v548: bool;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v598: R<2>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v1520: R<2>;
	let mut v1521: R<2>;
	let mut v1522: R<2>;
	let mut v1523: R<2>;
	let mut v1524: R<2>;
	let mut v1526: R<2>;
	let mut v1527: R<2>;
	let mut v1528: R<2>;
	let mut v1529: R<2>;
	let mut v1530: R<2>;
	let mut v1531: bool;
	let mut v1567: u32;
	let mut v557: R<2>;
	let mut v615: u64;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v808: R<2>;
	let mut v809: u32;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v1340: u32;
	let mut v1535: R<2>;
	let mut v1551: R<4>;
	let mut v1552: R<4>;
	let mut v1559: R<4>;
	let mut v1560: R<4>;
	let mut v567: R<2>;
	let mut v576: R<2>;
	let mut v569: R<4>;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v558: R<2>;
	let mut v559: u64;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v626: u32;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v815: bool;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v650: R<4>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v831: R<4>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v590: u32;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: bool;
	let mut v666: bool;
	let mut v853: R<4>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v880: R<2>;
	let mut v668: bool;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v868: u32;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v891: R<2>;
	let mut v892: u32;
	let mut v893: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v894: bool;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v915: bool;
	let mut v896: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v970: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v706: R<4>;
	let mut v919: R<2>;
	let mut v922: R<2>;
	let mut v897: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v989: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: bool;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: bool;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v707: R<4>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: bool;
	let mut v1003: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: bool;
	let mut v730: R<4>;
	let mut v732: u32;
	let mut v931: R<4>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: bool;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: bool;
	let mut v1023: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1015: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v940: R<2>;
	let mut v943: R<2>;
	let mut v946: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1030: R<2>;
	let mut v1024: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1111: R<2>;
	let mut v1114: R<2>;
	let mut v1058: R<4>;
	let mut v1071: R<4>;
	let mut v1073: R<2>;
	let mut v1081: R<4>;
	let mut v1082: R<4>;
	let mut v1089: R<4>;
	let mut v1199: R<2>;
	let mut v1200: u32;
	let mut v1201: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v1031: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: bool;
	let mut v1202: bool;
	let mut v953: u32;
	let mut v1120: R<4>;
	let mut v1121: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: bool;
	let mut v1128: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1223: bool;
	let mut v1204: R<2>;
	let mut v1135: R<4>;
	let mut v1136: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: bool;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: bool;
	let mut v1226: R<4>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1230: R<2>;
	let mut v1234: R<4>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: bool;
	let mut v1214: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1148: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1154: bool;
	let mut v1181: R<2>;
	let mut v1184: R<2>;
	let mut v1242: R<4>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1255: R<4>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: bool;
	let mut v1261: R<2>;
	let mut v1262: R<2>;
	let mut v1158: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1172: R<2>;
	let mut v1175: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1301: R<2>;
	let mut v1302: R<2>;
	let mut v1303: R<2>;
	let mut v1304: R<2>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1307: bool;
	let mut v1263: R<2>;
	let mut v1265: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1272: R<2>;
	let mut v1284: R<4>;
	let mut v1285: R<4>;
	let mut v1292: R<4>;
	let mut v1293: R<4>;
	let mut v1298: R<2>;
	let mut v1299: bool;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1311: R<2>;
	let mut v1314: R<2>;
	let mut v1315: R<2>;
	let mut v1316: R<2>;
	let mut v1317: bool;
	let mut v1337: u32;
	let mut v1320: R<2>;
	let mut v1323: R<2>;
	let mut v1324: bool;
	let mut v1327: R<2>;
	let mut v1328: R<2>;
	let mut v1331: R<2>;
	let mut v1334: R<2>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 7] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 7] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 7] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i30aac0c55507e090(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = ic1a19768da6572d9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 2]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 2]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words2(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v167 = lda_u32(v162, v157);
								v168 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v173 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = i6753e0c10e1df71f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words2(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v108, v109, v110, v111, v112, v113, v114, v115) = (v190, v165, v169, v170, v179, v186, v189, v187);
									continue 'l6;
								} else {
									(v118, v119, v120, v121) = (v179, v187, v189, v186);
									break 'b11;
								}
							} else {
								(v118, v119, v120, v121) = (v112, v115, v114, v113);
								break 'b11;
							}
						} else {
							(v118, v119, v120, v121) = (v112, v115, v114, v113);
							break 'b11;
						}
					}
					'b18: {
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 2]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = i5172cce9ff50334d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v130, v79, (lo::<2, 4>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v135, v79, (lo::<2, 4>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v141 = lo::<2, 4>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words2(v198)[first(&v151) & 7] as u32);
								v200 = ibb0d02865c0ffc7b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<2, 4>(v255)), splat(4294967295u32 as u32));
									v260 = v257;
									break 'b19;
								} else {
									v260 = splat(4294967295u32 as u32);
									break 'b19;
								}
							}
							v261 = bsl_r(v151, v260, splat(4294967295u32 as u32));
							v207 = v261;
							break 'b18;
						} else {
							v207 = splat(4294967295u32 as u32);
							break 'b18;
						}
					}
					'b23: {
						sta_u32(v145, v79, v207);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, splat(0u32 as u32));
						{ let i = words2(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(0u32 as u32));
							(v300, v301, v302, v303, v304) = (v251, 0u32, splat(0u32 as u32), v78, splat(0u32 as u32));
							'l22: loop {
								'b30: {
									v305 = any(&v300);
									if v305 {
										v314 = clt_r(splat(v301 as u32), v127);
										v315 = and_r(v300, v314);
										v316 = any(&v315);
										if v316 {
											'b40: {
												v320 = ib7aa6c94f4ccedba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 2]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = i89ef7a4b27c0bae2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v357);
															v366 = bsl_r(v357, v365, splat(0u32 as u32));
															v367 = any(&v358);
															if v367 {
																v388 = bsl_r(v358, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v366);
																(v370, v371) = (v359, v388);
																break 'b46;
															} else {
																(v370, v371) = (v359, v366);
																break 'b46;
															}
														} else {
															(v370, v371) = (v332, splat(0u32 as u32));
															break 'b46;
														}
													}
													v373 = ceq_r(v370, splat(6u32 as u32));
													v374 = and_r(v343, v373);
													v375 = bic_r(v343, v373);
													v376 = bsl_r(v374, splat(6u32 as u32), v324);
													v377 = orr_r(v325, v374);
													v379 = ceq_r(v370, splat(0u32 as u32));
													v380 = and_r(v375, v379);
													v381 = bsl_r(v380, splat(8u32 as u32), v376);
													v382 = orr_r(v377, v380);
													v383 = bic_r(v326, v382);
													v384 = any(&v383);
													if v384 {
														v391 = ceq_r(v370, splat(4u32 as u32));
														v394 = orr_r(v391, ceq_r(v370, splat(5u32 as u32)));
														v395 = and_r(v383, v394);
														v398 = bsl_r(v395, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
														sta_u32(v338, v383, v370);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<2, 4>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<2, 4>(shr64(v419, (32u64 as u32) % 64))));
														(v347, v348, v349) = (v382, v381, v398);
														break 'b40;
													} else {
														(v347, v348, v349) = (v382, v381, v304);
														break 'b40;
													}
												} else {
													(v347, v348, v349) = (v325, v324, v304);
													break 'b40;
												}
											}
											v350 = bic_r(v315, v347);
											v351 = any(&v350);
											if v351 {
												v426 = v301.wrapping_add(1u32);
												(v300, v301, v302, v303, v304) = (v350, v426, v348, v347, v349);
												continue 'l22;
											} else {
												(v307, v308, v309) = (v347, v349, v348);
												break 'b30;
											}
										} else {
											(v307, v308, v309) = (v303, v304, v302);
											break 'b30;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b30;
									}
								}
								v310 = bic_r(v251, v307);
								v311 = any(&v310);
								if v311 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words2(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v438 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v293, v294, v295, v296) = (v307, v436, v309, v438);
									break 'b23;
								} else {
									(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
									break 'b23;
								}
							}
						} else {
							(v293, v294, v295, v296) = (v78, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b23;
						}
					}
					v297 = bic_r(v79, v293);
					v298 = any(&v297);
					if v298 {
						(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
						'l31: loop {
							'b43: {
								v452 = any(&v443);
								if v452 {
									v461 = clt_r(splat(v444 as u32), v120);
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										'b55: {
											v466 = (v444 == 0u32);
											if v466 {
												v470 = bsl_r(v462, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
												v473 = v470;
												break 'b55;
											} else {
												v473 = splat(if v466 { u32::MAX } else { 0 });
												break 'b55;
											}
										}
										'b63: {
											v474 = v473;
											v475 = and_r(v462, v474);
											v476 = bic_r(v462, v474);
											v477 = bsl_r(v475, v119, splat(4294967295u32 as u32));
											v478 = any(&v476);
											if v478 {
												'b66: {
													v480 = (v444 > 0u32);
													if v480 {
														v505 = splat(if v480 { u32::MAX } else { 0 });
														break 'b66;
													} else {
														v503 = bsl_r(v476, cne_r(v121, splat(4294967295u32 as u32)), splat(if v480 { u32::MAX } else { 0 }));
														v505 = v503;
														break 'b66;
													}
												}
												v506 = orr_r(v505, v125);
												(v508, v509, v510, v511) = (v476, 0u32, v477, splat(4294967295u32 as u32));
												'l70: loop {
													'b83: {
														v512 = any(&v508);
														if v512 {
															v518 = clt_r(splat(v509 as u32), v120);
															v522 = and_r(and_r(v518, ceq_r(v510, splat(4294967295u32 as u32))), v506);
															v523 = and_r(v508, v522);
															v524 = any(&v523);
															if v524 {
																'b99: {
																	v527 = cne_r(a7, splat(4294967295u32 as u32));
																	v528 = v527;
																	v529 = and_r(v523, v528);
																	v530 = bic_r(v523, v528);
																	v531 = any(&v529);
																	if v531 {
																		v536 = and_r(v527, splat(if ((v509 < 64u32)) { u32::MAX } else { 0 }));
																		v537 = and_r(v529, v536);
																		v538 = bic_r(v529, v536);
																		v543 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 2]))), v537);
																		v544 = any(&v538);
																		if v544 {
																			v550 = if60de481ef1e3d71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
																			v551 = bsl_r(v538, v550, v543);
																			v547 = v551;
																			break 'b99;
																		} else {
																			v547 = v543;
																			break 'b99;
																		}
																	} else {
																		v547 = splat(v37 as u32);
																		break 'b99;
																	}
																}
																'b120: {
																	v548 = any(&v530);
																	if v548 {
																		'b126: {
																			if ((v509 == 0u32)) {
																				v567 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
																				v576 = v574;
																				break 'b126;
																			}
																		}
																		v577 = bsl_r(v530, v576, v547);
																		v557 = v577;
																		break 'b120;
																	} else {
																		v557 = v547;
																		break 'b120;
																	}
																}
																'b133: {
																	v558 = bsl_r(v523, v557, v511);
																	v559 = (v509 as u64);
																	v562 = eq64(and_r(shr64(v445, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v563 = v562;
																	v564 = and_r(v523, v563);
																	v565 = any(&v564);
																	if v565 {
																		v579 = ic0a4bdc203904b83(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, a5, a7, v509, v558, v93, v125, v92);
																		v580 = bsl_r(v564, v579, v562);
																		v583 = v580;
																		break 'b133;
																	} else {
																		v583 = v562;
																		break 'b133;
																	}
																}
																v584 = v583;
																v585 = and_r(v523, v584);
																v586 = bsl_r(v585, splat(v509 as u32), v510);
																v587 = bic_r(v523, v447);
																v588 = any(&v587);
																if v588 {
																	v590 = v509.wrapping_add(1u32);
																	(v508, v509, v510, v511) = (v587, v590, v586, v558);
																	continue 'l70;
																} else {
																	v514 = v586;
																	break 'b83;
																}
															} else {
																v514 = v510;
																break 'b83;
															}
														} else {
															v514 = v510;
															break 'b83;
														}
													}
													v515 = bic_r(v476, v447);
													v516 = cne_r(v514, splat(4294967295u32 as u32));
													(v593, v594, v595) = (v515, 0u32, v514);
													'l91: loop {
														'b112: {
															v596 = any(&v593);
															if v596 {
																v607 = clt_r(splat(v594 as u32), v120);
																v610 = and_r(v607, ceq_r(v595, splat(4294967295u32 as u32)));
																v611 = and_r(v593, v610);
																v612 = any(&v611);
																if v612 {
																	v615 = (v594 as u64);
																	v619 = eq64(and_r(shr64(v445, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v620 = and_r(v611, v619);
																	v621 = bsl_r(v620, splat(v594 as u32), v595);
																	v622 = bic_r(v611, v447);
																	v623 = any(&v622);
																	if v623 {
																		v626 = v594.wrapping_add(1u32);
																		(v593, v594, v595) = (v622, v626, v621);
																		continue 'l91;
																	} else {
																		v598 = v621;
																		break 'b112;
																	}
																} else {
																	v598 = v595;
																	break 'b112;
																}
															} else {
																v598 = v595;
																break 'b112;
															}
														}
														v600 = and_r(cne_r(v598, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
														v603 = and_r(v600, ceq_r(v516, R([vdupq_n_u32(0); 2])));
														v604 = and_r(v515, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = add64(a0, splat64(180u64 as u64));
																v630 = lda_u32(v629, v604);
																v631 = cne_r(a7, splat(4294967295u32 as u32));
																v634 = and_r(v631, clt_r(v598, splat(64u32 as u32)));
																v635 = and_r(v604, v634);
																v636 = bic_r(v604, v634);
																v641 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 2]))), v635);
																v642 = any(&v636);
																if v642 {
																	v645 = if60de481ef1e3d71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v636, a0, v88, v90, v598);
																	v646 = bsl_r(v636, v645, v641);
																	v649 = v646;
																	break 'b134;
																} else {
																	v649 = v641;
																	break 'b134;
																}
															}
															v650 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, v630, v649, splat(4u32 as u32));
															v651 = ne64(v650, v96);
															v653 = and_r(v651, ne64(v650, v99));
															v656 = and_r(v653, ne64(v650, v102));
															v657 = and_r(v604, v656);
															v658 = any(&v657);
															if v658 {
																v660 = bsl_r(v657, splat(4294967295u32 as u32), v598);
																(v663, v664, v665) = (v657, 0u32, v660);
																'l146: loop {
																	v666 = any(&v663);
																	if v666 {
																		'b162: {
																			v668 = (v664 < 64u32);
																			if v668 {
																				v672 = bsl_r(v663, ceq_r(v665, splat(4294967295u32 as u32)), splat(if v668 { u32::MAX } else { 0 }));
																				v675 = v672;
																				break 'b162;
																			} else {
																				v675 = splat(if v668 { u32::MAX } else { 0 });
																				break 'b162;
																			}
																		}
																		v676 = v675;
																		v677 = and_r(v663, v676);
																		v678 = any(&v677);
																		if v678 {
																			'b181: {
																				v683 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v664 as u32)), R([vdupq_n_u32(0); 2]))), v677);
																				v684 = v683;
																				v685 = clt_r(v684, v120);
																				v686 = v685;
																				v687 = and_r(v677, v686);
																				v688 = bic_r(v677, v686);
																				v689 = any(&v687);
																				if v689 {
																					'b187: {
																						v692 = lda_u32(v629, v687);
																						v695 = and_r(v631, clt_r(v684, splat(64u32 as u32)));
																						v696 = and_r(v687, v695);
																						v697 = bic_r(v687, v695);
																						v702 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v684)), R([vdupq_n_u32(0); 2]))), v696);
																						v703 = any(&v697);
																						if v703 {
																							v725 = if60de481ef1e3d71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v697, a0, v88, v90, v684);
																							v726 = bsl_r(v697, v725, v702);
																							v729 = v726;
																							break 'b187;
																						} else {
																							v729 = v702;
																							break 'b187;
																						}
																					}
																					v730 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v687, a0, v692, v729, splat(4u32 as u32));
																					v706 = v730;
																					break 'b181;
																				} else {
																					v706 = splat64(v43 as u64);
																					break 'b181;
																				}
																			}
																			v707 = bsl_w(v688, v96, v706);
																			v712 = and_r(v685, eq64(and_r(shrv64(v445, and_r(lo::<2, 4>(cat_w(v683, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v714 = and_r(v712, ne64(v707, v96));
																			v716 = and_r(v714, ne64(v707, v99));
																			v719 = and_r(v716, ne64(v707, v102));
																			v720 = and_r(v677, v719);
																			v721 = bsl_r(v720, v684, v665);
																			v722 = bic_r(v677, v447);
																			v723 = any(&v722);
																			if v723 {
																				v732 = v664.wrapping_add(1u32);
																				(v663, v664, v665) = (v722, v732, v721);
																				continue 'l146;
																			} else {
																				v483 = v721;
																				break 'b63;
																			}
																		} else {
																			v483 = v665;
																			break 'b63;
																		}
																	} else {
																		v483 = v665;
																		break 'b63;
																	}
																}
															} else {
																v483 = v598;
																break 'b63;
															}
														} else {
															v483 = v598;
															break 'b63;
														}
													}
												}
											} else {
												v483 = v477;
												break 'b63;
											}
										}
										'b71: {
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v483, R([vdupq_n_u32(0); 2]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 2]))), v492);
											v499 = any(&v493);
											if v499 {
												v735 = if60de481ef1e3d71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v736 = bsl_r(v493, v735, v498);
												v739 = v736;
												break 'b71;
											} else {
												v739 = v498;
												break 'b71;
											}
										}
										'b84: {
											v740 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v741 = add64(a0, splat64(180u64 as u64));
											v742 = lda_u32(v741, v462);
											v743 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v739, splat(2u32 as u32));
											{ let i = words2(iota(0)); stj_u64(v462, v743, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v745 = lda_u32(v741, v462);
											v746 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v745, v739, splat(3u32 as u32));
											v747 = lda_u32(v741, v462);
											v748 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v747, v739, splat(4u32 as u32));
											v749 = lda_u32(v741, v462);
											v750 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v749, v739, splat(5u32 as u32));
											v751 = ibeff58bdef5067c3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, a5, a7, v483, v739);
											v753 = eq64(v748, v102);
											v754 = and_r(v462, v753);
											v755 = any(&v754);
											if v755 {
												v757 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words2(iota(0)); stj_u32(v754, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v759 = ibffa1d06061079e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v754, a0, a1, a4, v446, v88, v90, v739, v103, v757);
												v761 = cne_r(v759, splat(0u32 as u32));
												v762 = and_r(v754, v761);
												v763 = bsl_r(v762, v759, v448);
												v764 = orr_r(v447, v762);
												v765 = bic_r(v754, v764);
												v766 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v767 = bsl_r(v765, v766, v446);
												(v770, v771, v772, v773) = (v765, v764, v767, v763);
												break 'b84;
											} else {
												(v770, v771, v772, v773) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v774 = bic_r(v462, v770);
											v775 = bic_r(v774, v771);
											v776 = any(&v775);
											if v776 {
												'b113: {
													if v466 {
														v790 = bsl_r(v775, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v793 = v790;
														break 'b113;
													} else {
														v793 = splat(if v466 { u32::MAX } else { 0 });
														break 'b113;
													}
												}
												v794 = ceq_r(v121, splat(4294967295u32 as u32));
												v795 = eq64(v748, v96);
												v797 = orr_r(v794, v795);
												v798 = bic_r(v775, v797);
												v799 = v793;
												v800 = bic_r(v798, v799);
												v802 = clt_r(v483, v119);
												v803 = bic_r(v800, v802);
												v806 = bsl_r(v798, bsl_r(v800, bsl_r(v803, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v808, v809, v810, v811, v812, v813, v814) = (v775, 0u32, v773, v771, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v450);
												'l125: loop {
													'b137: {
														v815 = any(&v808);
														if v815 {
															v826 = clt_r(splat(v809 as u32), v751);
															v827 = and_r(v808, v826);
															v828 = any(&v827);
															if v828 {
																'b149: {
																	v831 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v832 = i03b982f79528b0af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v827, a0, v88, v90, a5, a7, v483, v739, splat(v809 as u32), v831);
																	v833 = ceq_r(v832, splat(0u32 as u32));
																	v836 = orr_r(v833, ceq_r(v832, splat(254u32 as u32)));
																	v837 = and_r(v827, v836);
																	v838 = bsl_r(v837, splat(8u32 as u32), v810);
																	v839 = orr_r(v811, v837);
																	v840 = bic_r(v827, v839);
																	v841 = any(&v840);
																	if v841 {
																		'b154: {
																			v844 = ceq_r(v832, splat(1u32 as u32));
																			v845 = v844;
																			v846 = and_r(v840, v845);
																			v847 = any(&v846);
																			if v847 {
																				v853 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v854 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v846, a1, a4, v772, v853);
																				v856 = bsl_r(v846, ceq_r(v854, splat(4294967295u32 as u32)), v844);
																				v859 = v856;
																				break 'b154;
																			} else {
																				v859 = v844;
																				break 'b154;
																			}
																		}
																		v860 = v859;
																		v861 = and_r(v840, v860);
																		v862 = bsl_r(v861, splat(if true { u32::MAX } else { 0 }), v812);
																		v864 = ceq_r(v832, splat(6u32 as u32));
																		v865 = and_r(v840, v864);
																		v866 = bsl_r(v865, splat(if true { u32::MAX } else { 0 }), v813);
																		(v850, v851) = (v862, v866);
																		break 'b149;
																	} else {
																		(v850, v851) = (v812, v813);
																		break 'b149;
																	}
																}
																if v841 {
																	v868 = v809.wrapping_add(1u32);
																	(v808, v809, v810, v811, v812, v813, v814) = (v840, v868, v838, v839, v850, v851, v832);
																	continue 'l125;
																} else {
																	(v817, v818, v819, v820, v821) = (v839, v838, v850, v851, v832);
																	break 'b137;
																}
															} else {
																(v817, v818, v819, v820, v821) = (v811, v810, v812, v813, v814);
																break 'b137;
															}
														} else {
															(v817, v818, v819, v820, v821) = (v811, v810, v812, v813, v814);
															break 'b137;
														}
													}
													v822 = bic_r(v775, v817);
													v823 = any(&v822);
													if v823 {
														'b157: {
															v871 = v795;
															v872 = bic_r(v822, v871);
															v873 = any(&v872);
															if v873 {
																v876 = i068f0b70d8ae3707(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v872, a1, v750, v751);
																v877 = bsl_r(v872, v876, splat(4294967295u32 as u32));
																v880 = v877;
																break 'b157;
															} else {
																v880 = splat(4294967295u32 as u32);
																break 'b157;
															}
														}
														'b164: {
															v881 = and_r(v822, v871);
															v882 = any(&v881);
															if v882 {
																(v891, v892, v893) = (v881, 0u32, splat(4294967295u32 as u32));
																'l163: loop {
																	'b175: {
																		v894 = any(&v891);
																		if v894 {
																			'b182: {
																				v915 = (v892 < 6u32);
																				if v915 {
																					v919 = bsl_r(v891, ceq_r(v893, splat(4294967295u32 as u32)), splat(if v915 { u32::MAX } else { 0 }));
																					v922 = v919;
																					break 'b182;
																				} else {
																					v922 = splat(if v915 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v923 = v922;
																			v924 = and_r(v891, v923);
																			v925 = any(&v924);
																			if v925 {
																				'b205: {
																					v931 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v892))) as u64)) as u64));
																					v932 = lda_u32(v931, v924);
																					v934 = ne64(cat_w(v932, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v935 = v934;
																					v936 = and_r(v924, v935);
																					v937 = any(&v936);
																					if v937 {
																						v940 = lda_u32(v931, v936);
																						v943 = bsl_r(v936, eq64(cat_w(v940, R([vdupq_n_u32(0); 2])), v750), v934);
																						v946 = v943;
																						break 'b205;
																					} else {
																						v946 = v934;
																						break 'b205;
																					}
																				}
																				v947 = v946;
																				v948 = and_r(v924, v947);
																				v949 = bsl_r(v948, splat(v892 as u32), v893);
																				v950 = bic_r(v924, v817);
																				v951 = any(&v950);
																				if v951 {
																					v953 = v892.wrapping_add(1u32);
																					(v891, v892, v893) = (v950, v953, v949);
																					continue 'l163;
																				} else {
																					v896 = v949;
																					break 'b175;
																				}
																			} else {
																				v896 = v893;
																				break 'b175;
																			}
																		} else {
																			v896 = v893;
																			break 'b175;
																		}
																	}
																	v897 = bic_r(v881, v817);
																	v899 = ceq_r(v896, splat(4294967295u32 as u32));
																	v900 = and_r(v897, v899);
																	v901 = bsl_r(v900, splat(7u32 as u32), v818);
																	v902 = orr_r(v817, v900);
																	v903 = bic_r(v897, v770);
																	v904 = bic_r(v903, v902);
																	v906 = orr_r(v819, v820);
																	v907 = and_r(v904, v906);
																	v908 = bsl_r(v907, splat(5u32 as u32), v901);
																	v909 = orr_r(v902, v907);
																	v910 = bic_r(v904, v770);
																	v911 = bic_r(v910, v909);
																	v912 = bsl_r(v911, splat(5u32 as u32), v449);
																	v913 = bsl_r(v911, v896, v821);
																	(v886, v887, v888, v889) = (v908, v909, v912, v913);
																	break 'b164;
																}
															} else {
																(v886, v887, v888, v889) = (v818, v817, v449, v821);
																break 'b164;
															}
														}
														'b178: {
															if v873 {
																v957 = eq64(v748, v99);
																v958 = and_r(v872, v957);
																v959 = bic_r(v872, v957);
																v962 = and_r(ceq_r(v793, R([vdupq_n_u32(0); 2])), v819);
																v963 = and_r(v958, v962);
																v964 = bsl_r(v963, splat(4u32 as u32), v886);
																v965 = orr_r(v887, v963);
																v966 = bic_r(v958, v770);
																v967 = bic_r(v966, v965);
																v968 = bic_r(v967, v799);
																v970 = bsl_r(v967, bsl_r(v968, splat(4u32 as u32), splat(1u32 as u32)), v888);
																v972 = ceq_r(v880, splat(4294967295u32 as u32));
																v973 = bic_r(v967, v972);
																v975 = bsl_r(v967, bsl_r(v973, v880, splat(255u32 as u32)), v889);
																v976 = bsl_r(v967, splat(1u32 as u32), splat(0u32 as u32));
																v977 = any(&v959);
																if v977 {
																	'b194: {
																		v989 = and_r(v820, v122);
																		v992 = orr_r(v819, and_r(v989, ceq_r(v125, R([vdupq_n_u32(0); 2]))));
																		v993 = v992;
																		v994 = bic_r(v959, v993);
																		v995 = any(&v994);
																		if v995 {
																			'b201: {
																				v998 = v122;
																				v999 = and_r(v994, v998);
																				v1000 = any(&v999);
																				if v1000 {
																					'b206: {
																						v1017 = eq64(v750, v92);
																						v1018 = v1017;
																						v1019 = bic_r(v999, v1018);
																						v1020 = any(&v1019);
																						if v1020 {
																							v1026 = ifcbdc6c7cd943401(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1019, a0, v750);
																							v1027 = bsl_r(v1019, v1026, v1017);
																							v1030 = v1027;
																							break 'b206;
																						} else {
																							v1030 = v1017;
																							break 'b206;
																						}
																					}
																					v1031 = bsl_r(v999, v1030, v122);
																					v1023 = v1031;
																					break 'b201;
																				} else {
																					v1023 = v122;
																					break 'b201;
																				}
																			}
																			v1024 = bsl_r(v994, v1023, v992);
																			v1003 = v1024;
																			break 'b194;
																		} else {
																			v1003 = v992;
																			break 'b194;
																		}
																	}
																	v1006 = orr_r(v793, and_r(v1003, v451));
																	v1007 = bic_r(v959, v1006);
																	v1008 = v1003;
																	v1009 = bic_r(v1007, v1008);
																	v1012 = bsl_r(v959, bsl_r(v1007, bsl_r(v1009, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v970);
																	v1013 = bic_r(v959, v972);
																	v1015 = bsl_r(v959, bsl_r(v1013, v880, splat(255u32 as u32)), v975);
																	(v980, v981, v982, v983, v984) = (v965, v1012, v1015, v976, v964);
																	break 'b178;
																} else {
																	(v980, v981, v982, v983, v984) = (v965, v970, v975, v976, v964);
																	break 'b178;
																}
															} else {
																(v980, v981, v982, v983, v984) = (v887, v888, v889, splat(0u32 as u32), v886);
																break 'b178;
															}
														}
														v985 = bic_r(v822, v770);
														v986 = bic_r(v985, v980);
														v987 = any(&v986);
														if v987 {
															'b204: {
																v1033 = ceq_r(v981, splat(1u32 as u32));
																v1036 = orr_r(v1033, ceq_r(v981, splat(2u32 as u32)));
																v1037 = and_r(v986, v1036);
																v1038 = any(&v1037);
																if v1038 {
																	'b207: {
																		v1042 = ceq_r(v880, splat(4294967295u32 as u32));
																		v1043 = bic_r(v1037, v1042);
																		v1044 = any(&v1043);
																		if v1044 {
																			v1100 = ceq_r(v880, splat(2u32 as u32));
																			v1101 = bic_r(v1043, v1100);
																			v1103 = ceq_r(v880, splat(3u32 as u32));
																			v1104 = bic_r(v1101, v1103);
																			v1106 = ceq_r(v880, splat(6u32 as u32));
																			v1107 = bic_r(v1104, v1106);
																			v1111 = bsl_r(v1043, bsl_r(v1101, bsl_r(v1104, bsl_r(v1107, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1114 = v1111;
																			break 'b207;
																		} else {
																			v1114 = splat(4294967295u32 as u32);
																			break 'b207;
																		}
																	}
																	'b217: {
																		v1116 = cne_r(v1114, splat(4294967295u32 as u32));
																		v1117 = and_r(v1037, v1116);
																		v1118 = any(&v1117);
																		if v1118 {
																			v1120 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1121 = i03b982f79528b0af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1117, a0, v88, v90, a5, a7, v483, v739, v1114, v1120);
																			v1123 = ceq_r(v1121, splat(1u32 as u32));
																			v1124 = and_r(v1117, v1123);
																			v1125 = any(&v1124);
																			if v1125 {
																				v1135 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1136 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1124, a1, a4, v772, v1135);
																				v1138 = cne_r(v1136, splat(4294967295u32 as u32));
																				v1139 = and_r(v1124, v1138);
																				v1140 = any(&v1139);
																				if v1140 {
																					'b233: {
																						v1148 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1136, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1139);
																						v1150 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1151 = clt_r(v1150, splat(6u32 as u32));
																						v1152 = v1151;
																						v1153 = and_r(v1139, v1152);
																						v1154 = any(&v1153);
																						if v1154 {
																							v1158 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1160 = ceq_r(v1150, splat(2u32 as u32));
																							v1161 = bic_r(v1153, v1160);
																							v1163 = ceq_r(v1150, splat(3u32 as u32));
																							v1164 = bic_r(v1161, v1163);
																							v1166 = ceq_r(v1150, splat(6u32 as u32));
																							v1167 = bic_r(v1164, v1166);
																							v1172 = bsl_r(v1153, ceq_r(v1158, bsl_r(v1161, bsl_r(v1164, bsl_r(v1167, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1151);
																							v1175 = v1172;
																							break 'b233;
																						} else {
																							v1175 = v1151;
																							break 'b233;
																						}
																					}
																					v1176 = v1175;
																					v1177 = and_r(v1139, v1176);
																					v1178 = bsl_r(v1177, v1148, splat(4294967295u32 as u32));
																					v1128 = v1178;
																					break 'b217;
																				} else {
																					v1128 = splat(4294967295u32 as u32);
																					break 'b217;
																				}
																			} else {
																				v1128 = splat(4294967295u32 as u32);
																				break 'b217;
																			}
																		} else {
																			v1128 = splat(4294967295u32 as u32);
																			break 'b217;
																		}
																	}
																	'b229: {
																		v1130 = cne_r(v1128, splat(4294967295u32 as u32));
																		v1131 = and_r(v1037, v1130);
																		v1132 = bic_r(v1037, v1130);
																		v1133 = any(&v1131);
																		if v1133 {
																			v1181 = bsl_r(v1131, and_r(v1128, splat(255u32 as u32)), splat(255u32 as u32));
																			v1184 = v1181;
																			break 'b229;
																		} else {
																			v1184 = splat(255u32 as u32);
																			break 'b229;
																		}
																	}
																	v1189 = orr_r(ceq_r(and_r(v93, ceq_r(v880, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v793);
																	v1190 = and_r(v1132, v1189);
																	v1191 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1192 = bsl_r(v1190, v1191, splat(4294967295u32 as u32));
																	v1193 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1194 = bsl_r(v1190, v1193, v1184);
																	v1195 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stj_u32(v1190, add_r(v1195, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1047, v1048) = (v1192, v1194);
																	break 'b204;
																} else {
																	(v1047, v1048) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b204;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v772)), R([vdupq_n_u32(0); 2]))), v986, v981);
															v1058 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1058, v986, (lo::<2, 4>(v750)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v986, v751);
															v1071 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1073 = orr_r(v982, R(core::array::from_fn(|r| vshlq_u32(v806.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1071, v986, orr_r(v1073, R(core::array::from_fn(|r| vshlq_u32(v983.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1081 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1082 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1081, v986, (lo::<2, 4>(v1082)));
															v1089 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1089, v986, (lo::<2, 4>(v746)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v986, v1047);
															(v1199, v1200, v1201) = (v986, 0u32, splat(0u32 as u32));
															'l208: loop {
																'b220: {
																	v1202 = any(&v1199);
																	if v1202 {
																		v1221 = clt_r(splat(v1200 as u32), v751);
																		v1222 = and_r(v1199, v1221);
																		v1223 = any(&v1222);
																		if v1223 {
																			'b232: {
																				v1226 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1227 = i03b982f79528b0af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1222, a0, v88, v90, a5, a7, v483, v739, splat(v1200 as u32), v1226);
																				v1228 = add_r(v772, splat(8u32 as u32));
																				v1230 = add_r(v1228, splat(4u32.wrapping_mul(v1200) as u32));
																				v1234 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1230)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1234, v1222, splat(0u32 as u32));
																				v1237 = ceq_r(v1227, splat(1u32 as u32));
																				v1238 = and_r(v1222, v1237);
																				v1239 = any(&v1238);
																				if v1239 {
																					v1242 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																					v1243 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1238, a1, a4, v1230, v1242);
																					v1244 = cne_r(v1243, splat(4294967295u32 as u32));
																					v1247 = and_r(v1244, cge_r(v1243, v772));
																					v1248 = and_r(v1238, v1247);
																					v1249 = bic_r(v1238, v1247);
																					v1250 = bsl_r(v1248, splat(3u32 as u32), v1227);
																					v1255 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1243, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1256 = lda_u32(v1255, v1248);
																					v1257 = bsl_r(v1248, v1256, splat(0u32 as u32));
																					v1258 = any(&v1249);
																					if v1258 {
																						v1301 = v1244;
																						v1302 = and_r(v1249, v1301);
																						v1303 = bic_r(v1249, v1301);
																						v1304 = bsl_r(v1302, splat(2u32 as u32), v1250);
																						v1305 = lda_u32(v1255, v1302);
																						v1306 = bsl_r(v1302, v1305, v1257);
																						v1307 = any(&v1303);
																						if v1307 {
																							'b240: {
																								v1311 = and_r(v93, cne_r(v880, splat(4294967295u32 as u32)));
																								v1314 = and_r(v1311, splat(if ((v1200 == 0u32)) { u32::MAX } else { 0 }));
																								v1315 = and_r(v1303, v1314);
																								v1316 = bic_r(v1303, v1314);
																								v1317 = any(&v1315);
																								if v1317 {
																									v1320 = bsl_r(v1315, splat(65535u32 as u32), v1306);
																									v1323 = v1320;
																									break 'b240;
																								} else {
																									v1323 = v1306;
																									break 'b240;
																								}
																							}
																							v1324 = any(&v1316);
																							if v1324 {
																								v1327 = ceq_r(v880, splat(4294967295u32 as u32));
																								v1328 = bic_r(v1316, v1327);
																								v1331 = orr_r(v1048, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1328, v880, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1334 = bsl_r(v1316, orr_r(v1331, splat(v1200.wrapping_shl(16u32 as u32) as u32)), v1323);
																								(v1261, v1262) = (v1304, v1334);
																								break 'b232;
																							} else {
																								(v1261, v1262) = (v1304, v1323);
																								break 'b232;
																							}
																						} else {
																							(v1261, v1262) = (v1304, v1306);
																							break 'b232;
																						}
																					} else {
																						(v1261, v1262) = (v1250, v1257);
																						break 'b232;
																					}
																				} else {
																					(v1261, v1262) = (v1227, splat(0u32 as u32));
																					break 'b232;
																				}
																			}
																			v1263 = ceq_r(v1261, splat(2u32 as u32));
																			v1265 = orr_r(v1263, ceq_r(v1261, splat(4u32 as u32)));
																			v1268 = orr_r(v1265, ceq_r(v1261, splat(5u32 as u32)));
																			v1269 = and_r(v1222, v1268);
																			v1272 = bsl_r(v1269, orr_r(v1201, splat(1u32.wrapping_shl(v1200 as u32) as u32)), v1201);
																			sta_u32(v1234, v1222, v1261);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1222, v1262);
																			v1284 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1285 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1284, v1222, (lo::<2, 4>(v1285)));
																			v1292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1293 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1292, v1222, (lo::<2, 4>(shr64(v1293, (32u64 as u32) % 64))));
																			v1298 = bic_r(v1222, v980);
																			v1299 = any(&v1298);
																			if v1299 {
																				v1337 = v1200.wrapping_add(1u32);
																				(v1199, v1200, v1201) = (v1298, v1337, v1272);
																				continue 'l208;
																			} else {
																				v1204 = v1272;
																				break 'b220;
																			}
																		} else {
																			v1204 = v1201;
																			break 'b220;
																		}
																	} else {
																		v1204 = v1201;
																		break 'b220;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v986, v1204);
																v1214 = bsl_r(v986, add_r(v772, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v751))), v772);
																v1216 = ne64(v748, v96);
																v1217 = and_r(v986, v1216);
																v1218 = bsl_r(v1217, splat(if false { u32::MAX } else { 0 }), v451);
																(v780, v781, v782, v783, v784, v785) = (v980, v1214, v984, v981, v982, v1218);
																break 'b104;
															}
														} else {
															(v780, v781, v782, v783, v784, v785) = (v980, v772, v984, v981, v982, v451);
															break 'b104;
														}
													} else {
														(v780, v781, v782, v783, v784, v785) = (v817, v772, v818, v449, v821, v451);
														break 'b104;
													}
												}
											} else {
												(v780, v781, v782, v783, v784, v785) = (v771, v772, v773, v449, v450, v451);
												break 'b104;
											}
										}
										v786 = bic_r(v462, v780);
										v787 = any(&v786);
										if v787 {
											v1340 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v786, v1340, v487, v781, v780, v782, v783, v784, v785);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v780, v781, v782);
											break 'b43;
										}
									} else {
										(v454, v455, v456) = (v447, v446, v448);
										break 'b43;
									}
								} else {
									(v454, v455, v456) = (v447, v446, v448);
									break 'b43;
								}
							}
							v457 = bic_r(v297, v454);
							v458 = any(&v457);
							if v458 {
								'b60: {
									v1343 = and_r(v457, v218);
									v1344 = any(&v1343);
									if v1344 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1343, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(0u32 as u32));
										v1394 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										sta_u32(v232, v1343, v1394);
										v1396 = bsl_r(v1343, splat(0u32 as u32), v456);
										v1397 = orr_r(v454, v1343);
										(v1400, v1401) = (v1397, v1396);
										break 'b60;
									} else {
										(v1400, v1401) = (v454, v456);
										break 'b60;
									}
								}
								v1402 = bic_r(v457, v1400);
								v1403 = any(&v1402);
								if v1403 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1402, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, splat(4294967295u32 as u32));
									(v1448, v1449, v1450, v1451, v1452) = (v1402, 0u32, v1401, v1400, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1453 = any(&v1448);
											if v1453 {
												v1462 = clt_r(splat(v1449 as u32), v127);
												v1463 = and_r(v1448, v1462);
												v1464 = any(&v1463);
												if v1464 {
													'b96: {
														v1468 = ib7aa6c94f4ccedba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1463, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1449 as i64)) as u64));
														v1470 = ceq_r(v1468, splat(4294967295u32 as u32));
														v1471 = and_r(v1463, v1470);
														v1472 = bsl_r(v1471, splat(8u32 as u32), v1450);
														v1473 = orr_r(v1451, v1471);
														v1474 = bic_r(v1463, v1473);
														v1475 = any(&v1474);
														if v1475 {
															'b105: {
																v1478 = cat_w(v1468, R([vdupq_n_u32(0); 2]));
																v1479 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1480 = i89ef7a4b27c0bae2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1474, a0, v88, v1478, v1479);
																v1481 = add_r(v455, splat(8u32 as u32));
																v1483 = add_r(v1481, splat(4u32.wrapping_mul(v1449) as u32));
																v1485 = ceq_r(v1480, splat(1u32 as u32));
																v1486 = and_r(v1474, v1485);
																v1487 = bic_r(v1474, v1485);
																v1488 = any(&v1486);
																if v1488 {
																	v1497 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1498 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1486, a1, a4, v455, v1497);
																	v1500 = ceq_r(v1498, splat(4294967295u32 as u32));
																	v1501 = and_r(v1486, v1500);
																	v1502 = bsl_r(v1501, splat(6u32 as u32), v1472);
																	v1503 = orr_r(v1473, v1501);
																	v1504 = bic_r(v1486, v1503);
																	v1505 = bsl_r(v1504, splat(2u32 as u32), v1480);
																	v1511 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1498, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1504);
																	v1512 = bsl_r(v1504, v1511, splat(0u32 as u32));
																	(v1515, v1516, v1517, v1518) = (v1505, v1502, v1503, v1512);
																	break 'b105;
																} else {
																	(v1515, v1516, v1517, v1518) = (v1480, v1472, v1473, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1520 = ceq_r(v1515, splat(6u32 as u32));
															v1521 = and_r(v1487, v1520);
															v1522 = bic_r(v1487, v1520);
															v1523 = bsl_r(v1521, splat(6u32 as u32), v1516);
															v1524 = orr_r(v1517, v1521);
															v1526 = ceq_r(v1515, splat(0u32 as u32));
															v1527 = and_r(v1522, v1526);
															v1528 = bsl_r(v1527, splat(8u32 as u32), v1523);
															v1529 = orr_r(v1524, v1527);
															v1530 = bic_r(v1474, v1529);
															v1531 = any(&v1530);
															if v1531 {
																v1535 = bsl_r(v1530, orr_r(v1452, splat(1u32.wrapping_shl(v1449 as u32) as u32)), v1452);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1483)), R([vdupq_n_u32(0); 2]))), v1530, v1515);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1530, v1518);
																v1551 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1552 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1551, v1530, (lo::<2, 4>(v1552)));
																v1559 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1560 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1559, v1530, (lo::<2, 4>(shr64(v1560, (32u64 as u32) % 64))));
																(v1491, v1492, v1493) = (v1529, v1528, v1535);
																break 'b96;
															} else {
																(v1491, v1492, v1493) = (v1529, v1528, v1452);
																break 'b96;
															}
														} else {
															(v1491, v1492, v1493) = (v1473, v1472, v1452);
															break 'b96;
														}
													}
													v1494 = bic_r(v1463, v1491);
													v1495 = any(&v1494);
													if v1495 {
														v1567 = v1449.wrapping_add(1u32);
														(v1448, v1449, v1450, v1451, v1452) = (v1494, v1567, v1492, v1491, v1493);
														continue 'l69;
													} else {
														(v1455, v1456, v1457) = (v1491, v1493, v1492);
														break 'b80;
													}
												} else {
													(v1455, v1456, v1457) = (v1451, v1452, v1450);
													break 'b80;
												}
											} else {
												(v1455, v1456, v1457) = (v1451, v1452, v1450);
												break 'b80;
											}
										}
										v1458 = bic_r(v1402, v1455);
										v1459 = any(&v1458);
										if v1459 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1458, v1456);
											v1576 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
											sta_u32(v232, v1458, v1576);
											v1578 = bsl_r(v1458, splat(0u32 as u32), v1457);
											v84 = v1578;
											break 'b5;
										} else {
											v84 = v1457;
											break 'b5;
										}
									}
								} else {
									v84 = v1401;
									break 'b5;
								}
							} else {
								v84 = v456;
								break 'b5;
							}
						}
					} else {
						v84 = v295;
						break 'b5;
					}
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v82 = i0a7e7eaeb439fa6b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `phase_bloom_clear`, called.
pub(super) unsafe fn iefe128a39eca362f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = if605652097b714e1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a1, v14, v22, a3);
		sta_u64(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 2]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `runs_same`, called.
pub(super) unsafe fn if014a7e22c91cd33(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a1, v16);
				v20 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a2, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `clif_f17_first_child`, called.
pub(super) unsafe fn if02dffda19a2c981(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v24: u32;
	'b3: {
		v1 = k;
		v9 = if780d15932b1a1ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
		v11 = (v9.wrapping_shr(32u64 as u32) as u32);
		v13 = i72e85e5520d67178(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, ((v9 as u32)), 0u32, 1u32, a3);
		if ((v13 < 1u32)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	'b6: {
		if ((v18 > 1u32)) {
			v21 = a3.wrapping_add(1u32);
			v24 = v21;
			break 'b6;
		} else {
			v24 = 4294967295u32;
			break 'b6;
		}
	}
	return v24;
}

/// `consolidate_header`'s chunk of every lane.
pub(super) unsafe fn if0505d65be823bb2(cx: Cx) {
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
	i059c3fcec0d64b51(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_reading`, called.
pub(super) unsafe fn if0575367f8e4bd29(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v94: R<2>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v13 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v15 = add64(a3, splat64(8u64 as u64));
	sta_u64(v15, v1, splat64(0u64 as u64));
	v17 = add64(a3, splat64(16u64 as u64));
	sta_u64(v17, v1, splat64(0u64 as u64));
	(v20, v21, v22, v23, v24) = (v1, a1, splat(v13 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		v25 = any(&v20);
		if v25 {
			v28 = cne_r(v21, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = any(&v29);
			if v30 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 80);
					v34 = fla((cx.fp as u64).wrapping_add(9216), 80);
					v35 = (l64(a0)[first(&v29) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v21);
						v43 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					} else {
						i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v21);
						v47 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v29, 80);
					v52 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9216).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v55 = bsl_r(v29, v52, v22);
					v56 = bsl_r(v29, v54, v23);
					v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
					v59 = and_r(v29, v58);
					v60 = any(&v59);
					if v60 {
						'b14: {
							v62 = fla((cx.fp as u64).wrapping_add(12288), 80);
							cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6656), &v59, 80);
							v64 = fla((cx.fp as u64).wrapping_add(15360), 4);
							v65 = fla((cx.fp as u64).wrapping_add(15616), 4);
							v66 = ibf72a95408b5f5cc(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v59, v62, a2, v64, v65);
							v67 = v66;
							v68 = and_r(v59, v67);
							v69 = any(&v68);
							if v69 {
								v76 = ld_u64(((cx.fp as u64).wrapping_add(12288)) as *const u8, iota(0), 80);
								v77 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
								v78 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v79 = i0e2d97d8ca0633ea(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v68, v76, v77, v78, a3);
								v80 = bsl_r(v68, v79, v66);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v66;
								break 'b14;
							}
						}
						'b17: {
							v85 = ceq_r(v83, R([vdupq_n_u32(0); 2]));
							v86 = and_r(v59, v85);
							v87 = any(&v86);
							if v87 {
								sta_u64(a3, v86, splat64(0u64 as u64));
								sta_u64(v15, v86, splat64(0u64 as u64));
								sta_u64(v17, v86, splat64(0u64 as u64));
								break 'b17;
							} else {
								break 'b17;
							}
						}
						v94 = orr_r(v24, v59);
						v72 = v94;
						break 'b13;
					} else {
						v72 = v24;
						break 'b13;
					}
				}
				v73 = bic_r(v29, v72);
				v74 = bsl_r(v73, v55, v21);
				(v20, v21, v22, v23, v24) = (v73, v74, v55, v56, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_claim_items_inner`, called.
pub(super) unsafe fn if06494b9b39b789d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v66 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_change_clear_items_inner`, called.
pub(super) unsafe fn if075ff5f62be028d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i183d383187db689b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

