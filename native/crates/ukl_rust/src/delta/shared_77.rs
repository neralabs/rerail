//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `anti_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn id5461adb19eb5cb2(cx: Cx) {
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
	i8839eb3b148d0c6a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rel_end`, called.
#[inline]
pub(super) unsafe fn id59c7ae05c93466d(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `wv_run_key`, called.
pub(super) unsafe fn id5b5a144eb46a143(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b4: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a2)[first(&v1)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = add64(a0, splat64(176u64 as u64));
			v23 = lda_u64(v22, v1);
			v24 = ic97fe40758933c48(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v23, a1);
			(v30, v31, v32) = (v1, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				v33 = any(&v30);
				if v33 {
					v35 = lda_u64(v22, v30);
					v39 = lda_u32(add64(v35, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v30);
					v42 = and_r(clt_r(v31, v39), v32);
					v43 = and_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v50 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v24.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v31.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v51 = and_r(v43, v50);
							v52 = any(&v51);
							if v52 {
								v55 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v51, a2, a3, v31);
								v60 = ib5d4c1073601cc1b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v51, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v31)))));
								v62 = bsl_r(v51, eq64(v55, v60), v32);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v32;
								break 'b11;
							}
						}
						if v44 {
							v68 = bsl_r(v43, add_r(v31, splat(1u32 as u32)), v31);
							(v30, v31, v32) = (v43, v68, v65);
							continue 'l3;
						} else {
							v28 = v65;
							break 'b4;
						}
					} else {
						v28 = v32;
						break 'b4;
					}
				} else {
					v28 = v32;
					break 'b4;
				}
			}
		} else {
			v26 = ifa5edc0c0c58cb36(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, v15, a3);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `po_search`, called.
pub(super) unsafe fn id5c132be31e28716(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v13: R<2>;
	let mut v19: bool;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v63: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v144: bool;
	let mut v119: R<4>;
	let mut v123: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v127: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v177: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v239: R<4>;
	let mut v243: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v563: R<2>;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v254: bool;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v256: R<2>;
	let mut v560: R<2>;
	let mut v583: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v590: R<4>;
	let mut v591: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v585: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v301: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v303: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v613: bool;
	let mut v295: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v620: R<4>;
	let mut v621: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v615: R<4>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v337: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v647: R<4>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v372: bool;
	let mut v652: R<2>;
	let mut v654: R<2>;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v363: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v659: u64;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: bool;
	let mut v667: R<2>;
	let mut v354: R<4>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v389: R<4>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v672: R<2>;
	let mut v676: R<4>;
	let mut v680: R<2>;
	let mut v683: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v685: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v556: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v429: R<4>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: u64;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: u64;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v458: R<4>;
	let mut v462: R<4>;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v505: R<4>;
	let mut v507: R<4>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v523: R<2>;
	let mut v524: R<4>;
	let mut v526: R<4>;
	let mut v527: R<4>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v534: R<4>;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v543: R<4>;
	let mut v544: R<4>;
	let mut v549: R<4>;
	'b4: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = false;
		v32 = (l64(a0)[first(&v6)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v6, v34);
		v36 = (l64(a1)[first(&v6)] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v6, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a3)[first(&v6)] as u64);
		v43 = eq64(a3, splat64(v41 as u64));
		v44 = bic_r(v6, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v6)] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v6, v48);
		v50 = orr_r(v45, v49);
		v51 = any(&v50);
		if v51 {
			(v58, v59, v60, v61, v62) = (v6, splat(0u32 as u32), v13, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v63 = any(&v58);
					if v63 {
						v72 = lda_u32(add64(a1, splat64(52u64 as u64)), v58);
						v74 = clt_r(v59, v72);
						v75 = and_r(v58, v74);
						v76 = any(&v75);
						if v76 {
							'b14: {
								v82 = ne64(and_r(shrv64(a2, and_r(lo::<2, 4>(cat_w(v59, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v83 = v82;
								v84 = bic_r(v75, v83);
								v85 = any(&v84);
								if v85 {
									v88 = ica1416406ede50d4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v84, a0, a1, v59);
									v90 = bsl_r(v84, ceq_r(v88, R([vdupq_n_u32(0); 2])), v82);
									v93 = v90;
									break 'b14;
								} else {
									v93 = v82;
									break 'b14;
								}
							}
							'b22: {
								v94 = v93;
								v95 = and_r(v75, v94);
								v96 = bic_r(v75, v95);
								v97 = bic_r(v96, v60);
								v98 = any(&v97);
								if v98 {
									v101 = ceq_r(v61, splat(12u32 as u32));
									v102 = and_r(v97, v101);
									v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v62);
									v104 = orr_r(v60, v102);
									v105 = bic_r(v97, v95);
									v106 = bic_r(v105, v104);
									v107 = any(&v106);
									if v107 {
										v119 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v61), R([vdupq_n_u32(0); 2])));
										sta_u8(v119, v106, and_r(v59, splat(0xff)));
										v123 = bsl_r(v106, add_r(v61, splat(1u32 as u32)), v61);
										(v110, v111, v112) = (v104, v123, v103);
										break 'b22;
									} else {
										(v110, v111, v112) = (v104, v61, v103);
										break 'b22;
									}
								} else {
									(v110, v111, v112) = (v60, v61, v62);
									break 'b22;
								}
							}
							v113 = bic_r(v75, v110);
							v114 = any(&v113);
							if v114 {
								v127 = bsl_r(v113, add_r(v59, splat(1u32 as u32)), v59);
								(v58, v59, v60, v61, v62) = (v113, v127, v110, v111, v112);
								continue 'l3;
							} else {
								(v65, v66, v67) = (v110, v111, v112);
								break 'b9;
							}
						} else {
							(v65, v66, v67) = (v60, v61, v62);
							break 'b9;
						}
					} else {
						(v65, v66, v67) = (v60, v61, v62);
						break 'b9;
					}
				}
				v68 = bic_r(v6, v65);
				v69 = any(&v68);
				if v69 {
					v131 = clt_r(v66, splat(2u32 as u32));
					v132 = and_r(v68, v131);
					v133 = bsl_r(v132, splat(if false { u32::MAX } else { 0 }), v67);
					v134 = orr_r(v65, v132);
					v135 = bic_r(v68, v134);
					v136 = any(&v135);
					if v136 {
						v139 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v66.0[r], vdupq_n_u32(31))))));
						(v142, v143) = (v135, splat(0u32 as u32));
						'l19: loop {
							'b29: {
								v144 = any(&v142);
								if v144 {
									v162 = clt_r(v143, v139);
									v163 = and_r(v142, v162);
									v164 = any(&v163);
									if v164 {
										sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v143)), R([vdupq_n_u32(0); 2]))), v163, splat64(18446744073709551615u64 as u64));
										v172 = bic_r(v163, v134);
										v173 = any(&v172);
										if v173 {
											v177 = bsl_r(v172, add_r(v143, splat(1u32 as u32)), v143);
											(v142, v143) = (v172, v177);
											continue 'l19;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v146 = fla(cx.fp as u64 + 10496, 8);
							{ let i = words2(iota(0)); stj_u64(v135, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v148 = fla(cx.fp as u64 + 10752, 8);
							{ let i = words2(iota(0)); stj_u64(v135, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v150 = fla(cx.fp as u64 + 11008, 8);
							{ let i = words2(iota(0)); stj_u64(v135, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v152 = ifd60159c877e86e4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v135, a0, a1, v146, v148, v150);
							v154 = ceq_r(v152, R([vdupq_n_u32(0); 2]));
							v155 = and_r(v135, v154);
							v156 = bsl_r(v155, splat(if false { u32::MAX } else { 0 }), v133);
							v157 = orr_r(v134, v155);
							v158 = bic_r(v135, v157);
							v159 = any(&v158);
							if v159 {
								v180 = ld64n((cx.fp as u64 + 10496) as u64);
								v181 = ia5cf563d24eb2cf0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v158, a3, a4, v66, v180);
								v183 = add_r(a4, mul_r(splat(24u32 as u32), v181));
								v185 = add64(a3, cat_w(v183, R([vdupq_n_u32(0); 2])));
								v186 = ld64n((cx.fp as u64 + 10752) as u64);
								sta_u64(v185, v158, v186);
								v190 = add64(a3, cat_w(add_r(v183, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v191 = ld64n((cx.fp as u64 + 11008) as u64);
								sta_u64(v190, v158, v191);
								v195 = add64(a3, cat_w(add_r(v183, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
								v196 = ld64n((cx.fp as u64 + 10496) as u64);
								sta_u64(v195, v158, v196);
								v198 = add_r(a4, splat(98304u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v181)), R([vdupq_n_u32(0); 2]))), v158, splat(4294967295u32 as u32));
								(v206, v207, v208, v209) = (v158, v181, v157, v156);
								'l34: loop {
									'b39: {
										v210 = any(&v206);
										if v210 {
											v218 = clt_r(v207, v139);
											v219 = and_r(v206, v218);
											v220 = any(&v219);
											if v220 {
												'b45: {
													v224 = add_r(a4, mul_r(splat(24u32 as u32), v207));
													v227 = lda_u64(add64(a3, cat_w(v224, R([vdupq_n_u32(0); 2]))), v219);
													v229 = eq64(v227, splat64(18446744073709551615u64 as u64));
													v230 = and_r(v219, v229);
													v231 = bic_r(v219, v230);
													v232 = bic_r(v231, v208);
													v233 = any(&v232);
													if v233 {
														v239 = lda_u64(add64(a3, cat_w(add_r(v224, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v232);
														v243 = lda_u64(add64(a3, cat_w(add_r(v224, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v232);
														(v251, v252, v253) = (v232, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l44: loop {
															'b55: {
																v254 = any(&v251);
																if v254 {
																	v259 = clt_r(v252, v66);
																	v260 = and_r(v251, v259);
																	v261 = any(&v260);
																	if v261 {
																		'b64: {
																			v268 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v252), R([vdupq_n_u32(0); 2]))), v260);
																			v269 = v268;
																			v272 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v252.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v277 = and_r(v272, eq64(and_r(shrv64(v243, and_r(lo::<2, 4>(cat_w(v268, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v278 = v277;
																			v279 = and_r(v260, v278);
																			v280 = any(&v279);
																			if v280 {
																				v283 = i8010b8ba714d48ee(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v279, a0, a1, v269, v243);
																				v284 = bsl_r(v279, v283, v277);
																				v287 = v284;
																				break 'b64;
																			} else {
																				v287 = v277;
																				break 'b64;
																			}
																		}
																		v288 = v287;
																		v289 = and_r(v260, v288);
																		v290 = bsl_r(v289, splat(if true { u32::MAX } else { 0 }), v253);
																		v291 = bic_r(v260, v208);
																		v292 = any(&v291);
																		if v292 {
																			v295 = bsl_r(v291, add_r(v252, splat(1u32 as u32)), v252);
																			(v251, v252, v253) = (v291, v295, v290);
																			continue 'l44;
																		} else {
																			v256 = v290;
																			break 'b55;
																		}
																	} else {
																		v256 = v253;
																		break 'b55;
																	}
																} else {
																	v256 = v253;
																	break 'b55;
																}
															}
															(v298, v299, v300) = (v232, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
															'l60: loop {
																'b74: {
																	v301 = any(&v298);
																	if v301 {
																		v306 = clt_r(v299, v66);
																		v307 = and_r(v298, v306);
																		v308 = any(&v307);
																		if v308 {
																			'b86: {
																				v315 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v299), R([vdupq_n_u32(0); 2]))), v307);
																				v316 = v315;
																				v319 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v299.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v325 = orr_r(v319, ne64(and_r(shrv64(v243, and_r(lo::<2, 4>(cat_w(v315, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v326 = and_r(v307, v325);
																				v327 = bic_r(v307, v326);
																				v328 = bic_r(v327, v208);
																				v329 = any(&v328);
																				if v329 {
																					'b92: {
																						v332 = v256;
																						v333 = and_r(v328, v332);
																						v334 = any(&v333);
																						if v334 {
																							v341 = i8010b8ba714d48ee(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v333, a0, a1, v316, v243);
																							v343 = bsl_r(v333, ceq_r(v341, R([vdupq_n_u32(0); 2])), v256);
																							v346 = v343;
																							break 'b92;
																						} else {
																							v346 = v256;
																							break 'b92;
																						}
																					}
																					v347 = v346;
																					v348 = and_r(v328, v347);
																					v349 = orr_r(v326, v348);
																					v350 = bic_r(v328, v349);
																					v351 = bic_r(v350, v208);
																					v352 = any(&v351);
																					if v352 {
																						v354 = fla(cx.fp as u64 + 13824, 4);
																						v355 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v351, a0, a1, v316, v243, v354);
																						v357 = cne_r(v355, splat(0u32 as u32));
																						v358 = and_r(v351, v357);
																						v359 = bsl_r(v358, splat(if true { u32::MAX } else { 0 }), v300);
																						v337 = v359;
																						break 'b86;
																					} else {
																						v337 = v300;
																						break 'b86;
																					}
																				} else {
																					v337 = v300;
																					break 'b86;
																				}
																			}
																			v338 = bic_r(v307, v208);
																			v339 = any(&v338);
																			if v339 {
																				v363 = bsl_r(v338, add_r(v299, splat(1u32 as u32)), v299);
																				(v298, v299, v300) = (v338, v363, v337);
																				continue 'l60;
																			} else {
																				v303 = v337;
																				break 'b74;
																			}
																		} else {
																			v303 = v300;
																			break 'b74;
																		}
																	} else {
																		v303 = v300;
																		break 'b74;
																	}
																}
																if v233 {
																	(v368, v369, v370, v371) = (v232, splat(0u32 as u32), v208, v209);
																	'l87: loop {
																		v372 = any(&v368);
																		if v372 {
																			v375 = clt_r(v369, v66);
																			v376 = and_r(v368, v375);
																			v377 = any(&v376);
																			if v377 {
																				'b110: {
																					v384 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v369), R([vdupq_n_u32(0); 2]))), v376);
																					v385 = v384;
																					v388 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v369.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v389 = cat_w(v384, R([vdupq_n_u32(0); 2]));
																					v394 = orr_r(v388, ne64(and_r(shrv64(v243, and_r(lo::<2, 4>(v389), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v395 = and_r(v376, v394);
																					v396 = bic_r(v376, v395);
																					v397 = bic_r(v396, v370);
																					v398 = any(&v397);
																					if v398 {
																						'b113: {
																							v401 = v256;
																							v402 = and_r(v397, v401);
																							v403 = any(&v402);
																							if v403 {
																								v411 = i8010b8ba714d48ee(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v402, a0, a1, v385, v243);
																								v413 = bsl_r(v402, ceq_r(v411, R([vdupq_n_u32(0); 2])), v256);
																								v416 = v413;
																								break 'b113;
																							} else {
																								v416 = v256;
																								break 'b113;
																							}
																						}
																						v417 = v416;
																						v418 = and_r(v397, v417);
																						v419 = orr_r(v395, v418);
																						v420 = bic_r(v397, v419);
																						v421 = bic_r(v420, v370);
																						v422 = any(&v421);
																						if v422 {
																							'b124: {
																								v424 = v303;
																								v425 = and_r(v421, v424);
																								v426 = any(&v425);
																								if v426 {
																									v429 = fla(cx.fp as u64 + 13824, 4);
																									v430 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v425, a0, a1, v385, v243, v429);
																									v432 = bsl_r(v425, ceq_r(v430, splat(0u32 as u32)), v303);
																									v435 = v432;
																									break 'b124;
																								} else {
																									v435 = v303;
																									break 'b124;
																								}
																							}
																							v436 = v435;
																							v437 = and_r(v421, v436);
																							v438 = orr_r(v419, v437);
																							v439 = bic_r(v421, v438);
																							v440 = bic_r(v439, v370);
																							v441 = any(&v440);
																							if v441 {
																								'b129: {
																									v443 = fla(cx.fp as u64 + 14080, 48);
																									v444 = fla(cx.fp as u64 + 15616, 48);
																									v445 = (l64(a0)[first(&v440)] as u64);
																									v447 = eq64(a0, splat64(v445 as u64));
																									v448 = bic_r(v440, v447);
																									v449 = (l64(a1)[first(&v440)] as u64);
																									v451 = eq64(a1, splat64(v449 as u64));
																									v452 = bic_r(v440, v451);
																									v453 = orr_r(v448, v452);
																									v454 = any(&v453);
																									if v454 {
																										id3cc47acf5dd4098(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, a0, a1, v385, v243);
																										v458 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v440, 48);
																										break 'b129;
																									} else {
																										id375af1f09d98c0c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v445, v449, v385, v243);
																										v462 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v440, 48);
																										break 'b129;
																									}
																								}
																								cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v440, 48);
																								v466 = fla(cx.fp as u64 + 14124, 48);
																								v467 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																								v469 = ceq_r(v467, splat(0u32 as u32));
																								v470 = and_r(v440, v469);
																								v471 = bsl_r(v470, splat(if false { u32::MAX } else { 0 }), v371);
																								v472 = orr_r(v370, v470);
																								v473 = bic_r(v440, v438);
																								v474 = bic_r(v473, v472);
																								v475 = any(&v474);
																								if v475 {
																									'b134: {
																										v477 = fla(cx.fp as u64 + 17152, 8);
																										v478 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v474, v443, v227, v239);
																										{ let i = words2(iota(0)); stj_u64(v474, v478, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																										v480 = fla(cx.fp as u64 + 17408, 8);
																										v481 = fla(cx.fp as u64 + 14088, 48);
																										v482 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																										v483 = ge64(splat64(4294967295u64 as u64), v239);
																										v486 = and_r(v483, ge64(splat64(4294967295u64 as u64), v482));
																										v487 = and_r(v474, v486);
																										v489 = shr64(mul64(v239, v482), (16u64 as u32) % 64);
																										v490 = bic_r(v474, v438);
																										v491 = bic_r(v490, v487);
																										v492 = any(&v491);
																										if v492 {
																											v496 = ge64(v239, v482);
																											v497 = bic_r(v491, v496);
																											v498 = bsl_w(v497, v482, v239);
																											v499 = bsl_w(v497, v239, v482);
																											v501 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v491, shr64(v498, (16u64 as u32) % 64), v499);
																											v502 = bsl_w(v491, v501, v489);
																											v505 = v502;
																											break 'b134;
																										} else {
																											v505 = v489;
																											break 'b134;
																										}
																									}
																									{ let i = words2(iota(0)); stj_u64(v474, v505, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v507 = fla(cx.fp as u64 + 17664, 8);
																									{ let i = words2(iota(0)); stj_u64(v474, orr_r(v243, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v389), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v511 = ifd60159c877e86e4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v474, a0, a1, v507, v477, v480);
																									v513 = ceq_r(v511, R([vdupq_n_u32(0); 2]));
																									v514 = and_r(v474, v513);
																									v515 = bsl_r(v514, splat(if false { u32::MAX } else { 0 }), v471);
																									v516 = orr_r(v472, v514);
																									v517 = bic_r(v490, v516);
																									v518 = any(&v517);
																									if v518 {
																										v520 = ld64n((cx.fp as u64 + 17664) as u64);
																										v521 = ia5cf563d24eb2cf0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v517, a3, a4, v66, v520);
																										v523 = add_r(a4, mul_r(splat(24u32 as u32), v521));
																										v524 = ld64n((cx.fp as u64 + 17152) as u64);
																										v526 = add64(a3, cat_w(v523, R([vdupq_n_u32(0); 2])));
																										v527 = lda_u64(v526, v517);
																										v529 = lt64(v524, v527);
																										v530 = and_r(v517, v529);
																										v531 = any(&v530);
																										if v531 {
																											v534 = ld64n((cx.fp as u64 + 17152) as u64);
																											sta_u64(v526, v530, v534);
																											v538 = add64(a3, cat_w(add_r(v523, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																											v539 = ld64n((cx.fp as u64 + 17408) as u64);
																											sta_u64(v538, v530, v539);
																											v543 = add64(a3, cat_w(add_r(v523, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																											v544 = ld64n((cx.fp as u64 + 17664) as u64);
																											sta_u64(v543, v530, v544);
																											v549 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v521)), R([vdupq_n_u32(0); 2])));
																											sta_u32(v549, v530, orr_r(v207, R(core::array::from_fn(|r| vshlq_u32(v369.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																											(v406, v407) = (v516, v515);
																											break 'b110;
																										} else {
																											(v406, v407) = (v516, v515);
																											break 'b110;
																										}
																									} else {
																										(v406, v407) = (v516, v515);
																										break 'b110;
																									}
																								} else {
																									(v406, v407) = (v472, v471);
																									break 'b110;
																								}
																							} else {
																								(v406, v407) = (v370, v371);
																								break 'b110;
																							}
																						} else {
																							(v406, v407) = (v370, v371);
																							break 'b110;
																						}
																					} else {
																						(v406, v407) = (v370, v371);
																						break 'b110;
																					}
																				}
																				v408 = bic_r(v376, v406);
																				v409 = any(&v408);
																				if v409 {
																					v556 = bsl_r(v408, add_r(v369, splat(1u32 as u32)), v369);
																					(v368, v369, v370, v371) = (v408, v556, v406, v407);
																					continue 'l87;
																				} else {
																					(v246, v247) = (v406, v407);
																					break 'b45;
																				}
																			} else {
																				(v246, v247) = (v370, v371);
																				break 'b45;
																			}
																		} else {
																			(v246, v247) = (v370, v371);
																			break 'b45;
																		}
																	}
																} else {
																	(v246, v247) = (v208, v209);
																	break 'b45;
																}
															}
														}
													} else {
														(v246, v247) = (v208, v209);
														break 'b45;
													}
												}
												v248 = bic_r(v219, v246);
												v249 = any(&v248);
												if v249 {
													v560 = bsl_r(v248, add_r(v207, splat(1u32 as u32)), v207);
													(v206, v207, v208, v209) = (v248, v560, v246, v247);
													continue 'l34;
												} else {
													(v212, v213) = (v246, v247);
													break 'b39;
												}
											} else {
												(v212, v213) = (v208, v209);
												break 'b39;
											}
										} else {
											(v212, v213) = (v208, v209);
											break 'b39;
										}
									}
									v214 = bic_r(v158, v212);
									v215 = any(&v214);
									if v215 {
										v563 = sub_r(v139, splat(1u32 as u32));
										v568 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v563)), R([vdupq_n_u32(0); 2]))), v214);
										v570 = eq64(v568, splat64(18446744073709551615u64 as u64));
										v571 = and_r(v214, v570);
										v572 = bsl_r(v571, splat(if false { u32::MAX } else { 0 }), v213);
										v573 = orr_r(v212, v571);
										v574 = bic_r(v214, v573);
										v575 = any(&v574);
										if v575 {
											(v580, v581, v582) = (v574, v563, splat(0u32 as u32));
											'l52: loop {
												'b63: {
													v583 = any(&v580);
													if v583 {
														v590 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v581)), R([vdupq_n_u32(0); 2])));
														v591 = lda_u32(v590, v580);
														v593 = cne_r(v591, splat(4294967295u32 as u32));
														v594 = and_r(v580, v593);
														v595 = any(&v594);
														if v595 {
															v599 = bsl_r(v594, add_r(v582, splat(1u32 as u32)), v582);
															v600 = bic_r(v594, v573);
															v601 = any(&v600);
															if v601 {
																v604 = lda_u32(v590, v600);
																v606 = bsl_r(v600, and_r(v604, splat(65535u32 as u32)), v581);
																(v580, v581, v582) = (v600, v606, v599);
																continue 'l52;
															} else {
																v585 = v599;
																break 'b63;
															}
														} else {
															v585 = v582;
															break 'b63;
														}
													} else {
														v585 = v582;
														break 'b63;
													}
												}
												(v609, v610, v611, v612) = (v574, v563, v585, splat64(0u64 as u64));
												'l69: loop {
													'b83: {
														v613 = any(&v609);
														if v613 {
															v620 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v610)), R([vdupq_n_u32(0); 2])));
															v621 = lda_u32(v620, v609);
															v623 = cne_r(v621, splat(4294967295u32 as u32));
															v624 = and_r(v609, v623);
															v625 = any(&v624);
															if v625 {
																v628 = add_r(a4, splat(114688u32 as u32));
																v629 = lda_u32(v620, v624);
																v634 = lda_u8(add64(a3, cat_w(add_r(v628, R(core::array::from_fn(|r| vshlq_u32(v629.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v624);
																v636 = bsl_r(v624, sub_r(v611, splat(1u32 as u32)), v611);
																v638 = lda_u32(add64(a1, splat64(56u64 as u64)), v624);
																sta_u8(add64(a5, cat_w(add_r(add_r(v638, splat(24u32 as u32)), v636), R([vdupq_n_u32(0); 2]))), v624, v634);
																v647 = bsl_w(v624, orr_r(v612, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v634, R([vdupq_n_u32(0); 2]))), splat(63)))), v612);
																v648 = bic_r(v624, v573);
																v649 = any(&v648);
																if v649 {
																	v652 = lda_u32(v620, v648);
																	v654 = bsl_r(v648, and_r(v652, splat(65535u32 as u32)), v610);
																	(v609, v610, v611, v612) = (v648, v654, v636, v647);
																	continue 'l69;
																} else {
																	v615 = v647;
																	break 'b83;
																}
															} else {
																v615 = v612;
																break 'b83;
															}
														} else {
															v615 = v612;
															break 'b83;
														}
													}
													'b98: {
														if v575 {
															(v657, v658) = (0u32, v585);
															'l97: loop {
																'b107: {
																	v659 = (v657 as u64);
																	v663 = eq64(and_r(shr64(v615, (v659 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v664 = and_r(v574, v663);
																	v665 = any(&v664);
																	if v665 {
																		v672 = lda_u32(add64(a1, splat64(56u64 as u64)), v664);
																		v676 = add64(a5, cat_w(add_r(add_r(v672, splat(24u32 as u32)), v658), R([vdupq_n_u32(0); 2])));
																		sta_u8(v676, v664, splat(((v657 as u8)) as u32));
																		v680 = bsl_r(v664, add_r(v658, splat(1u32 as u32)), v658);
																		v683 = v680;
																		break 'b107;
																	} else {
																		v683 = v658;
																		break 'b107;
																	}
																}
																if v575 {
																	v685 = v657.wrapping_add(1u32);
																	if v575 {
																		if ((v685 < 64u32)) {
																			(v657, v658) = (v685, v683);
																			continue 'l97;
																		} else {
																			break 'b98;
																		}
																	} else {
																		break 'b98;
																	}
																} else {
																	break 'b98;
																}
															}
														} else {
															break 'b98;
														}
													}
													v667 = bsl_r(v574, splat(if true { u32::MAX } else { 0 }), v572);
													v56 = v667;
													break 'b4;
												}
											}
										} else {
											v56 = v572;
											break 'b4;
										}
									} else {
										v56 = v213;
										break 'b4;
									}
								}
							} else {
								v56 = v156;
								break 'b4;
							}
						}
					} else {
						v56 = v133;
						break 'b4;
					}
				} else {
					v56 = v67;
					break 'b4;
				}
			}
		} else {
			v54 = if198ebef74204306(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v32, v36, a2, v41, a4, v46);
			v56 = v54;
			break 'b4;
		}
	}
	return v56;
}

/// `enc_dict`, called.
pub(super) unsafe fn id5cc24bc9ae3c538(cx: Cx, k: R<2>, a0: R<4>, a1: u32) {
	let mut v5: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: u64;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	v5 = k;
	v17 = fla(cx.fp as u64 + 8192, 64);
	v18 = add64(a0, splat64(84u64 as u64));
	v19 = lda_u32(v18, v5);
	v20 = lda_u64(a0, v5);
	v21 = fla(cx.fp as u64 + 15872, 64);
	{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15872)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 15876, 64);
	{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15876)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 15880, 64);
	{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15880)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 15884, 64);
	{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15884)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 15888, 64);
	{ let i = words2(iota(0)); stj_u32(v5, v19, |j| (((cx.fp as u64 + 15888)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 15896, 64);
	{ let i = words2(iota(0)); stj_u64(v5, v20, |j| (((cx.fp as u64 + 15896)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 15904, 64);
	{ let i = words2(iota(0)); stj_u64(v5, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15904)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 15912, 64);
	{ let i = words2(iota(0)); stj_u64(v5, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15912)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 15920, 64);
	{ let i = words2(iota(0)); stj_u64(v5, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15920)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 15928, 64);
	{ let i = words2(iota(0)); stj_u64(v5, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15928)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 17920, 64);
	cpy(at((cx.fp as u64 + 17920), iota(0), 64), at((cx.fp as u64 + 15872), iota(0), 64), &v5, 64);
	v43 = fla(cx.fp as u64 + 10240, 64);
	cpy(at((cx.fp as u64 + 10240), iota(0), 64), at((cx.fp as u64 + 17920), iota(0), 64), &v5, 64);
	cpy(at((cx.fp as u64 + 8192), iota(0), 64), at((cx.fp as u64 + 10240), iota(0), 64), &v5, 64);
	v47 = cne_r(lda_u8(add64(a0, splat64(88u64 as u64)), v5), R([vdupq_n_u32(0); 2]));
	v50 = orr_r(v47, splat(if ((a1 < 2u32)) { u32::MAX } else { 0 }));
	v51 = and_r(v5, v50);
	v52 = fla(cx.fp as u64 + 13312, 64);
	cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v51, 64);
	v54 = bic_r(v5, v51);
	v55 = any(&v54);
	if v55 {
		v59 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
		v61 = 64u32.wrapping_sub(((v59 as u32)));
		v62 = lda_u32(v18, v54);
		v63 = cat_w(v62, R([vdupq_n_u32(0); 2]));
		v68 = add64(shr64(add64(mul64(v63, splat64(((v61 as u64)) as u64)), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v69 = (a1 as u64);
		v70 = add64(a0, splat64(160u64 as u64));
		v71 = lda_u32(v70, v54);
		v76 = add64(shr64(add64(mul64(splat64(v69 as u64), cat_w(v71, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v77 = add64(v68, v76);
		v79 = lda_u64(add64(a0, splat64(240u64 as u64)), v54);
		v81 = ge64(v77, v79);
		v82 = and_r(v54, v81);
		cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v82, 64);
		v84 = orr_r(v51, v82);
		v85 = bic_r(v54, v84);
		v86 = any(&v85);
		if v86 {
			{ let i = words2(iota(0)); stj_u32(v85, splat(5u32 as u32), |j| (((cx.fp as u64 + 8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 8196, 64);
			v91 = lda_u32(v70, v85);
			{ let i = words2(iota(0)); stj_u32(v85, v91, |j| (((cx.fp as u64 + 8196)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 8200, 64);
			{ let i = words2(iota(0)); stj_u32(v85, splat(v61 as u32), |j| (((cx.fp as u64 + 8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 8204, 64);
			{ let i = words2(iota(0)); stj_u32(v85, splat(a1 as u32), |j| (((cx.fp as u64 + 8204)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8240, 64);
			{ let i = words2(iota(0)); stj_u64(v85, v68, |j| (((cx.fp as u64 + 8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v99 = fla(cx.fp as u64 + 8248, 64);
			{ let i = words2(iota(0)); stj_u64(v85, v76, |j| (((cx.fp as u64 + 8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v85, 64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `sk_decode_in`, called.
pub(super) unsafe fn id6517199d29a5f4f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<2> {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v73: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v131: bool;
	let mut v137: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v146: u64;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v210: R<2>;
	let mut v206: bool;
	let mut v171: R<2>;
	let mut v218: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v246: bool;
	let mut v309: R<4>;
	let mut v317: R<2>;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v228: u64;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v220: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v321: bool;
	let mut v315: bool;
	let mut v238: R<2>;
	let mut v259: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v275: R<4>;
	let mut v276: u64;
	let mut v279: R<4>;
	let mut v282: u64;
	let mut v285: R<4>;
	let mut v286: u64;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v353: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v412: u64;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v293: R<4>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v415: u32;
	let mut v438: bool;
	let mut v375: bool;
	let mut v417: u64;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v425: u32;
	let mut v451: R<4>;
	let mut v453: R<4>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: i64;
	let mut v387: u64;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v467: u64;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v394: R<4>;
	let mut v478: R<4>;
	'b5: {
		v11 = k;
		v37 = fla(cx.fp as u64 + 1280, 24);
		zro(at((cx.fp as u64 + 1280), iota(0), 24), &v11, 24);
		{ let i = words2(iota(0)); stj_u64(v11, splat64(a1 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words2(iota(0)); stj_u32(v11, splat(a2 as u32), |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v42 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words2(iota(0)); stj_u32(v11, splat(a3 as u32), |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v44 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words2(iota(0)); stj_u8(v11, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v46 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v37);
		v49 = cne_r(v46, splat(1u32 as u32));
		v50 = and_r(v11, v49);
		v51 = bic_r(v11, v50);
		v52 = any(&v51);
		if v52 {
			'b7: {
				v54 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
				v55 = v54;
				i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, a0);
				v57 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v57)[last(&v51)] as u64));
				if v52 {
					v63 = 0u32;
					'l6: loop {
						v64 = a0.wrapping_add(80u64);
						v66 = v64.wrapping_add(((v63 as u64)));
						v67 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
						(((v66 as u64)) as *mut u8).write_unaligned((words2(v67)[last(&v51)] as u8));
						if v52 {
							v73 = v63.wrapping_add(1u32);
							if v52 {
								if ((v73 < 256u32)) {
									v63 = v73;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v52 {
					v81 = 0u32;
					'l14: loop {
						v82 = a0.wrapping_add(336u64);
						v85 = v82.wrapping_add((((v81 as u64)).wrapping_mul(4u64)));
						v86 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
						v88 = shr64(v86, (1u64 as u32) % 64);
						(((v85 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(eor_r(v88, sub64(R([vdupq_n_u32(0); 4]), and_r(v86, splat64(1u64 as u64)))))))[last(&v51)] as i32));
						if v52 {
							v107 = v81.wrapping_add(1u32);
							if v52 {
								if ((v107 < 256u32)) {
									v81 = v107;
									continue 'l14;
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
				} else {
					break 'b15;
				}
			}
			v96 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
			v97 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v99 = ceq_r(v97, R([vdupq_n_u32(0); 2]));
			v100 = and_r(v51, v99);
			v101 = orr_r(v50, v100);
			v102 = bic_r(v51, v101);
			v103 = any(&v102);
			if v103 {
				'b30: {
					v116 = ceq_r(v55, splat(0u32 as u32));
					v117 = and_r(v102, v116);
					v118 = bic_r(v102, v116);
					v119 = any(&v117);
					if v119 {
						v123 = lt64(splat64(64u64 as u64), v96);
						v124 = and_r(v117, v123);
						v125 = orr_r(v101, v124);
						v126 = bic_r(v117, v125);
						v127 = any(&v126);
						if v127 {
							(v135, v136) = (v126, splat(0u32 as u32));
							'l31: loop {
								v137 = any(&v135);
								if v137 {
									v141 = lt64(cat_w(v136, R([vdupq_n_u32(0); 2])), v96);
									v142 = and_r(v135, v141);
									v143 = any(&v142);
									if v143 {
										v146 = a0.wrapping_add(1360u64);
										v149 = add64(splat64(v146 as u64), mul64(cat_w(v136, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
										v150 = add64(v149, splat64(0u64 as u64));
										v151 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v142, v37);
										v153 = shr64(v151, (1u64 as u32) % 64);
										{ let i = words2(v136); stj_u64(v142, eor_r(v153, sub64(R([vdupq_n_u32(0); 4]), and_r(v151, splat64(1u64 as u64)))), |j| ((0u64.wrapping_add((v146 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v159 = add64(v149, splat64(8u64 as u64));
										v160 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v142, v37);
										{ let i = words2(v136); stj_u64(v142, v160, |j| ((0u64.wrapping_add((v146 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v163 = a0.wrapping_add(16u64);
										v164 = add_r(v136, splat(1u32 as u32));
										(((v163 as u64)) as *mut u64).write_unaligned((l64(cat_w(v164, R([vdupq_n_u32(0); 2])))[last(&v142)] as u64));
										v167 = bic_r(v142, v125);
										v168 = any(&v167);
										if v168 {
											v171 = bsl_r(v167, v164, v136);
											(v135, v136) = (v167, v171);
											continue 'l31;
										} else {
											v130 = v125;
											break 'b30;
										}
									} else {
										v130 = v125;
										break 'b30;
									}
								} else {
									v130 = v125;
									break 'b30;
								}
							}
						} else {
							v130 = v125;
							break 'b30;
						}
					} else {
						v130 = v101;
						break 'b30;
					}
				}
				'b38: {
					v131 = any(&v118);
					if v131 {
						'b43: {
							v175 = ceq_r(v55, splat(1u32 as u32));
							v176 = and_r(v118, v175);
							v177 = bic_r(v118, v175);
							v178 = any(&v176);
							if v178 {
								'b47: {
									v192 = a0.wrapping_add(24u64);
									v193 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v176, v37);
									v195 = shr64(v193, (1u64 as u32) % 64);
									(((v192 as u64)) as *mut i64).write_unaligned((l64(eor_r(v195, sub64(R([vdupq_n_u32(0); 4]), and_r(v193, splat64(1u64 as u64)))))[last(&v176)] as i64));
									if ((!a4)) {
										(v216, v217) = (v176, splat(0u32 as u32));
										'l46: loop {
											'b57: {
												v218 = any(&v216);
												if v218 {
													v223 = clt_r(v217, splat(4096u32 as u32));
													v224 = and_r(v216, v223);
													v225 = any(&v224);
													if v225 {
														v228 = a0.wrapping_add(2384u64);
														{ let i = words2(v217); stj_u32(v224, splat(0u32 as u32), |j| ((0u64.wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v233 = bic_r(v224, v130);
														v234 = any(&v233);
														if v234 {
															v238 = bsl_r(v233, add_r(v217, splat(1u32 as u32)), v217);
															(v216, v217) = (v233, v238);
															continue 'l46;
														} else {
															break 'b57;
														}
													} else {
														break 'b57;
													}
												} else {
													break 'b57;
												}
											}
											v220 = bic_r(v176, v130);
											v210 = v220;
											break 'b47;
										}
									} else {
										v210 = v176;
										break 'b47;
									}
								}
								v211 = a0.wrapping_add(32u64);
								v212 = a0.wrapping_add(40u64);
								if any(&v210) { (((v212 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v210) { (((v211 as u64)) as *mut u64).write_unaligned(0u64); }
								(v241, v242, v243, v244, v245) = (v210, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v130);
								'l52: loop {
									'b66: {
										v246 = any(&v241);
										if v246 {
											v254 = lt64(v242, v96);
											v255 = and_r(v241, v254);
											v256 = any(&v255);
											if v256 {
												'b80: {
													v259 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v255, v37);
													v261 = bsl_w(v255, add64(v243, v259), v243);
													v262 = lt64(splat64(0u64 as u64), v242);
													v264 = and_r(v262, eq64(v259, splat64(0u64 as u64)));
													v267 = orr_r(v264, ge64(v261, splat64(4096u64 as u64)));
													v268 = and_r(v255, v267);
													v269 = bsl_r(v268, splat(if false { u32::MAX } else { 0 }), v244);
													v270 = orr_r(v245, v268);
													v271 = bic_r(v255, v270);
													v272 = any(&v271);
													if v272 {
														v275 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v271, v37);
														v276 = a0.wrapping_add(2384u64);
														v279 = add64(splat64(v276 as u64), mul64(v261, splat64(4u64 as u64)));
														sta_u32(v279, v271, (lo::<2, 4>(v275)));
														v282 = (((v211 as u64)) as *const u64).read_unaligned();
														(((v211 as u64)) as *mut u64).write_unaligned(v282.wrapping_add(1u64));
														v285 = mul64(v275, v275);
														v286 = (((v212 as u64)) as *const u64).read_unaligned();
														(((v212 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v286 as u64), v285))[last(&v271)] as u64));
														break 'b80;
													} else {
														break 'b80;
													}
												}
												if v272 {
													v293 = bsl_w(v271, add64(v242, splat64(1u64 as u64)), v242);
													(v241, v242, v243, v244, v245) = (v271, v293, v261, v269, v270);
													continue 'l52;
												} else {
													(v248, v249) = (v270, v269);
													break 'b66;
												}
											} else {
												(v248, v249) = (v245, v244);
												break 'b66;
											}
										} else {
											(v248, v249) = (v245, v244);
											break 'b66;
										}
									}
									v250 = bic_r(v210, v248);
									v251 = any(&v250);
									if v251 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v204, v205) = (v249, v248);
										break 'b43;
									} else {
										(v204, v205) = (v249, v248);
										break 'b43;
									}
								}
							} else {
								(v204, v205) = (splat(if false { u32::MAX } else { 0 }), v130);
								break 'b43;
							}
						}
						v206 = any(&v177);
						if v206 {
							'b61: {
								v303 = ceq_r(v55, splat(2u32 as u32));
								v304 = and_r(v177, v303);
								v305 = bic_r(v177, v303);
								v306 = any(&v304);
								if v306 {
									v309 = fla(cx.fp as u64 + 2560, 24);
									cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1280), iota(0), 24), &v304, 24);
									(v317, v318, v319, v320) = (v304, splat64(0u64 as u64), v204, v205);
									'l60: loop {
										'b77: {
											v321 = any(&v317);
											if v321 {
												v329 = lt64(v318, v96);
												v330 = and_r(v317, v329);
												v331 = any(&v330);
												if v331 {
													v334 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v330, v37);
													v335 = v334;
													v336 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v330, v37);
													v338 = v335;
													v339 = ge64s(v338, splat64((0i64 as i64) as u64));
													v344 = ceq_r(and_r(v339, lt64(v338, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
													v345 = and_r(v330, v344);
													v346 = bsl_r(v345, splat(if false { u32::MAX } else { 0 }), v319);
													v347 = orr_r(v320, v345);
													v348 = bic_r(v330, v347);
													v349 = any(&v348);
													if v349 {
														v353 = bsl_w(v348, add64(v318, splat64(1u64 as u64)), v318);
														(v317, v318, v319, v320) = (v348, v353, v346, v347);
														continue 'l60;
													} else {
														(v323, v324) = (v347, v346);
														break 'b77;
													}
												} else {
													(v323, v324) = (v320, v319);
													break 'b77;
												}
											} else {
												(v323, v324) = (v320, v319);
												break 'b77;
											}
										}
										v325 = bic_r(v304, v323);
										v326 = any(&v325);
										if v326 {
											v356 = lt64(splat64(1024u64 as u64), v96);
											v357 = v356;
											v358 = bic_r(v325, v357);
											v359 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v362 = orr_r(v356, ceq_r(v359, R([vdupq_n_u32(0); 2])));
											v363 = and_r(v325, v362);
											v364 = bsl_r(v363, splat(if false { u32::MAX } else { 0 }), v324);
											v365 = orr_r(v323, v363);
											v366 = bic_r(v325, v365);
											v367 = any(&v366);
											if v367 {
												i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0);
												(v373, v374) = (v366, splat64(0u64 as u64));
												'l95: loop {
													v375 = any(&v373);
													if v375 {
														v378 = lt64(v374, v96);
														v379 = and_r(v373, v378);
														v380 = any(&v379);
														if v380 {
															v383 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, v309);
															v384 = v383;
															v385 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, v309);
															v386 = (l64(v384)[first(&v379)] as i64);
															v387 = (l64(v385)[first(&v379)] as u64);
															i309b47aa37c9c40e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, a0, v386, v387);
															v389 = bic_r(v379, v365);
															v390 = any(&v389);
															if v390 {
																v394 = bsl_w(v389, add64(v374, splat64(1u64 as u64)), v374);
																(v373, v374) = (v389, v394);
																continue 'l95;
															} else {
																(v313, v314) = (v364, v365);
																break 'b61;
															}
														} else {
															(v313, v314) = (v364, v365);
															break 'b61;
														}
													} else {
														(v313, v314) = (v364, v365);
														break 'b61;
													}
												}
											} else {
												(v313, v314) = (v364, v365);
												break 'b61;
											}
										} else {
											(v313, v314) = (v324, v323);
											break 'b61;
										}
									}
								} else {
									(v313, v314) = (v204, v205);
									break 'b61;
								}
							}
							v315 = any(&v305);
							if v315 {
								'b87: {
									v398 = ceq_r(v55, splat(3u32 as u32));
									v399 = and_r(v305, v398);
									v400 = bic_r(v305, v398);
									v401 = any(&v399);
									if v401 {
										'b94: {
											if ((!a4)) {
												v412 = (a0 as u64);
												if v401 {
													v415 = 0u32;
													'l96: loop {
														v417 = ((v412 as u64)).wrapping_add(51536u64);
														(((v417.wrapping_add((((v415 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v401 {
															v425 = v415.wrapping_add(1u32);
															if v401 {
																if ((v425 < 8192u32)) {
																	v415 = v425;
																	continue 'l96;
																} else {
																	(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
																	break 'b94;
																}
															} else {
																(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
																break 'b94;
															}
														} else {
															(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
															break 'b94;
														}
													}
												} else {
													(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
													break 'b94;
												}
											} else {
												(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
												break 'b94;
											}
										}
										'l94: loop {
											'b105: {
												v438 = any(&v433);
												if v438 {
													v446 = lt64(v434, v96);
													v447 = and_r(v433, v446);
													v448 = any(&v447);
													if v448 {
														'b118: {
															v451 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v447, v37);
															v453 = bsl_w(v447, add64(v435, v451), v435);
															v454 = lt64(splat64(0u64 as u64), v434);
															v456 = and_r(v454, eq64(v451, splat64(0u64 as u64)));
															v459 = orr_r(v456, ge64(v453, splat64(8192u64 as u64)));
															v460 = and_r(v447, v459);
															v461 = bsl_r(v460, splat(if false { u32::MAX } else { 0 }), v436);
															v462 = orr_r(v437, v460);
															v463 = bic_r(v447, v462);
															v464 = any(&v463);
															if v464 {
																v467 = a0.wrapping_add(51536u64);
																v470 = add64(splat64(v467 as u64), mul64(v453, splat64(4u64 as u64)));
																v471 = iccfbe6c8c36888c5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v463, v37);
																sta_u32(v470, v463, (lo::<2, 4>(v471)));
																break 'b118;
															} else {
																break 'b118;
															}
														}
														if v464 {
															v478 = bsl_w(v463, add64(v434, splat64(1u64 as u64)), v434);
															(v433, v434, v435, v436, v437) = (v463, v478, v453, v461, v462);
															continue 'l94;
														} else {
															(v440, v441) = (v462, v461);
															break 'b105;
														}
													} else {
														(v440, v441) = (v437, v436);
														break 'b105;
													}
												} else {
													(v440, v441) = (v437, v436);
													break 'b105;
												}
											}
											v442 = bic_r(v399, v440);
											v443 = any(&v442);
											if v443 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v407, v408) = (v441, v440);
												break 'b87;
											} else {
												(v407, v408) = (v441, v440);
												break 'b87;
											}
										}
									} else {
										(v407, v408) = (v313, v314);
										break 'b87;
									}
								}
								v409 = bsl_r(v400, splat(if false { u32::MAX } else { 0 }), v407);
								v410 = orr_r(v408, v400);
								(v181, v182) = (v410, v409);
								break 'b38;
							} else {
								(v181, v182) = (v314, v313);
								break 'b38;
							}
						} else {
							(v181, v182) = (v205, v204);
							break 'b38;
						}
					} else {
						(v181, v182) = (v130, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v183 = bic_r(v102, v181);
				v184 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
				v185 = v184;
				v186 = and_r(v183, v185);
				v187 = ld_u32(((cx.fp as u64 + 1288)) as *const u8, iota(0), 24);
				v190 = bsl_r(v183, and_r(v184, ceq_r(v187, splat(a3 as u32))), v182);
				v61 = v190;
				break 'b5;
			} else {
				v61 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v61 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v61;
}

/// `src_item`, called.
pub(super) unsafe fn id69af0cff4198760(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v65: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v13 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v16 = fla(cx.fp as u64 + 7680, 80);
	v17 = fla(cx.fp as u64 + 10240, 80);
	i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v13 as u32));
	v19 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v23, v24, v25, v26) = (v2, splat(a1 as u32), splat(0u32 as u32), v9);
	'l1: loop {
		'b6: {
			v27 = fla(cx.fp as u64 + 7728, 80);
			v28 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v29 = fla(cx.fp as u64 + 7724, 80);
			v30 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v31 = sub_r(v28, v30);
			v32 = i664a999e4de13eee(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v16);
			v33 = add_r(v31, v32);
			v34 = clt_r(v24, v33);
			v35 = add_r(v25, splat(1u32 as u32));
			v38 = orr_r(v34, ceq_r(v35, splat(v15 as u32)));
			v39 = and_r(v23, v38);
			v40 = any(&v39);
			if v40 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned(((words2(cge_r(v24, v31))[last(&v39)] != 0) as u8));
					v44 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v44 {
						v51 = fla(cx.fp as u64 + 7696, 80);
						v52 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v53 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v55 = lda_u32(add64(v53, splat64(8u64 as u64)), v39);
						v58 = i92f389ffcc228634(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v39, v52, 0u32, sub_r(add_r(v55, v24), v31), splat(1u32 as u32), 0u64);
						v60 = lo::<2, 4>(v58);
						v65 = v60;
						break 'b7;
					} else {
						v62 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
						v63 = add_r(v62, v24);
						v65 = v63;
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words2(v65)[last(&v39)] as u32));
				v67 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v39, 80);
				v69 = orr_r(v26, v39);
				v47 = v69;
				break 'b6;
			} else {
				v47 = v26;
				break 'b6;
			}
		}
		'b10: {
			v48 = bic_r(v23, v47);
			v49 = any(&v48);
			if v49 {
				v72 = bsl_r(v48, sub_r(v24, v33), v24);
				v73 = fla(cx.fp as u64 + 7732, 80);
				v74 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
				v75 = fla(cx.fp as u64 + 13568, 80);
				i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v48, a0, v74);
				cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v48, 80);
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v48, 80);
				v81 = v72;
				break 'b10;
			} else {
				v81 = v24;
				break 'b10;
			}
		}
		if v49 {
			v83 = bsl_r(v48, v35, v25);
			if v49 {
				(v23, v24, v25, v26) = (v48, v81, v83, v47);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_count_items`'s chunk of every lane.
pub(super) unsafe fn id6d0ba8d992f307b(cx: Cx) {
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
	ieb5043beda344196(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_of`, called.
pub(super) unsafe fn id6fb7d4026ccd2f3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v23: R<4>;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = fla(cx.fp as u64 + 12544, 360);
		v16 = fla(cx.fp as u64 + 24064, 248);
		i81b40c7811845cb2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
		v18 = fla(cx.fp as u64 + 61440, 248);
		cpy(at((cx.fp as u64 + 24064), iota(0), 248), at((cx.fp as u64 + 61440), iota(0), 248), &v1, 248);
		cpy(at((cx.fp as u64 + 12544), iota(0), 360), at((cx.fp as u64 + 24064), iota(0), 248), &v1, 248);
		cpy(at((cx.fp as u64 + 12544).wrapping_add(248u64), iota(0), 360), [(a3 as u64); 8], &v1, 104);
		v23 = fla(cx.fp as u64 + 12896, 360);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	{ let i = words2(iota(0)); stj_u32(v1, splat(v30 as u32), |j| (((cx.fp as u64 + 12896)).wrapping_add(i[j] as u64 * 360)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 32256, 360);
	cpy(at((cx.fp as u64 + 32256), iota(0), 360), at((cx.fp as u64 + 12544), iota(0), 360), &v1, 360);
	return ;
}

/// `delta_begin_runs`, called.
pub(super) unsafe fn id7434d327b2510db(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v23: R<2>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = i7a039a4fa7a0277e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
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
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i8760d7083dbadf09(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `delta_batch_out`'s chunk of every lane.
pub(super) unsafe fn id78681cdb03f5532(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ie97398dbaf76e747(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `order_passes_again_inner`, called.
pub(super) unsafe fn id7894378a6961756(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v43: u32;
	let mut v45: u32;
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
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v86: u64;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v167: R<2>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v43 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66) = (v60, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v67 = any(&v65);
				if v67 {
					v71 = clt_r(v66, splat(v45 as u32));
					v72 = and_r(v65, v71);
					v73 = any(&v72);
					if v73 {
						'b13: {
							v79 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v81 = mul64(cat_w(v79, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v82 = add64(splat64(a4 as u64), v81);
							v83 = add64(splat64(a5 as u64), v81);
							v86 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v87 = add64(v82, splat64(v86 as u64));
							v88 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))) as *const u8, ix_on(v72, v79), 4);
							v89 = ceq_r(v88, splat(0u32 as u32));
							v90 = v89;
							v91 = bic_r(v72, v90);
							v92 = any(&v91);
							if v92 {
								v96 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v91, v79), 4);
								v97 = cne_r(v96, splat(0u32 as u32));
								v98 = v97;
								v99 = bic_r(v91, v98);
								v101 = ld_u32(base_on(&v99, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v99, v79), 4);
								v104 = bsl_r(v91, orr_r(v97, cne_r(v101, splat(0u32 as u32))), v89);
								v107 = v104;
								break 'b13;
							} else {
								v107 = v89;
								break 'b13;
							}
						}
						'b16: {
							v108 = v107;
							v109 = and_r(v72, v108);
							v110 = any(&v109);
							if v110 {
								v112 = (l64(v82)[first(&v109)] as u64);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v112, a3, 0u32);
								v116 = v109;
								break 'b16;
							} else {
								v116 = v35;
								break 'b16;
							}
						}
						'b21: {
							v117 = bic_r(v72, v116);
							v118 = bic_r(v117, v59);
							v119 = any(&v118);
							if v119 {
								'b22: {
									v124 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v127 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 2])));
									v128 = (l64(v124)[first(&v118)] as u64);
									v129 = (l64(v127)[first(&v118)] as u64);
									v130 = (l64(v82)[first(&v118)] as u64);
									v131 = (l64(v83)[first(&v118)] as u64);
									v132 = iba9ffb7ec55dcb6b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v51, v128, v129, a3, v130, v131);
									v133 = v132;
									v134 = bic_r(v118, v133);
									{ let i = words2(v79); stj_u32(v118, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v137 = and_r(v118, v133);
									v138 = any(&v137);
									if v138 {
										v146 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v147 = add64(v82, splat64(v146 as u64));
										v148 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v137, v79), 4);
										{ let i = words2(v79); stj_u32(v137, add_r(v148, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v138 {
										v154 = (l64(v124)[first(&v137)] as u64);
										v155 = (l64(v127)[first(&v137)] as u64);
										v156 = (l64(v82)[first(&v137)] as u64);
										v157 = (l64(v83)[first(&v137)] as u64);
										v158 = ib81207fa50c8e081(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v51, v154, v155, a3, v156, v157);
										v161 = v158;
										break 'b27;
									} else {
										v161 = splat(v43 as u32);
										break 'b27;
									}
								}
								v163 = (words2(bsl_r(v134, splat(0u32 as u32), v161))[first(&v118)] as u32);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v130, a3, v163);
								break 'b21;
							} else {
								break 'b21;
							}
						}
						v141 = bic_r(v72, v59);
						v142 = any(&v141);
						if v142 {
							v167 = bsl_r(v141, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v141, v167);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			if v61 {
				i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wave_semi_count`'s chunk of every lane.
pub(super) unsafe fn id79a589c9efb4989(cx: Cx) {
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
	ic29f03ab89760568(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `anti_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn id79b97004b92f9a3(cx: Cx) {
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
	ib85460f0cc27e221(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `atom_hash`, called.
pub(super) unsafe fn id79fbf3844473fd1(cx: Cx, k: R<2>, a0: u64) -> R<4> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v94: R<4>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	v2 = k;
	v12 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla(cx.fp as u64 + 1280, 4);
	{ let i = words2(iota(0)); stj_u32(v2, splat(v14 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla(cx.fp as u64 + 1536, 4);
				v32 = i68c13b0f5aa23acc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, splat64(a0 as u64), v15, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 1536)) as *const u32).add(4 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v88 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v94;
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe fn id7ba95b33cf9e2ee(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: R<2>;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ia8d5a36cddb32a8e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		if ((v20 == 0u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v24 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19, a4);
			v28 = (((a0.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a1, splat(v28 as u32));
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `consolidate_seal_items_inner`, called.
pub(super) unsafe fn id7d2373565bd7ffe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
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

