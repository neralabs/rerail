//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_change_clear_items`'s chunk of every lane.
pub(super) unsafe fn i544799747cc2ea2f(cx: Cx) {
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
	i75d843c971a75ae7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_ascii`, called.
pub(super) unsafe fn i54503afd287d6347(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v46: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `change_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i547a602c5dda9e50(cx: Cx) {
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
	ie387f561c604e30b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_encplan`, called.
pub(super) unsafe fn i54e850397406fafc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v262: R<2>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v259: u32;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v207: R<2>;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u64;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u32;
	let mut v304: u32;
	let mut v305: R<2>;
	let mut v306: u32;
	let mut v307: u64;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v322: u32;
	let mut v326: u32;
	let mut v327: u64;
	let mut v329: u64;
	let mut v332: u32;
	let mut v333: u32;
	let mut v336: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v340: R<2>;
	let mut v359: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u64;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v391: u64;
	let mut v393: u64;
	let mut v395: u64;
	let mut v397: u32;
	let mut v398: u32;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v406: u32;
	let mut v407: u64;
	let mut v409: u64;
	let mut v412: u32;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v228: u32;
	let mut v343: u32;
	let mut v416: u64;
	let mut v417: i64;
	let mut v418: i64;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v818: R<2>;
	let mut v819: u32;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v346: R<2>;
	let mut v350: R<2>;
	let mut v348: R<2>;
	let mut v422: i64;
	let mut v423: u64;
	let mut v424: i64;
	let mut v491: bool;
	let mut v808: u32;
	let mut v825: u32;
	let mut v826: u32;
	let mut v827: u64;
	let mut v829: u64;
	let mut v830: u32;
	let mut v831: u32;
	let mut v834: u32;
	let mut v835: R<2>;
	let mut v836: u32;
	let mut v837: u64;
	let mut v839: u64;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: bool;
	let mut v220: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: bool;
	let mut v430: u64;
	let mut v433: u64;
	let mut v435: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u32;
	let mut v446: u32;
	let mut v452: u32;
	let mut v453: R<2>;
	let mut v454: u32;
	let mut v455: u64;
	let mut v457: u64;
	let mut v459: u64;
	let mut v461: u64;
	let mut v463: u64;
	let mut v465: u64;
	let mut v467: u64;
	let mut v469: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v860: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v862: bool;
	let mut v356: R<2>;
	let mut v493: R<4>;
	let mut v503: R<4>;
	let mut v495: u64;
	let mut v496: u64;
	let mut v497: u64;
	let mut v498: u64;
	let mut v501: R<4>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v870: u32;
	let mut v872: u32;
	let mut v875: u32;
	let mut v876: R<2>;
	let mut v877: u32;
	let mut v885: u64;
	let mut v887: bool;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: bool;
	let mut v796: u32;
	let mut v797: u32;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v926: u32;
	let mut v891: R<2>;
	let mut v508: bool;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v894: u32;
	let mut v896: u32;
	let mut v898: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v901: u32;
	let mut v907: u32;
	let mut v908: R<2>;
	let mut v909: u32;
	let mut v917: u64;
	let mut v919: bool;
	let mut v923: R<2>;
	let mut v514: R<2>;
	let mut v515: u32;
	let mut v516: R<2>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v521: bool;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v652: u32;
	let mut v653: u32;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v661: u32;
	let mut v665: u32;
	let mut v666: bool;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v679: u64;
	let mut v682: R<4>;
	let mut v683: R<2>;
	let mut v685: u32;
	let mut v686: u32;
	let mut v693: R<2>;
	let mut v694: u32;
	let mut v702: u64;
	let mut v705: u64;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<4>;
	let mut v710: bool;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v716: u32;
	let mut v717: u32;
	let mut v724: R<2>;
	let mut v725: u32;
	let mut v733: u64;
	let mut v735: R<4>;
	let mut v738: R<4>;
	let mut v739: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v742: bool;
	let mut v743: u64;
	let mut v744: u64;
	let mut v555: u64;
	let mut v557: u32;
	let mut v560: R<2>;
	let mut v561: R<4>;
	let mut v562: R<4>;
	let mut v563: R<4>;
	let mut v564: R<2>;
	let mut v750: R<2>;
	let mut v751: u32;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v758: R<2>;
	let mut v759: u32;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v766: R<2>;
	let mut v767: u32;
	let mut v768: R<2>;
	let mut v609: u64;
	let mut v610: u32;
	let mut v598: R<4>;
	let mut v599: R<2>;
	let mut v600: R<4>;
	let mut v601: R<4>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<4>;
	let mut v607: R<2>;
	let mut v643: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v582: u32;
	let mut v583: R<2>;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: u64;
	let mut v591: u64;
	let mut v595: u32;
	let mut v616: R<4>;
	let mut v626: R<4>;
	let mut v618: u64;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v624: R<4>;
	let mut v627: R<4>;
	let mut v630: R<4>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v634: u32;
	let mut v637: u32;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 2]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i486d90799ff647f1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i00bc7ffad31eddd0(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v20);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v220 = v172.wrapping_add(1u32);
								if v218 {
									if ((v220 < v61)) {
										(v172, v173) = (v220, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v228 = v153.wrapping_add(1u32);
					if v209 {
						if ((v228 < v59)) {
							(v153, v154) = (v228, v207);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v259 = v140.wrapping_add(v237.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v291 = v55.wrapping_add(v237);
								v292 = (cx.fp as u64).wrapping_add(13568);
								v293 = (cx.fp as u64).wrapping_add(57344);
								if any(&v236) { core::ptr::copy((v50 as u64) as *const u8, (v293 as u64) as *mut u8, 104); }
								v295 = (cx.fp as u64).wrapping_add(57384);
								v296 = (((base_on(&v236, (v295 as u64)) as u64)) as *const u32).read_unaligned();
								v297 = (cx.fp as u64).wrapping_add(57440);
								v298 = (((base_on(&v236, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v304 = v296.wrapping_add(v237.wrapping_mul(v298).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v305 = bsl_r(v236, splat(v304 as u32), v238);
								v306 = v304;
								v307 = (cx.fp as u64).wrapping_add(17664);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v51, v306);
								v309 = (cx.fp as u64).wrapping_add(60928);
								if any(&v236) { core::ptr::copy((v309 as u64) as *const u8, (v307 as u64) as *mut u8, 88); }
								v311 = v59.wrapping_add(v291);
								if any(&v236) { core::ptr::copy((v50 as u64) as *const u8, (v293 as u64) as *mut u8, 104); }
								v313 = (((base_on(&v236, (v295 as u64)) as u64)) as *const u32).read_unaligned();
								v314 = (((base_on(&v236, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v320 = v313.wrapping_add(v311.wrapping_mul(v314).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v321 = bsl_r(v236, splat(v320 as u32), v239);
								v322 = v320;
								v326 = (((base_on(&v236, (v51.wrapping_add(((v322.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v327 = (cx.fp as u64).wrapping_add(15616);
								idcb141faf6e584b5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v307, v326);
								v329 = (cx.fp as u64).wrapping_add(80896);
								if any(&v236) { core::ptr::copy((v329 as u64) as *const u8, (v327 as u64) as *mut u8, 64); }
								if any(&v236) { core::ptr::copy((v327 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								v332 = v259.wrapping_add(8u32);
								v333 = (((base_on(&v236, (v292 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v333 == 5u32)) {
									v338 = bsl_r(v236, splat(2u32 as u32), v240);
									v342 = v338;
									break 'b46;
								} else {
									v340 = bsl_r(v236, splat(0u32 as u32), v240);
									v342 = v340;
									break 'b46;
								}
							}
							'b67: {
								v343 = (((base_on(&v236, (v292 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v343 == 5u32)) {
									v346 = bsl_r(v236, splat(v291 as u32), v241);
									v350 = v346;
									break 'b67;
								} else {
									v348 = bsl_r(v236, splat(0u32 as u32), v241);
									v350 = v348;
									break 'b67;
								}
							}
							v351 = (words2(v342)[first(&v236) & 7] as u32);
							v352 = (words2(v350)[first(&v236) & 7] as u32);
							v353 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a1, v50, v332, v292, v351, v237, v352, 0u32, a2);
							if ((!v353)) {
								v356 = orr_r(v242, v236);
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v356, v305, v321, v342, v350, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							} else {
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v305, v321, v342, v350, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							}
						} else {
							v336 = any(&v236);
							if v336 {
								'b59: {
									v359 = (cx.fp as u64).wrapping_add(13312);
									v360 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
									v362 = (cx.fp as u64).wrapping_add(57384);
									v363 = (((v362 as u64)) as *const u32).read_unaligned();
									v364 = (cx.fp as u64).wrapping_add(57440);
									v365 = (((v364 as u64)) as *const u32).read_unaligned();
									v371 = v363.wrapping_add(v237.wrapping_mul(v365).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v372 = bsl_r(v236, splat(v371 as u32), v243);
									v373 = v371;
									v374 = (cx.fp as u64).wrapping_add(67840);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v51, v373);
									v376 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
									v378 = (cx.fp as u64).wrapping_add(59904);
									i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v374, 4294967295u32);
									v380 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
									v382 = (cx.fp as u64).wrapping_add(57856);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v378);
									v384 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
									v386 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v388 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v386 as u64) as *const u8, (v388 as u64) as *mut u8, 64);
									core::ptr::copy((v388 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									v391 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v359 as u64) as *const u8, (v391 as u64) as *mut u8, 64);
									v393 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v359 as u64) as *const u8, (v393 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
									v397 = (((v362 as u64)) as *const u32).read_unaligned();
									v398 = (((v364 as u64)) as *const u32).read_unaligned();
									v404 = v397.wrapping_add(v237.wrapping_mul(v398).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v405 = bsl_r(v236, splat(v404 as u32), v244);
									v406 = v404;
									v407 = (cx.fp as u64).wrapping_add(25344);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v51, v406);
									v409 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v409 as u64) as *const u8, (v407 as u64) as *mut u8, 88);
									core::ptr::copy((v407 as u64) as *const u8, (v395 as u64) as *mut u8, 88);
									v412 = if5e030ff0364c3df(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v49, v59, v237);
									if ((v63 > 16u32)) {
										v416 = (cx.fp as u64).wrapping_add(22536);
										v417 = (((v416 as u64)) as *const i64).read_unaligned();
										v418 = (((v395 as u64)) as *const i64).read_unaligned();
										if ((v417 >= v418)) {
											v422 = (((v416 as u64)) as *const i64).read_unaligned();
											v423 = (v422 as u64);
											v424 = (((v395 as u64)) as *const i64).read_unaligned();
											if ((v423.wrapping_sub(((v424 as u64))) >= 262144u64)) {
												'b91: {
													v430 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v430 as u64) as *mut u8, 0, 12);
													(((v430 as u64)) as *mut u32).write_unaligned(1u32);
													v433 = (cx.fp as u64).wrapping_add(28932);
													(((v433 as u64)) as *mut u32).write_unaligned(3u32);
													v435 = (cx.fp as u64).wrapping_add(28936);
													(((v435 as u64)) as *mut u32).write_unaligned(4u32);
													v437 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v437 as u64) as *mut u8, 0, 12);
													(((v437 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(29444);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29448);
													(((v442 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
													v445 = (((v362 as u64)) as *const u32).read_unaligned();
													v446 = (((v364 as u64)) as *const u32).read_unaligned();
													v452 = v445.wrapping_add(v237.wrapping_mul(v446).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v453 = bsl_r(v236, splat(v452 as u32), v245);
													v454 = v452;
													v455 = (cx.fp as u64).wrapping_add(40192);
													i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a0, v237, 0u32, v63, v454);
													v457 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v457 as u64) as *const u8, (v455 as u64) as *mut u8, 88);
													v459 = (cx.fp as u64).wrapping_add(32256);
													i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v455, 4294967295u32);
													v461 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v461 as u64) as *const u8, (v459 as u64) as *mut u8, 248);
													v463 = (cx.fp as u64).wrapping_add(30208);
													id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v459);
													v465 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v465 as u64) as *const u8, (v463 as u64) as *mut u8, 64);
													v467 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v463 as u64) as *const u8, (v467 as u64) as *mut u8, 64);
													v469 = (((v467 as u64)) as *const u32).read_unaligned();
													if ((v469 == 0u32)) {
														v493 = bsl_w(v236, splat64(0u64 as u64), v246);
														v503 = v493;
														break 'b91;
													} else {
														v495 = (cx.fp as u64).wrapping_add(57392);
														v496 = (((v495 as u64)) as *const u64).read_unaligned();
														v497 = (cx.fp as u64).wrapping_add(57400);
														v498 = (((v497 as u64)) as *const u64).read_unaligned();
														v501 = bsl_w(v236, splat64(8u64.wrapping_mul(v496.wrapping_add(v498)) as u64), v246);
														v503 = v501;
														break 'b91;
													}
												}
												'b105: {
													v504 = bsl_w(v236, v503, v247);
													v505 = add64(v504, splat64(128u64 as u64));
													v506 = (v412 != 0u32);
													if v506 {
														v508 = ib25502631899919f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a0, v237, v63);
														v509 = bsl_r(v236, splat(if v508 { u32::MAX } else { 0 }), splat(if v506 { u32::MAX } else { 0 }));
														v512 = v509;
														break 'b105;
													} else {
														v512 = splat(if v506 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v336 {
														(v514, v515, v516, v517, v518, v519, v520) = (v236, 0u32, v248, v249, v250, v505, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v521 = (v515 > 0u32);
																if v521 {
																	v533 = bsl_r(v514, splat(if ((v412 == 0u32)) { u32::MAX } else { 0 }), splat(if v521 { u32::MAX } else { 0 }));
																	v536 = v533;
																	break 'b118;
																} else {
																	v536 = splat(if v521 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v537 = v536;
																v538 = bic_r(v514, v537);
																v539 = (v515 == 1u32);
																if v539 {
																	v542 = bsl_r(v538, splat(if ((v412 != 2u32)) { u32::MAX } else { 0 }), splat(if v539 { u32::MAX } else { 0 }));
																	v545 = v542;
																	break 'b125;
																} else {
																	v545 = splat(if v539 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v548 = orr_r(v536, and_r(v545, v512));
																v549 = and_r(v514, v548);
																v550 = bic_r(v514, v549);
																v551 = bic_r(v550, v242);
																v552 = any(&v551);
																if v552 {
																	'b136: {
																		v555 = ((v515 as u64)).wrapping_mul(4u64);
																		v557 = (((v430.wrapping_add(v555) as u64)) as *const u32).read_unaligned();
																		if v552 {
																			v609 = v437.wrapping_add(v555);
																			v610 = (((v609 as u64)) as *const u32).read_unaligned();
																			if ((v557 < v610)) {
																				(v568, v569, v570, v571, v572, v573) = (v551, v557, v516, v517, v518, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v568) { core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104); }
																						v575 = (((base_on(&v568, (v362 as u64)) as u64)) as *const u32).read_unaligned();
																						v576 = (((base_on(&v568, (v364 as u64)) as u64)) as *const u32).read_unaligned();
																						v582 = v575.wrapping_add(v237.wrapping_mul(v576).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v569).wrapping_mul(128u32));
																						v583 = bsl_r(v568, splat(v582 as u32), v570);
																						v584 = v582;
																						v585 = (cx.fp as u64).wrapping_add(54016);
																						i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, a0, v237, v569, v63, v584);
																						if any(&v568) { core::ptr::copy((v457 as u64) as *const u8, (v585 as u64) as *mut u8, 88); }
																						v588 = (cx.fp as u64).wrapping_add(46080);
																						i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, v585, 4294967295u32);
																						if any(&v568) { core::ptr::copy((v461 as u64) as *const u8, (v588 as u64) as *mut u8, 248); }
																						v591 = (cx.fp as u64).wrapping_add(44032);
																						id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, v588);
																						if any(&v568) { core::ptr::copy((v465 as u64) as *const u8, (v591 as u64) as *mut u8, 64); }
																						if any(&v568) { core::ptr::copy((v591 as u64) as *const u8, (v467 as u64) as *mut u8, 64); }
																						v595 = (((base_on(&v568, (v467 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v595 == 0u32)) {
																							v616 = bsl_w(v568, splat64(0u64 as u64), v571);
																							v626 = v616;
																							break 'b146;
																						} else {
																							v618 = (cx.fp as u64).wrapping_add(57392);
																							v619 = (((base_on(&v568, (v618 as u64)) as u64)) as *const u64).read_unaligned();
																							v620 = (cx.fp as u64).wrapping_add(57400);
																							v621 = (((base_on(&v568, (v620 as u64)) as u64)) as *const u64).read_unaligned();
																							v624 = bsl_w(v568, splat64(8u64.wrapping_mul(v619.wrapping_add(v621)) as u64), v571);
																							v626 = v624;
																							break 'b146;
																						}
																					}
																					v627 = bsl_w(v568, v626, v572);
																					v630 = bsl_w(v568, add64(v573, add64(v627, splat64(128u64 as u64))), v573);
																					v631 = bic_r(v568, v242);
																					v632 = any(&v631);
																					if v632 {
																						v634 = v569.wrapping_add(1u32);
																						if v632 {
																							v637 = (((v609 as u64)) as *const u32).read_unaligned();
																							if ((v634 < v637)) {
																								(v568, v569, v570, v571, v572, v573) = (v631, v634, v583, v626, v627, v630);
																								continue 'l139;
																							} else {
																								(v598, v599, v600, v601) = (v630, v583, v626, v627);
																								break 'b136;
																							}
																						} else {
																							(v598, v599, v600, v601) = (v630, v583, v626, v627);
																							break 'b136;
																						}
																					} else {
																						(v598, v599, v600, v601) = (v630, v583, v626, v627);
																						break 'b136;
																					}
																				}
																			} else {
																				(v598, v599, v600, v601) = (splat64(0u64 as u64), v516, v517, v518);
																				break 'b136;
																			}
																		} else {
																			(v598, v599, v600, v601) = (splat64(0u64 as u64), v516, v517, v518);
																			break 'b136;
																		}
																	}
																	v602 = bic_r(v551, v242);
																	v604 = lt64(v598, v519);
																	v605 = and_r(v602, v604);
																	v606 = bsl_w(v605, v598, v519);
																	v607 = bsl_r(v605, splat(v515 as u32), v520);
																	(v560, v561, v562, v563, v564) = (v599, v600, v601, v606, v607);
																	break 'b133;
																} else {
																	(v560, v561, v562, v563, v564) = (v516, v517, v518, v519, v520);
																	break 'b133;
																}
															}
															v565 = bic_r(v514, v242);
															v566 = any(&v565);
															if v566 {
																v643 = v515.wrapping_add(1u32);
																if v566 {
																	if ((v643 < 3u32)) {
																		(v514, v515, v516, v517, v518, v519, v520) = (v565, v643, v560, v561, v562, v563, v564);
																		continue 'l112;
																	} else {
																		(v523, v524, v525, v526) = (v564, v560, v561, v562);
																		break 'b113;
																	}
																} else {
																	(v523, v524, v525, v526) = (v564, v560, v561, v562);
																	break 'b113;
																}
															} else {
																(v523, v524, v525, v526) = (v564, v560, v561, v562);
																break 'b113;
															}
														}
													} else {
														(v523, v524, v525, v526) = (splat(3u32 as u32), v248, v249, v250);
														break 'b113;
													}
												}
												v527 = bic_r(v236, v242);
												v528 = any(&v527);
												if v528 {
													core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
													v652 = (((v362 as u64)) as *const u32).read_unaligned();
													v653 = (((v364 as u64)) as *const u32).read_unaligned();
													v659 = v652.wrapping_add(v237.wrapping_mul(v653).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v660 = bsl_r(v527, splat(v659 as u32), v251);
													v661 = v659;
													v665 = (((v51.wrapping_add(((v661.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v666 = (v665 != 0u32);
													v667 = clt_r(v523, splat(3u32 as u32));
													v668 = ceq_r(v523, splat(1u32 as u32));
													v674 = and_r(v667, ceq_r(and_r(and_r(v668, splat(if ((v412 != 2u32)) { u32::MAX } else { 0 })), splat(if v666 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v675 = and_r(v527, v674);
													v676 = any(&v675);
													if v676 {
														'b126: {
															v679 = (cx.fp as u64).wrapping_add(43520);
															v682 = add64(splat64(v430 as u64), mul64(cat_w(v523, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v683 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v675, v523), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
															v685 = (((v362 as u64)) as *const u32).read_unaligned();
															v686 = (((v364 as u64)) as *const u32).read_unaligned();
															v693 = bsl_r(v675, add_r(splat(v685 as u32), mul_r(add_r(splat(v237.wrapping_mul(v686).wrapping_add(0u32).wrapping_mul(6u32) as u32), v683), splat(128u32 as u32))), v252);
															v694 = (words2(v693)[first(&v675) & 7] as u32);
															i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v51, v694);
															core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
															i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v374, 4294967295u32);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
															id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v378);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
															core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															v702 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v386 as u64) as *const u8, (v702 as u64) as *mut u8, 64);
															core::ptr::copy((v702 as u64) as *const u8, (v679 as u64) as *mut u8, 64);
															v705 = (cx.fp as u64).wrapping_add(47616);
															v706 = v668;
															v707 = and_r(v675, v706);
															v708 = bic_r(v675, v706);
															v709 = bsl_w(v707, splat64(v679 as u64), v253);
															v710 = any(&v708);
															if v710 {
																v713 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v708, v523), 4);
																v714 = add_r(v713, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
																v716 = (((v362 as u64)) as *const u32).read_unaligned();
																v717 = (((v364 as u64)) as *const u32).read_unaligned();
																v724 = bsl_r(v708, add_r(splat(v716 as u32), mul_r(add_r(splat(v237.wrapping_mul(v717).wrapping_add(0u32).wrapping_mul(6u32) as u32), v714), splat(128u32 as u32))), v254);
																v725 = (words2(v724)[first(&v708) & 7] as u32);
																i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v51, v725);
																core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
																i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v374, 4294967295u32);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
																id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v378);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
																core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																v733 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v386 as u64) as *const u8, (v733 as u64) as *mut u8, 64);
																v735 = bsl_w(v708, splat64(v733 as u64), v709);
																(v738, v739) = (v735, v724);
																break 'b126;
															} else {
																(v738, v739) = (v709, v254);
																break 'b126;
															}
														}
														{ let f = l64(v738); core::ptr::copy(f[first(&v675) & 7] as *const u8, (v705 as u64) as *mut u8, 64); }
														v742 = (words2(cne_r(v523, splat(1u32 as u32)))[first(&v675) & 7] != 0);
														v743 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v675, v679, v705, v742);
														v744 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v675, v359, v359, false);
														if ((v743 < v744)) {
															core::ptr::copy((v679 as u64) as *const u8, (v391 as u64) as *mut u8, 64);
															core::ptr::copy((v705 as u64) as *const u8, (v393 as u64) as *mut u8, 64);
															v750 = bsl_r(v708, splat(18u32 as u32), bsl_r(v707, splat(0u32 as u32), v255));
															v751 = (words2(v750)[first(&v675) & 7] as u32);
															v752 = bsl_r(v675, splat(v751 as u32), splat(0u32 as u32));
															v754 = ceq_r(v523, splat(0u32 as u32));
															v755 = and_r(v675, v754);
															v756 = bic_r(v675, v754);
															v758 = bsl_r(v756, splat(1u32 as u32), bsl_r(v755, splat(0u32 as u32), v256));
															v759 = (words2(v758)[first(&v675) & 7] as u32);
															v760 = bsl_r(v675, splat(v759 as u32), splat(0u32 as u32));
															v761 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v675, v523), 4);
															v762 = bsl_r(v675, v761, splat(0u32 as u32));
															v763 = bsl_r(v707, splat(0u32 as u32), v257);
															v764 = ld_u32(base_on(&v708, 0u64.wrapping_add((v430 as u64))), ix_on(v708, v523), 4);
															v766 = bsl_r(v708, add_r(v764, splat(1u32 as u32)), v763);
															v767 = (words2(v766)[first(&v675) & 7] as u32);
															v768 = bsl_r(v675, splat(v767 as u32), splat(0u32 as u32));
															(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, v752, v760, v762, v768, v453, v503, v504, v524, v525, v526, v660, v693, v738, v739, v750, v758, v766);
															break 'b59;
														} else {
															(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v660, v693, v738, v739, v255, v256, v257);
															break 'b59;
														}
													} else {
														(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v660, v252, v253, v254, v255, v256, v257);
														break 'b59;
													}
												} else {
													(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v251, v252, v253, v254, v255, v256, v257);
													break 'b59;
												}
											} else {
												(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
												break 'b59;
											}
										} else {
											(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
											break 'b59;
										}
									} else {
										(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
										break 'b59;
									}
								}
								v491 = any(&v473);
								if v491 {
									(((a1.wrapping_add(((v259.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v474)[last(&v473)] as u32));
									(((a1.wrapping_add(((v259.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v475)[last(&v473)] as u32));
									v779 = v259.wrapping_add(8u32);
									v780 = (words2(v476)[first(&v473) & 7] as u32);
									v781 = i019d278870134bf8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v473, a1, v50, v779, v391, 0u32, v237, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 2]));
									v784 = and_r(v473, v783);
									v785 = orr_r(v242, v784);
									v786 = bic_r(v473, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v474, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v796 = v259.wrapping_add(72u32);
												v797 = (words2(v477)[first(&v792) & 7] as u32);
												v798 = i019d278870134bf8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v796, v393, 0u32, v237, v797, 0u32, a2);
												v800 = bsl_r(v792, ceq_r(v798, R([vdupq_n_u32(0); 2])), v790);
												v803 = v800;
												break 'b100;
											} else {
												v803 = v790;
												break 'b100;
											}
										}
										v804 = v803;
										v805 = and_r(v786, v804);
										v806 = orr_r(v785, v805);
										(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v806, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
										break 'b49;
									} else {
										(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v785, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
										break 'b49;
									}
								} else {
									(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
									break 'b49;
								}
							} else {
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v238, v239, v240, v241, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							}
						}
					}
					v288 = bic_r(v236, v268);
					v289 = any(&v288);
					if v289 {
						v808 = v237.wrapping_add(1u32);
						if v289 {
							if ((v808 < v59)) {
								(v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257) = (v288, v808, v269, v270, v271, v272, v268, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287);
								continue 'l18;
							} else {
								v262 = v268;
								break 'b19;
							}
						} else {
							v262 = v268;
							break 'b19;
						}
					} else {
						v262 = v268;
						break 'b19;
					}
				}
			} else {
				v262 = v20;
				break 'b19;
			}
		}
		v263 = bic_r(v9, v262);
		v264 = any(&v263);
		if v264 {
			if v264 {
				if v73 {
					(v818, v819, v820, v821, v822, v823) = (v263, 0u32, splat(v19 as u32), v262, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v825 = v150.wrapping_add(v819.wrapping_mul(200u32));
							v826 = v825.wrapping_add(8u32);
							v827 = (cx.fp as u64).wrapping_add(57344);
							if any(&v818) { core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104); }
							v829 = (cx.fp as u64).wrapping_add(57392);
							v830 = (((base_on(&v818, (v829 as u64)) as u64)) as *const u32).read_unaligned();
							v831 = 2u32.wrapping_mul(v819);
							v834 = v830.wrapping_add(v831.wrapping_add(0u32).wrapping_mul(128u32));
							v835 = bsl_r(v818, splat(v834 as u32), v820);
							v836 = v834;
							v837 = (cx.fp as u64).wrapping_add(67840);
							i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v836);
							v839 = (cx.fp as u64).wrapping_add(76288);
							if any(&v818) { core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88); }
							v841 = (cx.fp as u64).wrapping_add(59904);
							i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
							v843 = (cx.fp as u64).wrapping_add(88064);
							if any(&v818) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248); }
							v845 = (cx.fp as u64).wrapping_add(57856);
							id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
							v847 = (cx.fp as u64).wrapping_add(85504);
							if any(&v818) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64); }
							v849 = (cx.fp as u64).wrapping_add(70656);
							if any(&v818) { core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v851 = (cx.fp as u64).wrapping_add(13312);
							if any(&v818) { core::ptr::copy((v849 as u64) as *const u8, (v851 as u64) as *mut u8, 64); }
							v853 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v826, v851, 1u32, v819, 0u32, 0u32, a2);
							if ((!v853)) {
								v860 = orr_r(v821, v818);
								(v864, v865, v866) = (v860, v822, v823);
								break 'b86;
							} else {
								v862 = any(&v818);
								if v862 {
									v870 = v825.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104);
									v872 = (((v829 as u64)) as *const u32).read_unaligned();
									v875 = v872.wrapping_add(v831.wrapping_add(1u32).wrapping_mul(128u32));
									v876 = bsl_r(v818, splat(v875 as u32), v822);
									v877 = v875;
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v877);
									core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88);
									i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64);
									core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									v885 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v849 as u64) as *const u8, (v885 as u64) as *mut u8, 64);
									v887 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v870, v885, 1u32, v819, 1u32, 0u32, a2);
									if ((!v887)) {
										v891 = orr_r(v821, v818);
										(v864, v865, v866) = (v891, v876, v823);
										break 'b86;
									} else {
										if v862 {
											v894 = v825.wrapping_add(136u32);
											v896 = v59.wrapping_add(v65).wrapping_add(v819);
											core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104);
											v898 = (cx.fp as u64).wrapping_add(57384);
											v899 = (((v898 as u64)) as *const u32).read_unaligned();
											v900 = (cx.fp as u64).wrapping_add(57440);
											v901 = (((v900 as u64)) as *const u32).read_unaligned();
											v907 = v899.wrapping_add(v896.wrapping_mul(v901).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v908 = bsl_r(v818, splat(v907 as u32), v823);
											v909 = v907;
											i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v909);
											core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88);
											i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248);
											id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64);
											core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											v917 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v849 as u64) as *const u8, (v917 as u64) as *mut u8, 64);
											v919 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v894, v917, 0u32, v896, 0u32, 0u32, a2);
											if ((!v919)) {
												v923 = orr_r(v821, v818);
												(v864, v865, v866) = (v923, v876, v908);
												break 'b86;
											} else {
												(v864, v865, v866) = (v821, v876, v908);
												break 'b86;
											}
										} else {
											(v864, v865, v866) = (v821, v876, v823);
											break 'b86;
										}
									}
								} else {
									(v864, v865, v866) = (v821, v822, v823);
									break 'b86;
								}
							}
						}
						v867 = bic_r(v818, v864);
						v868 = any(&v867);
						if v868 {
							v926 = v819.wrapping_add(1u32);
							if v868 {
								if ((v926 < v55)) {
									(v818, v819, v820, v821, v822, v823) = (v867, v926, v835, v864, v865, v866);
									continue 'l62;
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
		} else {
			return ;
		}
	}
}

/// `wv_outputs`, called.
pub(super) unsafe fn i550019cb4fd77c75(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: u32) -> R<2> {
	let mut v5: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: u32;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v118: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v146: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v147: R<2>;
	let mut v198: bool;
	let mut v164: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v200: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v247: R<2>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			if ((a11 != 0u64)) {
				id6d0d96eb126be49(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v43, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v49, v50) = (v43, 1u32);
				break 'b5;
			} else {
				(v49, v50) = (v43, 1u32);
				break 'b5;
			}
		} else {
			(v49, v50) = (v19, v20);
			break 'b5;
		}
	}
	'b10: {
		v51 = bic_r(v5, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v57 = a7.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v58 as u32), a8), splat(0u32 as u32))));
				v65 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v51, v62), 1);
				v66 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v51, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v51, v68);
				v70 = any(&v69);
				if v70 {
					v75 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), [(a0 as u64); 8], &v69, 176);
					v77 = fla((cx.fp as u64).wrapping_add(40112), 256);
					{ let i = words2(iota(0)); stj_u64(v69, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v79 = fla((cx.fp as u64).wrapping_add(40120), 256);
					{ let i = words2(iota(0)); stj_u64(v69, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v81 = fla((cx.fp as u64).wrapping_add(40128), 256);
					{ let i = words2(iota(0)); stj_u64(v69, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v83 = fla((cx.fp as u64).wrapping_add(40136), 256);
					{ let i = words2(iota(0)); stj_u32(v69, a8, |j| (((cx.fp as u64).wrapping_add(40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 8], &v69, 48);
					v87 = fla((cx.fp as u64).wrapping_add(48128), 256);
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(39936), &v69, 256);
					v89 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v69, 256);
					v91 = i3b3524b940c7ece0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v69, v89, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v92 = bsl_r(v69, v91, splat(v50 as u32));
					v93 = orr_r(v49, v69);
					(v96, v97) = (v93, v92);
					break 'b11;
				} else {
					(v96, v97) = (v49, splat(v50 as u32));
					break 'b11;
				}
			}
			v98 = bic_r(v51, v96);
			v99 = any(&v98);
			if v99 {
				'b16: {
					v101 = (((v57 as u64)) as *const u32).read_unaligned();
					v105 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v101 as u32), a8), splat(1u32 as u32))));
					v108 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v98, v105), 1);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v110 = fla((cx.fp as u64).wrapping_add(23808), 168);
					i459eabcde7a20d86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a0, a2, v108, a3);
					v112 = fla((cx.fp as u64).wrapping_add(43520), 168);
					cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v98, 168);
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v98, 168);
					v118 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v108), splat(0u32 as u32))));
					v121 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v98, v118), 1);
					v122 = v121;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v99 {
								'b30: {
									if ((a10 == 3u32)) {
										v181 = i8a4e7c15a46550a3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
										v182 = lo::<2, 4>(v181);
										v184 = lo::<2, 4>(shr64(v181, (32u64 as u32) % 64));
										v185 = i9691508bad063aeb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v184, v182);
										(v194, v195, v196, v197) = (v98, v185, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v198 = any(&v194);
												if v198 {
													v203 = cne_r(v195, splat(4294967295u32 as u32));
													v204 = and_r(v194, v203);
													v205 = any(&v204);
													if v205 {
														v208 = i5ef0d9297ef998f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v204, a1, v109, v122, a7, a8, a9, v195);
														v209 = v208;
														v210 = and_r(v204, v209);
														v211 = bsl_r(v210, splat(if true { u32::MAX } else { 0 }), v196);
														v212 = orr_r(v197, v210);
														v213 = bic_r(v204, v212);
														v214 = bic_r(v213, v96);
														v215 = any(&v214);
														if v215 {
															v218 = i2171cd4ac7dde55c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v109, v184, v182, v195);
															(v194, v195, v196, v197) = (v214, v218, v211, v212);
															continue 'l29;
														} else {
															v200 = v211;
															break 'b42;
														}
													} else {
														v200 = v196;
														break 'b42;
													}
												} else {
													v200 = v196;
													break 'b42;
												}
											}
											if v99 {
												v221 = and_r(v200, splat(1));
												v222 = add_r(a9, splat(12u32 as u32));
												v225 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v222), 1);
												v231 = cne_r(v221, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v225.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v232 = bic_r(v98, v231);
												v233 = bsl_r(v232, splat(0u32 as u32), splat(1u32 as u32));
												v192 = v233;
												break 'b30;
											} else {
												v192 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v187 = ib6cc4af3ea08baae(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
										v188 = v187;
										v189 = bic_r(v98, v188);
										v190 = bsl_r(v189, splat(0u32 as u32), splat(1u32 as u32));
										v192 = v190;
										break 'b30;
									}
								}
								if v99 {
									'b52: {
										v236 = ceq_r(v192, splat(1u32 as u32));
										v239 = and_r(v236, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v240 = and_r(v98, v239);
										v241 = any(&v240);
										if v241 {
											id6d0d96eb126be49(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v240, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v247 = bsl_r(v98, v192, v97);
									v73 = v247;
									break 'b10;
								} else {
									v73 = v97;
									break 'b10;
								}
							} else {
								v73 = v97;
								break 'b10;
							}
						}
					}
				}
				v126 = add_r(a9, splat(24u32 as u32));
				v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v126), 1);
				v130 = i8a4e7c15a46550a3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
				v131 = lo::<2, 4>(v130);
				v133 = lo::<2, 4>(shr64(v130, (32u64 as u32) % 64));
				v134 = i9691508bad063aeb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v133, v131);
				(v141, v142, v143) = (v98, v134, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v144 = any(&v141);
						if v144 {
							v150 = cne_r(v142, splat(4294967295u32 as u32));
							v151 = and_r(v141, v150);
							v152 = any(&v151);
							if v152 {
								'b39: {
									v155 = i5ef0d9297ef998f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v151, a1, v109, v122, a7, a8, a9, v142);
									v156 = v155;
									v157 = and_r(v151, v156);
									v158 = any(&v157);
									if v158 {
										'b45: {
											if ((a11 != 0u64)) {
												i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a7, a8, a11, add_r(splat(a12 as u32), v143), splat((1i64 as i32) as u32), v129, v142);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v173 = bsl_r(v157, add_r(v143, splat(1u32 as u32)), v143);
										v164 = v173;
										break 'b39;
									} else {
										v164 = v143;
										break 'b39;
									}
								}
								v165 = bic_r(v151, v96);
								v166 = any(&v165);
								if v166 {
									v175 = i2171cd4ac7dde55c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, v109, v133, v131, v142);
									(v141, v142, v143) = (v165, v175, v164);
									continue 'l19;
								} else {
									v146 = v164;
									break 'b28;
								}
							} else {
								v146 = v143;
								break 'b28;
							}
						} else {
							v146 = v143;
							break 'b28;
						}
					}
					v147 = bsl_r(v98, v146, v97);
					v73 = v147;
					break 'b10;
				}
			} else {
				v73 = v97;
				break 'b10;
			}
		} else {
			v73 = splat(v50 as u32);
			break 'b10;
		}
	}
	return v73;
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn i5562e04c1c375374(cx: Cx) {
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
	i3c8e9e2f73bebe8e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_atomic_less`, called.
pub(super) unsafe fn i5567cc9354c38ff7(cx: Cx, k: R<2>, a0: u64) {
	let mut v0: R<2>;
	let mut v2: u32;
	let mut v3: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 2]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words2(v9); let ys = words2(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_encruns_inner`, called.
pub(super) unsafe fn i55a78d9bb3de08c5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<4>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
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
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			if26dda24640e4ec1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i7329f8ee1269d304(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v128, v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i41e13724f9ecd78b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v124, v125);
			v141 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v94, 352);
			i325e4c9f11f29eed(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `phase_ixhash`, called.
pub(super) unsafe fn i55f2b95a627abf86(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v15 = fla((cx.fp as u64).wrapping_add(3584), 472);
		cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v1, 472);
		v17 = fla((cx.fp as u64).wrapping_add(3804), 472);
		v18 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
		v19 = bsl_r(v1, { let w0 = words2(a3); let w1 = words2(v18); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 2])));
		v27 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 472);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(3584), &v30, 472);
			v35 = i36c15e6b983f7891(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, a0, v33, v19);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
			v51 = bsl_r(v46, { let w0 = words2(a3); let w1 = words2(v50); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 2]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = iff6c9d9c65bbd9b8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64(v26, v1, v64);
	return ;
}

/// `same_cols`, called.
pub(super) unsafe fn i566189ef544d442b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, a1, a2);
				v22 = fla((cx.fp as u64).wrapping_add(14080), 80);
				i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, v21);
				v24 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v16, a3, a4, v17);
				v30 = ne64(v27, splat64(v28 as u64));
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `k0_pass_scan_items`'s chunk of every lane.
pub(super) unsafe fn i5670d1d558b95b14(cx: Cx) {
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
	i991daaa64c910e3e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_number`, called.
pub(super) unsafe fn i5675a68c78bf0c31(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = i683b0f1ff8194da6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v24 = clt_r(v17, v22);
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i7b566a296fcd8db8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, v22);
			v36 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v26);
			v40 = bsl_r(v26, add_r(add_r(v22, mul_r(v31, v36)), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `perm_span`, called.
pub(super) unsafe fn i56a7c04d185a32db(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = ie60e74edda336dce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `layer_of`, called.
pub(super) unsafe fn i56afcee7f8e640bd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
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
		v30 = i1787f558a85c28fe(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = i72434da58628db53(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, v32, |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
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
			v68 = i3770e557142e08b4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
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
		v152 = ib3e696f69c74ffe2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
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

/// `ix_rank`, called.
pub(super) unsafe fn i56cb053964d10642(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v23: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = ib83b144f3f1f6939(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v50 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19, v20) = (v27, v50, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe fn i56d09eb73686686f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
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
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			if26dda24640e4ec1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v123);
			i8f1716d5f93d23b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

