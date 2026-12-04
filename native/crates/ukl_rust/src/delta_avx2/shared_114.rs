//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if37cc647a2fd5472(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	v2 = k;
	v8 = 0u32;
	(v16, v17, v18, v19, v20, v21, v22, v23) = (v2, splat(0u32 as u32), splat(v8 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v24 = any(&v16);
			if v24 {
				v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v16);
				v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v16);
				v45 = bsl_r(v16, v44, v18);
				v46 = clt_r(v17, v45);
				v49 = and_r(v46, clt_r(v19, splat(2u32 as u32)));
				v50 = and_r(v16, v49);
				v51 = any(&v50);
				if v51 {
					'b11: {
						v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v50);
						v56 = i6956365a51d6442f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v50, v55, a2, v17);
						v57 = ceq_r(v56, splat(4294967295u32 as u32));
						v58 = v57;
						v59 = bic_r(v50, v58);
						v60 = any(&v59);
						if v60 {
							v63 = (words1(v17)[first(&v59)] as u32);
							v64 = iaf2b2c7ea8227320(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v59, a0, a1, v63);
							v66 = bsl_r(v59, ceq_r(v64, R([vdupq_n_u32(0); 1])), v57);
							v69 = v66;
							break 'b11;
						} else {
							v69 = v57;
							break 'b11;
						}
					}
					'b17: {
						v70 = v69;
						v71 = and_r(v50, v70);
						v72 = bic_r(v50, v71);
						v73 = any(&v72);
						if v73 {
							'b18: {
								v76 = ceq_r(v19, splat(0u32 as u32));
								v77 = and_r(v72, v76);
								v78 = bic_r(v72, v76);
								v79 = any(&v77);
								if v79 {
									v88 = bsl_r(v77, v56, v20);
									v89 = (words1(v17)[first(&v77)] as u32);
									v90 = id8fb2db236efa27a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v77, a0, a1, v89);
									v91 = bsl_w(v77, v90, v21);
									(v94, v95) = (v88, v91);
									break 'b18;
								} else {
									(v94, v95) = (v20, v21);
									break 'b18;
								}
							}
							'b23: {
								v96 = any(&v78);
								if v96 {
									v98 = bsl_r(v78, v56, v22);
									v99 = (words1(v17)[first(&v78)] as u32);
									v100 = id8fb2db236efa27a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v78, a0, a1, v99);
									v101 = bsl_w(v78, v100, v23);
									(v104, v105) = (v98, v101);
									break 'b23;
								} else {
									(v104, v105) = (v22, v23);
									break 'b23;
								}
							}
							v107 = bsl_r(v72, add_r(v19, splat(1u32 as u32)), v19);
							(v82, v83, v84, v85, v86) = (v107, v94, v95, v104, v105);
							break 'b17;
						} else {
							(v82, v83, v84, v85, v86) = (v19, v20, v21, v22, v23);
							break 'b17;
						}
					}
					if v51 {
						v110 = bsl_r(v50, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19, v20, v21, v22, v23) = (v50, v110, v45, v82, v83, v84, v85, v86);
						continue 'l1;
					} else {
						(v26, v27, v28, v29, v30) = (v82, v83, v85, v84, v86);
						break 'b6;
					}
				} else {
					(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
					break 'b6;
				}
			} else {
				(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
				break 'b6;
			}
		}
		'b12: {
			v31 = fla(cx.fp as u64 + 11008, 368);
			v32 = fla(cx.fp as u64 + 22784, 368);
			v33 = (l64(a0)[first(&v2)] as u64);
			v35 = eq64(a0, splat64(v33 as u64));
			v36 = bic_r(v2, v35);
			v37 = any(&v36);
			if v37 {
				ica5e9f028ba781f4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
				v114 = fla(cx.fp as u64 + 64512, 368);
				cpy(at((cx.fp as u64 + 22784), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v2, 368);
				break 'b12;
			} else {
				ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, v33, a3);
				v118 = fla(cx.fp as u64 + 64512, 368);
				cpy(at((cx.fp as u64 + 22784), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v2, 368);
				break 'b12;
			}
		}
		cpy(at((cx.fp as u64 + 11008), iota(0), 368), at((cx.fp as u64 + 22784), iota(0), 368), &v2, 368);
		v122 = fla(cx.fp as u64 + 11312, 368);
		{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64 + 11312)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v124 = fla(cx.fp as u64 + 11288, 368);
		v125 = cat_w(v27, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v125, shl64(cat_w(v28, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11288)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v130 = fla(cx.fp as u64 + 11272, 368);
		{ let i = words1(iota(0)); stj_u64(v2, v29, |j| (((cx.fp as u64 + 11272)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v132 = fla(cx.fp as u64 + 11280, 368);
		{ let i = words1(iota(0)); stj_u64(v2, v30, |j| (((cx.fp as u64 + 11280)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v134 = fla(cx.fp as u64 + 34816, 368);
		cpy(at((cx.fp as u64 + 34816), iota(0), 368), at((cx.fp as u64 + 11008), iota(0), 368), &v2, 368);
		return ;
	}
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if38850799fdec554(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v28: i32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v283: u64;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v335: bool;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v350: u64;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v355: R<1>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v182: bool;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v478: bool;
	let mut v530: u64;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v367: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v206: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v391: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v548: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v566: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v630: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v655: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v669: bool;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v612: R<1>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v785: bool;
	let mut v695: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v803: R<1>;
	let mut v715: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v726: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v733: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v836: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v753: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v858: R<1>;
	let mut v775: R<1>;
	'b5: {
		v3 = k;
		v12 = 0u32;
		v28 = 0i32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i68ce97a30c8804fe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = ib0b06d8304c1402d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v12 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v126 = and_r(v116, ceq_r(v123, splat(4294967295u32 as u32)));
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b29: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v135, a0, v123);
									v143 = v140;
									break 'b29;
								} else {
									v143 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b41: {
								v144 = bsl_r(v136, splat(0u32 as u32), v143);
								v145 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v33, v79, v44);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v149 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v130, v150);
								v152 = any(&v151);
								if v152 {
									v154 = (((v68 as u64)) as *const u32).read_unaligned();
									v161 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v164 = bsl_r(v151, splat(if ((((v161 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v149);
									v167 = v164;
									break 'b41;
								} else {
									v167 = v149;
									break 'b41;
								}
							}
							v168 = fla(cx.fp as u64 + 12288, 368);
							v169 = fla(cx.fp as u64 + 24064, 368);
							iedc581251d5ceedd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, a0, a1, v44, v78);
							v171 = fla(cx.fp as u64 + 71680, 368);
							cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v130, 368);
							cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v130, 368);
							ie8b2a6866d850d92(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, splat64(a0 as u64), v168, v44, v145);
							v175 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v168);
							(v177, v178, v179, v180, v181) = (v130, v175, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b62: {
									v182 = any(&v177);
									if v182 {
										v191 = cne_r(v178, splat(4294967295u32 as u32));
										v192 = and_r(v177, v191);
										v193 = any(&v192);
										if v193 {
											'b81: {
												v196 = and_r(v192, v134);
												v197 = any(&v196);
												if v197 {
													'b87: {
														v200 = cge_r(v178, v144);
														v201 = v200;
														v202 = bic_r(v196, v201);
														v203 = any(&v202);
														if v203 {
															v213 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v202, a0, v123, v178);
															v215 = bsl_r(v202, ceq_r(v213, R([vdupq_n_u32(0); 1])), v200);
															v218 = v215;
															break 'b87;
														} else {
															v218 = v200;
															break 'b87;
														}
													}
													v219 = bsl_r(v196, v218, v116);
													v206 = v219;
													break 'b81;
												} else {
													v206 = v116;
													break 'b81;
												}
											}
											'b98: {
												v207 = v206;
												v208 = and_r(v192, v207);
												v209 = bic_r(v192, v208);
												v210 = bic_r(v209, v179);
												v211 = any(&v210);
												if v211 {
													v221 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, a0, a1, v44, v78, v178);
													v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
													v224 = and_r(v210, v223);
													v225 = orr_r(v208, v224);
													v226 = bic_r(v210, v225);
													v227 = bic_r(v226, v179);
													v228 = any(&v227);
													if v228 {
														'b115: {
															v237 = cne_r(v145, splat(4294967295u32 as u32));
															v238 = v237;
															v239 = and_r(v227, v238);
															v240 = any(&v239);
															if v240 {
																v243 = i4522e4565768779d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v239, a0, v33, v79, v44, v145, v78, v178, v167);
																v245 = bsl_r(v239, ceq_r(v243, R([vdupq_n_u32(0); 1])), v237);
																v248 = v245;
																break 'b115;
															} else {
																v248 = v237;
																break 'b115;
															}
														}
														v249 = v248;
														v250 = and_r(v227, v249);
														v251 = orr_r(v225, v250);
														v252 = bic_r(v227, v251);
														v253 = bic_r(v252, v179);
														v254 = any(&v253);
														if v254 {
															v256 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v253, splat64(a0 as u64), a1, v178, splat((1i64 as i32) as u32), splat64(a3 as u64), splat(a4 as u32), v180);
															v257 = bsl_r(v253, v256, v180);
															if a2 {
																v260 = bsl_r(v253, v256, v181);
																v261 = orr_r(v179, v253);
																(v231, v232, v233) = (v261, v257, v260);
																break 'b98;
															} else {
																(v231, v232, v233) = (v179, v257, v181);
																break 'b98;
															}
														} else {
															(v231, v232, v233) = (v179, v180, v181);
															break 'b98;
														}
													} else {
														(v231, v232, v233) = (v179, v180, v181);
														break 'b98;
													}
												} else {
													(v231, v232, v233) = (v179, v180, v181);
													break 'b98;
												}
											}
											v234 = bic_r(v192, v231);
											v235 = any(&v234);
											if v235 {
												v264 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v234, v168);
												v265 = bsl_r(v234, v264, v178);
												(v177, v178, v179, v180, v181) = (v234, v265, v231, v232, v233);
												continue 'l47;
											} else {
												(v184, v185, v186) = (v231, v232, v233);
												break 'b62;
											}
										} else {
											(v184, v185, v186) = (v179, v180, v181);
											break 'b62;
										}
									} else {
										(v184, v185, v186) = (v179, v180, v181);
										break 'b62;
									}
								}
								v187 = bic_r(v130, v184);
								v188 = any(&v187);
								if v188 {
									'b90: {
										v269 = cne_r(v145, splat(4294967295u32 as u32));
										v270 = and_r(v187, v269);
										v271 = bic_r(v187, v269);
										v272 = any(&v270);
										if v272 {
											v275 = i8e09bb6074c61e20(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v270, a0, a1, v145, a2, a3, a4, v185);
											v278 = v275;
											break 'b90;
										} else {
											v278 = splat(v12 as u32);
											break 'b90;
										}
									}
									v280 = bsl_r(v187, bsl_r(v271, v185, v278), v186);
									v281 = orr_r(v184, v187);
									(v87, v88, v89) = (v281, v280, v185);
									break 'b8;
								} else {
									(v87, v88, v89) = (v184, v186, v185);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v283 = a0.wrapping_add(208u64);
					v284 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v90, v33, v283, v44);
					v286 = cne_r(v284, splat(4294967295u32 as u32));
					v287 = and_r(v90, v286);
					v288 = any(&v287);
					if v288 {
						v291 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 8], &v287, 48);
						v293 = fla(cx.fp as u64 + 36872, 48);
						v294 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
						v299 = lda_u32(add64(v294, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v284)), R([vdupq_n_u32(0); 1]))), v287);
						v300 = i9dc485016827809b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v287, v283, v284);
						v302 = cge_r(v299, v300);
						v303 = and_r(v287, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v88);
						v305 = orr_r(v87, v303);
						v306 = bic_r(v287, v305);
						v307 = any(&v306);
						if v307 {
							v316 = fla(cx.fp as u64 + 42496, 48);
							cpy(at((cx.fp as u64 + 42496), iota(0), 48), [(v283 as u64); 8], &v306, 48);
							v318 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
							v319 = fla(cx.fp as u64 + 42520, 48);
							v320 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
							v325 = lda_u32(add64(v318, mul64(cat_w(add_r(v320, v284), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v306);
							v326 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v306, a0, v325);
							(v329, v330, v331, v332, v333, v334) = (v306, v299, v305, splat(v28 as u32), v89, v304);
							'l26: loop {
								'b38: {
									v335 = any(&v329);
									if v335 {
										v345 = clt_r(v330, v300);
										v346 = and_r(v329, v345);
										v347 = any(&v346);
										if v347 {
											'b48: {
												v350 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, a0);
												if ((v350 != 0u64)) {
													{ let b = bits(&v346); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v350.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v358 = i4f4d7e2d0469adf5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, splat64(a0 as u64), a1, v326, v330);
												v360 = ceq_r(v358, R([vdupq_n_u32(0); 1]));
												v361 = and_r(v346, v360);
												v362 = bic_r(v346, v361);
												v363 = bic_r(v362, v331);
												v364 = any(&v363);
												if v364 {
													v367 = lda_u64(add64(v326, splat64(600u64 as u64)), v363);
													v373 = lda_u32(add64(v326, add64(v367, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 1])))), v363);
													v374 = bsl_r(v363, v373, v332);
													v375 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v363, splat64(a0 as u64), a1, v330, v374, splat64(a3 as u64), splat(a4 as u32), v333);
													v376 = bsl_r(v363, v375, v333);
													if a2 {
														v386 = bsl_r(v363, v375, v334);
														v387 = orr_r(v331, v363);
														(v379, v380, v381, v382) = (v387, v374, v376, v386);
														break 'b65;
													} else {
														(v379, v380, v381, v382) = (v331, v374, v376, v334);
														break 'b65;
													}
												} else {
													(v379, v380, v381, v382) = (v331, v332, v333, v334);
													break 'b65;
												}
											}
											v383 = bic_r(v346, v379);
											v384 = any(&v383);
											if v384 {
												v391 = bsl_r(v383, add_r(v330, splat(1u32 as u32)), v330);
												(v329, v330, v331, v332, v333, v334) = (v383, v391, v379, v380, v381, v382);
												continue 'l26;
											} else {
												(v337, v338, v339) = (v379, v381, v382);
												break 'b38;
											}
										} else {
											(v337, v338, v339) = (v331, v333, v334);
											break 'b38;
										}
									} else {
										(v337, v338, v339) = (v331, v333, v334);
										break 'b38;
									}
								}
								v340 = bic_r(v306, v337);
								v341 = bsl_r(v340, v338, v339);
								v342 = orr_r(v337, v340);
								(v310, v311, v312) = (v342, v341, v338);
								break 'b23;
							}
						} else {
							(v310, v311, v312) = (v305, v304, v89);
							break 'b23;
						}
					} else {
						(v310, v311, v312) = (v87, v88, v89);
						break 'b23;
					}
				}
				v313 = bic_r(v90, v310);
				v314 = any(&v313);
				if v314 {
					v394 = fla(cx.fp as u64 + 36864, 48);
					cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 8], &v313, 48);
					v396 = fla(cx.fp as u64 + 36896, 48);
					v397 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
					v398 = cle_r(v397, splat(1u32 as u32));
					v399 = v398;
					v400 = bic_r(v313, v399);
					v401 = fla(cx.fp as u64 + 36900, 48);
					v402 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
					v406 = ceq_r(orr_r(v398, ceq_r(v402, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v407 = and_r(v313, v406);
					v408 = bsl_r(v407, splat(0u32 as u32), v311);
					v409 = orr_r(v310, v407);
					v410 = bic_r(v313, v409);
					v411 = any(&v410);
					if v411 {
						'b46: {
							v414 = mul_r(splat(8u32 as u32), v44);
							v417 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v414, splat(2u32 as u32))));
							v420 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v410, v417), 1);
							v423 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v414, splat(3u32 as u32))));
							v426 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v410, v423), 1);
							v427 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0, v420);
							v428 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v410, v51), 1);
							v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v433 = bic_r(v410, v432);
							v435 = bsl_r(v433, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v436 = i5e45011100079735(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0);
							v437 = v435;
							v438 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v437, splat(if v436 { u32::MAX } else { 0 }));
							v439 = sub_r(R([vdupq_n_u32(0); 1]), v437);
							v440 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v439, splat(if v436 { u32::MAX } else { 0 }));
							v442 = ceq_r(v426, splat(4294967295u32 as u32));
							v443 = and_r(v410, v442);
							v444 = any(&v443);
							if v444 {
								v447 = ceq_r(v420, splat(4294967295u32 as u32));
								v450 = orr_r(v447, ceq_r(v440, R([vdupq_n_u32(0); 1])));
								v451 = and_r(v443, v450);
								v452 = bsl_r(v451, splat(0u32 as u32), v408);
								v453 = orr_r(v409, v451);
								v454 = bic_r(v443, v453);
								v455 = any(&v454);
								if v455 {
									v464 = fla(cx.fp as u64 + 12544, 368);
									v465 = fla(cx.fp as u64 + 24320, 368);
									ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0, v420);
									v467 = fla(cx.fp as u64 + 54784, 368);
									cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v454, 368);
									cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v454, 368);
									v470 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v464);
									(v473, v474, v475, v476, v477) = (v454, v470, v453, v312, v452);
									'l49: loop {
										'b68: {
											v478 = any(&v473);
											if v478 {
												v488 = cne_r(v474, splat(4294967295u32 as u32));
												v489 = and_r(v473, v488);
												v490 = any(&v489);
												if v490 {
													'b84: {
														v493 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v489, a0, a1, v44, v420, v474);
														v494 = ceq_r(v493, R([vdupq_n_u32(0); 1]));
														v495 = v494;
														v496 = bic_r(v489, v495);
														v497 = any(&v496);
														if v497 {
															v500 = id2ed523e3c9f4f8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v496, a0, a1, v44, v474, (-1i64 as i32));
															v502 = bsl_r(v496, ceq_r(v500, R([vdupq_n_u32(0); 1])), v494);
															v505 = v502;
															break 'b84;
														} else {
															v505 = v494;
															break 'b84;
														}
													}
													'b101: {
														v506 = v505;
														v507 = and_r(v489, v506);
														v508 = bic_r(v489, v507);
														v509 = bic_r(v508, v475);
														v510 = any(&v509);
														if v510 {
															v512 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v509, splat64(a0 as u64), a1, v474, v439, splat64(a3 as u64), splat(a4 as u32), v476);
															v513 = bsl_r(v509, v512, v476);
															if a2 {
																v522 = bsl_r(v509, v512, v477);
																v523 = orr_r(v475, v509);
																(v516, v517, v518) = (v523, v513, v522);
																break 'b101;
															} else {
																(v516, v517, v518) = (v475, v513, v477);
																break 'b101;
															}
														} else {
															(v516, v517, v518) = (v475, v476, v477);
															break 'b101;
														}
													}
													v519 = bic_r(v489, v516);
													v520 = any(&v519);
													if v520 {
														v526 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v519, v464);
														v527 = bsl_r(v519, v526, v474);
														(v473, v474, v475, v476, v477) = (v519, v527, v516, v517, v518);
														continue 'l49;
													} else {
														(v480, v481, v482) = (v516, v517, v518);
														break 'b68;
													}
												} else {
													(v480, v481, v482) = (v475, v476, v477);
													break 'b68;
												}
											} else {
												(v480, v481, v482) = (v475, v476, v477);
												break 'b68;
											}
										}
										v483 = bic_r(v454, v480);
										v484 = bsl_r(v483, v481, v482);
										v485 = orr_r(v480, v483);
										(v458, v459, v460) = (v485, v481, v484);
										break 'b46;
									}
								} else {
									(v458, v459, v460) = (v453, v312, v452);
									break 'b46;
								}
							} else {
								(v458, v459, v460) = (v409, v312, v408);
								break 'b46;
							}
						}
						v461 = bic_r(v410, v458);
						v462 = any(&v461);
						if v462 {
							'b69: {
								v530 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v461, a0);
								v531 = v438;
								v532 = and_r(v461, v531);
								v533 = bic_r(v461, v531);
								v534 = any(&v532);
								if v534 {
									v537 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v532, a0, v426);
									v540 = v537;
									break 'b69;
								} else {
									v540 = splat(v12 as u32);
									break 'b69;
								}
							}
							v541 = bsl_r(v533, v427, v540);
							(v543, v544, v545, v546, v547) = (v461, v427, v458, v459, v460);
							'l78: loop {
								'b95: {
									v548 = any(&v543);
									if v548 {
										v557 = clt_r(v544, v541);
										v558 = and_r(v543, v557);
										v559 = any(&v558);
										if v559 {
											'b112: {
												if ((v530 != 0u64)) {
													{ let b = bits(&v558); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b112;
												} else {
													break 'b112;
												}
											}
											'b121: {
												v569 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v558, a0, v426, v544);
												v570 = ceq_r(v569, R([vdupq_n_u32(0); 1]));
												v571 = v570;
												v572 = bic_r(v558, v571);
												v573 = any(&v572);
												if v573 {
													v575 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v572, a0, a1, v44, v426, v544);
													v577 = bsl_r(v572, ceq_r(v575, R([vdupq_n_u32(0); 1])), v570);
													v580 = v577;
													break 'b121;
												} else {
													v580 = v570;
													break 'b121;
												}
											}
											'b131: {
												v581 = v580;
												v582 = bic_r(v558, v581);
												v583 = any(&v582);
												if v583 {
													v585 = id2ed523e3c9f4f8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v582, a0, a1, v44, v544, (1i64 as i32));
													v587 = bsl_r(v582, ceq_r(v585, R([vdupq_n_u32(0); 1])), v580);
													v590 = v587;
													break 'b131;
												} else {
													v590 = v580;
													break 'b131;
												}
											}
											'b140: {
												v591 = v590;
												v592 = and_r(v558, v591);
												v593 = bic_r(v558, v592);
												v594 = bic_r(v593, v545);
												v595 = any(&v594);
												if v595 {
													v597 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v594, splat64(a0 as u64), a1, v544, v437, splat64(a3 as u64), splat(a4 as u32), v546);
													v598 = bsl_r(v594, v597, v546);
													if a2 {
														v607 = bsl_r(v594, v597, v547);
														v608 = orr_r(v545, v594);
														(v601, v602, v603) = (v608, v598, v607);
														break 'b140;
													} else {
														(v601, v602, v603) = (v545, v598, v547);
														break 'b140;
													}
												} else {
													(v601, v602, v603) = (v545, v546, v547);
													break 'b140;
												}
											}
											v604 = bic_r(v558, v601);
											v605 = any(&v604);
											if v605 {
												v612 = bsl_r(v604, add_r(v544, splat(1u32 as u32)), v544);
												(v543, v544, v545, v546, v547) = (v604, v612, v601, v602, v603);
												continue 'l78;
											} else {
												(v550, v551, v552) = (v601, v602, v603);
												break 'b95;
											}
										} else {
											(v550, v551, v552) = (v545, v546, v547);
											break 'b95;
										}
									} else {
										(v550, v551, v552) = (v545, v546, v547);
										break 'b95;
									}
								}
								v553 = bic_r(v461, v550);
								v554 = any(&v553);
								if v554 {
									v615 = ceq_r(v420, splat(4294967295u32 as u32));
									v618 = orr_r(v615, ceq_r(v440, R([vdupq_n_u32(0); 1])));
									v619 = and_r(v553, v618);
									v620 = bsl_r(v619, v551, v552);
									v621 = orr_r(v550, v619);
									v622 = bic_r(v553, v621);
									v623 = any(&v622);
									if v623 {
										(v628, v629) = (v622, v426);
										'l118: loop {
											'b130: {
												v630 = any(&v628);
												if v630 {
													v637 = cne_r(v629, splat(4294967295u32 as u32));
													v640 = and_r(v637, cne_r(v629, v420));
													v641 = and_r(v628, v640);
													v642 = any(&v641);
													if v642 {
														v645 = fla(cx.fp as u64 + 13056, 80);
														i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v641, a0, v629);
														v647 = fla(cx.fp as u64 + 45568, 80);
														cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v641, 80);
														v650 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v651 = bsl_r(v641, v650, v629);
														v652 = bic_r(v641, v621);
														(v628, v629) = (v652, v651);
														continue 'l118;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b137: {
												v633 = ceq_r(v629, v420);
												v634 = and_r(v622, v633);
												v635 = any(&v634);
												if v635 {
													v655 = bsl_r(v634, v426, v629);
													(v664, v665, v666, v667, v668) = (v634, v655, v621, v551, v620);
													'l136: loop {
														'b149: {
															v669 = any(&v664);
															if v669 {
																v676 = cne_r(v665, v420);
																v677 = and_r(v664, v676);
																v678 = any(&v677);
																if v678 {
																	v681 = fla(cx.fp as u64 + 13056, 80);
																	v682 = fla(cx.fp as u64 + 15616, 80);
																	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, a0, v665);
																	v684 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v677, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v677, 80);
																	v687 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, v681);
																	(v690, v691, v692, v693, v694) = (v677, splat(0u32 as u32), v666, v667, v668);
																	'l151: loop {
																		'b161: {
																			v695 = any(&v690);
																			if v695 {
																				v706 = clt_r(v691, v687);
																				v707 = and_r(v690, v706);
																				v708 = any(&v707);
																				if v708 {
																					'b167: {
																						if ((v530 != 0u64)) {
																							{ let b = bits(&v707); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b167;
																						} else {
																							break 'b167;
																						}
																					}
																					'b173: {
																						v718 = i4eeaf5e46843e7bc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v707, splat64(a0 as u64), v681, v691);
																						v719 = ceq_r(v718, splat(4294967295u32 as u32));
																						v721 = orr_r(v719, cge_r(v718, v427));
																						v722 = v721;
																						v723 = bic_r(v707, v722);
																						v724 = any(&v723);
																						if v724 {
																							v726 = fla(cx.fp as u64 + 13108, 80);
																							v727 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																							v728 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v723, a0, v727, v718);
																							v730 = bsl_r(v723, ceq_r(v728, R([vdupq_n_u32(0); 1])), v721);
																							v733 = v730;
																							break 'b173;
																						} else {
																							v733 = v721;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v734 = v733;
																						v735 = bic_r(v707, v734);
																						v736 = any(&v735);
																						if v736 {
																							v738 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v735, a0, a1, v44, v420, v718);
																							v740 = bsl_r(v735, ceq_r(v738, R([vdupq_n_u32(0); 1])), v733);
																							v743 = v740;
																							break 'b179;
																						} else {
																							v743 = v733;
																							break 'b179;
																						}
																					}
																					'b185: {
																						v744 = v743;
																						v745 = bic_r(v707, v744);
																						v746 = any(&v745);
																						if v746 {
																							v748 = id2ed523e3c9f4f8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v745, a0, a1, v44, v718, (-1i64 as i32));
																							v750 = bsl_r(v745, ceq_r(v748, R([vdupq_n_u32(0); 1])), v743);
																							v753 = v750;
																							break 'b185;
																						} else {
																							v753 = v743;
																							break 'b185;
																						}
																					}
																					'b195: {
																						v754 = v753;
																						v755 = and_r(v707, v754);
																						v756 = bic_r(v707, v755);
																						v757 = bic_r(v756, v692);
																						v758 = any(&v757);
																						if v758 {
																							v760 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v757, splat64(a0 as u64), a1, v718, v439, splat64(a3 as u64), splat(a4 as u32), v693);
																							v761 = bsl_r(v757, v760, v693);
																							if a2 {
																								v770 = bsl_r(v757, v760, v694);
																								v771 = orr_r(v692, v757);
																								(v764, v765, v766) = (v771, v761, v770);
																								break 'b195;
																							} else {
																								(v764, v765, v766) = (v692, v761, v694);
																								break 'b195;
																							}
																						} else {
																							(v764, v765, v766) = (v692, v693, v694);
																							break 'b195;
																						}
																					}
																					v767 = bic_r(v707, v764);
																					v768 = any(&v767);
																					if v768 {
																						v775 = bsl_r(v767, add_r(v691, splat(1u32 as u32)), v691);
																						(v690, v691, v692, v693, v694) = (v767, v775, v764, v765, v766);
																						continue 'l151;
																					} else {
																						(v697, v698, v699) = (v764, v765, v766);
																						break 'b161;
																					}
																				} else {
																					(v697, v698, v699) = (v692, v693, v694);
																					break 'b161;
																				}
																			} else {
																				(v697, v698, v699) = (v692, v693, v694);
																				break 'b161;
																			}
																		}
																		v700 = bic_r(v677, v697);
																		v701 = fla(cx.fp as u64 + 13108, 80);
																		v702 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																		v703 = bsl_r(v700, v702, v665);
																		(v664, v665, v666, v667, v668) = (v700, v703, v697, v698, v699);
																		continue 'l136;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v671 = bic_r(v634, v666);
														v672 = bsl_r(v671, v667, v668);
														v673 = orr_r(v666, v671);
														(v658, v659, v660) = (v673, v667, v672);
														break 'b137;
													}
												} else {
													(v658, v659, v660) = (v621, v551, v620);
													break 'b137;
												}
											}
											v661 = bic_r(v622, v658);
											v662 = any(&v661);
											if v662 {
												(v780, v781, v782, v783, v784) = (v661, splat(0u32 as u32), v658, v659, v660);
												'l150: loop {
													'b158: {
														v785 = any(&v780);
														if v785 {
															v794 = clt_r(v781, v427);
															v795 = and_r(v780, v794);
															v796 = any(&v795);
															if v796 {
																'b166: {
																	if ((v530 != 0u64)) {
																		{ let b = bits(&v795); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b166;
																	} else {
																		break 'b166;
																	}
																}
																'b172: {
																	v806 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v795, a0, v420, v781);
																	v807 = ceq_r(v806, R([vdupq_n_u32(0); 1]));
																	v808 = v807;
																	v809 = bic_r(v795, v808);
																	v810 = any(&v809);
																	if v810 {
																		v812 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v809, a0, v426, v781);
																		v813 = bsl_r(v809, v812, v807);
																		v816 = v813;
																		break 'b172;
																	} else {
																		v816 = v807;
																		break 'b172;
																	}
																}
																'b178: {
																	v817 = v816;
																	v818 = bic_r(v795, v817);
																	v819 = any(&v818);
																	if v819 {
																		v821 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v818, a0, a1, v44, v420, v781);
																		v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 1])), v816);
																		v826 = v823;
																		break 'b178;
																	} else {
																		v826 = v816;
																		break 'b178;
																	}
																}
																'b184: {
																	v827 = v826;
																	v828 = bic_r(v795, v827);
																	v829 = any(&v828);
																	if v829 {
																		v831 = id2ed523e3c9f4f8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v828, a0, a1, v44, v781, (-1i64 as i32));
																		v833 = bsl_r(v828, ceq_r(v831, R([vdupq_n_u32(0); 1])), v826);
																		v836 = v833;
																		break 'b184;
																	} else {
																		v836 = v826;
																		break 'b184;
																	}
																}
																'b192: {
																	v837 = v836;
																	v838 = and_r(v795, v837);
																	v839 = bic_r(v795, v838);
																	v840 = bic_r(v839, v782);
																	v841 = any(&v840);
																	if v841 {
																		v843 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v840, splat64(a0 as u64), a1, v781, v439, splat64(a3 as u64), splat(a4 as u32), v783);
																		v844 = bsl_r(v840, v843, v783);
																		if a2 {
																			v853 = bsl_r(v840, v843, v784);
																			v854 = orr_r(v782, v840);
																			(v847, v848, v849) = (v854, v844, v853);
																			break 'b192;
																		} else {
																			(v847, v848, v849) = (v782, v844, v784);
																			break 'b192;
																		}
																	} else {
																		(v847, v848, v849) = (v782, v783, v784);
																		break 'b192;
																	}
																}
																v850 = bic_r(v795, v847);
																v851 = any(&v850);
																if v851 {
																	v858 = bsl_r(v850, add_r(v781, splat(1u32 as u32)), v781);
																	(v780, v781, v782, v783, v784) = (v850, v858, v847, v848, v849);
																	continue 'l150;
																} else {
																	(v787, v788, v789) = (v847, v848, v849);
																	break 'b158;
																}
															} else {
																(v787, v788, v789) = (v782, v783, v784);
																break 'b158;
															}
														} else {
															(v787, v788, v789) = (v782, v783, v784);
															break 'b158;
														}
													}
													v790 = bic_r(v661, v787);
													v791 = bsl_r(v790, v788, v789);
													v63 = v791;
													break 'b5;
												}
											} else {
												v63 = v660;
												break 'b5;
											}
										}
									} else {
										v63 = v620;
										break 'b5;
									}
								} else {
									v63 = v552;
									break 'b5;
								}
							}
						} else {
							v63 = v460;
							break 'b5;
						}
					} else {
						v63 = v408;
						break 'b5;
					}
				} else {
					v63 = v311;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `rr_string`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3a815ffd60d91b6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a2)[first(&v2)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 768, 24);
				v23 = fla(cx.fp as u64 + 1536, 24);
				v24 = any(&v14);
				if v24 {
					i754cb4f9a95f98c5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
					v31 = fla(cx.fp as u64 + 5120, 24);
					cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
					break 'b6;
				} else {
					i18ee190b023909d2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v11, a1);
					v35 = fla(cx.fp as u64 + 5120, 24);
					cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v2, 24);
			v39 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
			v41 = cne_r(and_r(v39, splat(65535u32 as u32)), splat(46u32 as u32));
			v42 = v41;
			v43 = bic_r(v2, v42);
			v44 = fla(cx.fp as u64 + 780, 24);
			v45 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v46 = fla(cx.fp as u64 + 776, 24);
			v47 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			v50 = orr_r(v41, clt_r(sub_r(v45, v47), splat(2u32 as u32)));
			v51 = v50;
			v52 = bic_r(v2, v51);
			v53 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v54 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			v57 = lda_u8(add64(v53, cat_w(v54, R([vdupq_n_u32(0); 1]))), v52);
			v60 = orr_r(v50, cne_r(v57, splat((34i64 as i32) as u32)));
			v61 = v60;
			v62 = bic_r(v2, v61);
			v63 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v64 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v68 = lda_u8(add64(v63, cat_w(sub_r(v64, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
			v72 = orr_r(v60, cne_r(v68, splat((34i64 as i32) as u32)));
			v73 = and_r(v2, v72);
			v74 = bic_r(v2, v73);
			v75 = any(&v74);
			if v75 {
				v77 = fla(cx.fp as u64 + 2304, 24);
				zro(at((cx.fp as u64 + 2304), iota(0), 24), &v74, 24);
				v79 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u64(v74, v79, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v81 = fla(cx.fp as u64 + 2312, 24);
				v82 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u32(v74, add_r(v82, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v85 = fla(cx.fp as u64 + 2316, 24);
				v86 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u32(v74, sub_r(v86, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v89 = fla(cx.fp as u64 + 2320, 24);
				{ let i = words1(iota(0)); stj_u8(v74, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				cpy(l64(a2), at((cx.fp as u64 + 2304), iota(0), 24), &v74, 24);
				v92 = i94bec2a01c7f7a1d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v74, v77);
				v93 = bsl_r(v74, v92, splat(if false { u32::MAX } else { 0 }));
				v28 = v93;
				break 'b5;
			} else {
				v28 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = ic3a8ed2f9119a394(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, v15);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3ebd1067b99cc74(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10 as u64), a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v17 as u64), a1);
			v20 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(8u64) as u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(72u64) as u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3fbb86de4713342(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i981ce767e04151ca(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v7 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i32dfb3452aa90059(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, splat64(a3 as u64));
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if42bc9a2592959ca(cx: Cx) {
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
	i2b5db233b1cf6b3d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if449f515977a8ad3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v35: R<2>;
	let mut v43: bool;
	let mut v37: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v45: R<2>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v69: R<1>;
	'b4: {
		v2 = k;
		v10 = 0u32;
		v16 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v17 = add_r(v16, splat(4u32 as u32));
		v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v17), 1);
		v21 = add_r(v16, splat(8u32 as u32));
		v22 = add_r(v21, splat(0u32 as u32));
		v25 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v22), 1);
		v27 = i08917328d2ad1ebf(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v25);
		v29 = cgt_r(v20, splat(1u32 as u32));
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			(v39, v40, v41, v42) = (v30, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v39);
					if v43 {
						v51 = clt_r(v40, v20);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							v56 = add_r(v21, v40);
							v59 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v52, v56), 1);
							v61 = bsl_r(v52, v59, v42);
							v62 = i08917328d2ad1ebf(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, a0, a3, v61);
							v64 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, 0u64, 0u32, v41, v62);
							v65 = bsl_w(v52, v64, v41);
							if v53 {
								v69 = bsl_r(v52, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42) = (v52, v69, v65, v61);
								continue 'l3;
							} else {
								v45 = v65;
								break 'b9;
							}
						} else {
							v45 = v41;
							break 'b9;
						}
					} else {
						v45 = v41;
						break 'b9;
					}
				}
				v46 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v30, 0u64, 0u32, v45, 24301u64);
				v48 = bsl_w(v30, v46, v27);
				v35 = v48;
				break 'b4;
			}
		} else {
			v35 = v27;
			break 'b4;
		}
	}
	v37 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v35);
	return v37;
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if48e2bf030296a06(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = i31ac96214b45afa3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if49bd2c364b5433c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v39: u32;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: R<2>;
	let mut v182: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v202: R<1>;
	let mut v206: u32;
	v9 = k;
	v39 = 0u32;
	v53 = (l64(a3)[first(&v9)] as u64);
	v55 = eq64(a3, splat64(v53 as u64));
	v56 = bic_r(v9, v55);
	v57 = any(&v56);
	if v57 {
		v59 = (cx.fp as u64 + 7936);
		v60 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v62 = (cx.fp as u64 + 52224);
		{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v60 as u64) as *mut u8, 176); }
		{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v59 as u64) as *mut u8, 176); }
		v65 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a5, a3, a27);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v9, v67);
		v69 = bic_r(v9, v68);
		v70 = any(&v69);
		if v70 {
			'b7: {
				v74 = (words1(v65)[first(&v69)] as u32);
				v75 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v69, a5, a3, v74);
				v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
				v82 = bsl_w(v69, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v65, v77), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v84 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
				v88 = bsl_w(v69, add64(splat64(a2 as u64), cat_w(mul_r(v65, v84), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v94 = mul64(cat_w(mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v96 = bsl_w(v69, add64(splat64(a4 as u64), v94), splat64(a4 as u64));
				v98 = bsl_w(v69, add64(splat64(a5 as u64), v94), splat64(a5 as u64));
				v101 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(8u32 as u32)), a28);
				v102 = lda_u32(a3, v69);
				v107 = lda_u32(add64(v96, mul64(cat_w(add_r(splat(0u32 as u32), v102), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
				v108 = cge_r(v101, v107);
				v109 = v108;
				v110 = bic_r(v69, v109);
				v111 = any(&v110);
				if v111 {
					v115 = lda_u32(add64(v98, splat64(360u64 as u64)), v110);
					v116 = cne_r(v115, splat(0u32 as u32));
					v117 = v116;
					v118 = bic_r(v110, v117);
					v120 = lda_u32(add64(v98, splat64(364u64 as u64)), v118);
					v123 = bsl_r(v110, orr_r(v116, cne_r(v120, splat(0u32 as u32))), v108);
					v126 = v123;
					break 'b7;
				} else {
					v126 = v108;
					break 'b7;
				}
			}
			v127 = v126;
			v128 = and_r(v69, v127);
			v129 = orr_r(v68, v128);
			v130 = bic_r(v69, v129);
			v131 = any(&v130);
			if v131 {
				'b13: {
					v133 = fla(cx.fp as u64 + 28160, 4);
					{ let i = words1(iota(0)); stj_u32(v130, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v135 = fla(cx.fp as u64 + 19968, 248);
					v136 = fla(cx.fp as u64 + 27904, 4);
					v137 = (l64(v82)[first(&v130)] as u64);
					v138 = (l64(v88)[first(&v130)] as u64);
					v139 = i500d9f00c87210c7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, splat64(v59 as u64), v137, v138, v101, v135, v136);
					v141 = lda_u32(add64(v82, splat64(8u64 as u64)), v130);
					v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, v59, v141);
					v143 = fla(cx.fp as u64 + 35328, 176);
					cpy(at((cx.fp as u64 + 35328), iota(0), 176), [(v59 as u64); 8], &v130, 176);
					v145 = lda_u64(v88, v130);
					v147 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v130, v143, (lo::<1, 2>(v145)));
					v149 = lda_u32(add64(v82, splat64(56u64 as u64)), v130);
					v150 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, v59, v149);
					v152 = lda_u64(add64(v147, splat64(328u64 as u64)), v130);
					v153 = lo::<1, 2>(v152);
					v154 = fla(cx.fp as u64 + 29696, 152);
					zro(at((cx.fp as u64 + 29696), iota(0), 152), &v130, 152);
					zro(at((cx.fp as u64 + 29696), iota(0), 152), &v130, 36);
					{ let i = words1(iota(0)); stj_u32(v130, splat(0u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					v158 = fla(cx.fp as u64 + 29732, 152);
					zro(at((cx.fp as u64 + 29732), iota(0), 152), &v130, 36);
					{ let i = words1(iota(0)); stj_u32(v130, splat(0u32 as u32), |j| (((cx.fp as u64 + 29732)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					v161 = fla(cx.fp as u64 + 29768, 152);
					zro(at((cx.fp as u64 + 29768), iota(0), 152), &v130, 72);
					{ let i = words1(iota(0)); stj_u64(v130, splat64(0u64 as u64), |j| (((cx.fp as u64 + 29768)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					v164 = fla(cx.fp as u64 + 29840, 152);
					{ let i = words1(iota(0)); stj_u8(v130, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 29840)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					v166 = fla(cx.fp as u64 + 29844, 152);
					v168 = lda_u64(add64(v88, splat64(8u64 as u64)), v130);
					{ let i = words1(iota(0)); stj_u32(v130, (lo::<1, 2>(v168)), |j| (((cx.fp as u64 + 29844)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					if v131 {
						(v173, v174) = (0u32, splat(v39 as u32));
						'l12: loop {
							v175 = add64(v154, splat64(36u64 as u64));
							v176 = (v173 as u64);
							v177 = v176.wrapping_mul(4u64);
							v178 = add64(v175, splat64(v177 as u64));
							v182 = bsl_r(v130, add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v153, splat(1u32 as u32)))), v174);
							v189 = lda_u32(add64(v142, cat_w(add_r(v182, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v101), splat(v173 as u32)))), R([vdupq_n_u32(0); 1]))), v130);
							{ let i = words1(iota(0)); stj_u32(v130, v189, |j| (((cx.fp as u64 + 29696).wrapping_add(36u64).wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v191 = add64(v154, splat64(72u64 as u64));
							v192 = v176.wrapping_mul(8u64);
							v193 = add64(v191, splat64(v192 as u64));
							v198 = lda_u32(add64(v82, splat64((((4u32.wrapping_add(v173) as u64)).wrapping_mul(4u64)) as u64)), v130);
							v199 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, v59, v198);
							{ let i = words1(iota(0)); stj_u64(v130, v199, |j| (((cx.fp as u64 + 29696).wrapping_add(72u64).wrapping_add((v192 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							if v131 {
								v206 = v173.wrapping_add(1u32);
								if v131 {
									if ((v206 < 9u32)) {
										(v173, v174) = (v206, v182);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v202 = ia4b5dd195ba3509f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, v135, v154, v139, v133);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i79a0ba7c7753958b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, a0, a1, a2, v53, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4c1865dbb2f4568(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	v4 = k;
	v41 = (l64(a3)[first(&v4)] as u64);
	v43 = eq64(a3, splat64(v41 as u64));
	v44 = bic_r(v4, v43);
	v45 = any(&v44);
	if v45 {
		v47 = (cx.fp as u64 + 7936);
		v48 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v50 = (cx.fp as u64 + 47104);
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 176); }
		{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 176); }
		v53 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
		v55 = ceq_r(v53, splat(4294967295u32 as u32));
		v56 = and_r(v4, v55);
		v57 = bic_r(v4, v56);
		v58 = any(&v57);
		if v58 {
			'b7: {
				v62 = (words1(v53)[first(&v57)] as u32);
				v63 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v57, a5, a3, v62);
				v65 = lda_u32(add64(a3, splat64(12u64 as u64)), v57);
				v70 = bsl_w(v57, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v53, v65), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v72 = lda_u32(add64(a3, splat64(16u64 as u64)), v57);
				v76 = bsl_w(v57, add64(splat64(a2 as u64), cat_w(mul_r(v53, v72), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v82 = mul64(cat_w(mul_r(v53, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v84 = bsl_w(v57, add64(splat64(a4 as u64), v82), splat64(a4 as u64));
				v86 = bsl_w(v57, add64(splat64(a5 as u64), v82), splat64(a5 as u64));
				v89 = add_r(mul_r(sub_r(splat(a27 as u32), v63), splat(8u32 as u32)), a28);
				v90 = lda_u32(a3, v57);
				v95 = lda_u32(add64(v84, mul64(cat_w(add_r(splat(0u32 as u32), v90), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57);
				v96 = cge_r(v89, v95);
				v97 = v96;
				v98 = bic_r(v57, v97);
				v99 = any(&v98);
				if v99 {
					v103 = lda_u32(add64(v86, splat64(360u64 as u64)), v98);
					v104 = cne_r(v103, splat(0u32 as u32));
					v105 = v104;
					v106 = bic_r(v98, v105);
					v108 = lda_u32(add64(v86, splat64(364u64 as u64)), v106);
					v111 = bsl_r(v98, orr_r(v104, cne_r(v108, splat(0u32 as u32))), v96);
					v114 = v111;
					break 'b7;
				} else {
					v114 = v96;
					break 'b7;
				}
			}
			v115 = v114;
			v116 = and_r(v57, v115);
			v117 = orr_r(v56, v116);
			v118 = bic_r(v57, v117);
			v119 = any(&v118);
			if v119 {
				v121 = fla(cx.fp as u64 + 19968, 144);
				v122 = fla(cx.fp as u64 + 24576, 144);
				v123 = (l64(v70)[first(&v118)] as u64);
				v124 = (l64(v76)[first(&v118)] as u64);
				i775841d21b379631(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v47, v123, v124);
				v126 = fla(cx.fp as u64 + 44544, 144);
				cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v118, 144);
				cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v118, 144);
				v130 = lda_u32(add64(v70, splat64(4u64 as u64)), v118);
				v131 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v47, v130);
				v132 = fla(cx.fp as u64 + 20096, 144);
				v133 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
				v134 = i938172af81e7d368(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v121);
				v135 = i782668641e8b231d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v121);
				v136 = fla(cx.fp as u64 + 20076, 144);
				v137 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				v138 = (l64(v131)[first(&v118)] as u64);
				v139 = (((cx.fp as u64 + 20096).wrapping_add(first(&v118) as u64 * 144)) as *const u32).read_unaligned();
				v140 = (words1(v134)[first(&v118)] as u32);
				v141 = (words1(v135)[first(&v118)] as u32);
				v142 = (((cx.fp as u64 + 20076).wrapping_add(first(&v118) as u64 * 144)) as *const u32).read_unaligned();
				i3ec79a49928133e5(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v121, v138, v139, v138, v140, v141, v142, v89);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7d56e38d9d337d00(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, a2, v41, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4db0f213e6a9bad(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<1, 2>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = i7210e2bd56db7272(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v25, a0, bsl_r(v35, (lo::<1, 2>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i466ad6d88fa35601(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if53db17f588c59ee(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v5: R<1>;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v53: R<2>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: u64;
	let mut v80: R<2>;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v94: R<2>;
	'b3: {
		v5 = k;
		v18 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const i64).read_unaligned();
		v21 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v26 = (cx.fp as u64 + 8192);
		v27 = (cx.fp as u64 + 15872);
		(((v27 as u64)) as *mut u32).write_unaligned(0u32);
		v29 = (cx.fp as u64 + 15876);
		(((v29 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = (cx.fp as u64 + 15880);
		(((v31 as u64)) as *mut u32).write_unaligned(0u32);
		v33 = (cx.fp as u64 + 15884);
		(((v33 as u64)) as *mut u32).write_unaligned(0u32);
		v35 = (cx.fp as u64 + 15888);
		(((v35 as u64)) as *mut u32).write_unaligned(v18);
		v37 = (cx.fp as u64 + 15896);
		(((v37 as u64)) as *mut i64).write_unaligned(v19);
		v39 = (cx.fp as u64 + 15904);
		(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v41 = (cx.fp as u64 + 15912);
		(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v43 = (cx.fp as u64 + 15920);
		(((v43 as u64)) as *mut u64).write_unaligned(1u64);
		v45 = (cx.fp as u64 + 15928);
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		v47 = (cx.fp as u64 + 17920);
		{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 64); }
		v49 = (cx.fp as u64 + 10240);
		{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 64); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v26 as u64) as *mut u8, 64); }
		if v21 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v62 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v64 = 64u32.wrapping_sub(((v62 as u32)));
				v65 = (v18 as u64);
				v70 = v65.wrapping_mul(((v64 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v71 = (a1 as u64);
				v76 = v71.wrapping_mul(((v23 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v70.wrapping_add(v76) >= v25)) {
					v80 = fla(cx.fp as u64 + 13312, 64);
					cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 8], &v5, 64);
					return ;
				} else {
					(((v26 as u64)) as *mut u32).write_unaligned(5u32);
					v84 = (cx.fp as u64 + 8196);
					(((v84 as u64)) as *mut u32).write_unaligned(v23);
					v86 = (cx.fp as u64 + 8200);
					(((v86 as u64)) as *mut u32).write_unaligned(v64);
					v88 = (cx.fp as u64 + 8204);
					(((v88 as u64)) as *mut u32).write_unaligned(a1);
					v90 = (cx.fp as u64 + 8240);
					(((v90 as u64)) as *mut u64).write_unaligned(v70);
					v92 = (cx.fp as u64 + 8248);
					(((v92 as u64)) as *mut u64).write_unaligned(v76);
					v94 = fla(cx.fp as u64 + 13312, 64);
					cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 8], &v5, 64);
					return ;
				}
			}
		}
	}
	v53 = fla(cx.fp as u64 + 13312, 64);
	cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 8], &v5, 64);
	return ;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if53f0890ba5d748a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v14 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<1, 2>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ib1894d16cb252144(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<1, 2>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if561bbbf0d1e23ea(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v11: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v70: R<1>;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u64;
		v14 = (l64(a0)[first(&v5)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, splat(0u32 as u32), splat64(v11 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(v39, v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, cat_w(mul_r(v39, splat(200u32 as u32)), R([vdupq_n_u32(0); 1])));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v70 = bsl_r(v65, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v65, v70, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = idc6ced3f5c43f40c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if56775f03da66d59(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `k0_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if57d614049402f57(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 420u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5af480c41aacf64(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: u32;
	let mut v20: R<1>;
	let mut v23: R<1>;
	'b3: {
		v2 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = ib4f8a4612d653cda(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a1, a2);
		v9 = (((v6.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v11 = ne64(v7, splat64(((v9 as i64)) as u64));
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = (((v6.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v20 = bsl_r(v13, ne64(v7, splat64(((v17 as i64)) as u64)), v11);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	return v23;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5c8fd4fa12a7a84(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i4fae30445d3e08b8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i4fae30445d3e08b8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = i098f00c767462d3d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `sort_items`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5cd148277cb0246(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i36bfa3ccfe92901e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5e2d9be170ab347(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `po_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6401c1093a3d211(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v8 = i3055e95bf0d908a1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(v11, v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla(cx.fp as u64 + 9984, 8);
					{ let i = words1(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = (words1(v11)[first(&v20)] as u32);
					v27 = i70bdbe00a8329543(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v26, v24);
					v29 = ceq_r(v27, splat(6u32 as u32));
					v30 = and_r(v20, v29);
					v31 = bsl_r(v30, splat(1u32 as u32), v12);
					if v21 {
						v35 = bsl_r(v20, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v20, v35, v31);
						continue 'l1;
					} else {
						v15 = v31;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

